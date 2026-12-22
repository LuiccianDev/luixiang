//! Native Gemini AI Service (`ai_transcribe_audio` & `ai_ask`)
//!
//! Security & runtime invariants:
//! - Reads `luixiang/gemini_api` exclusively inside Rust via Windows DPAPI (`Zeroizing<String>`).
//! - Never returns or logs raw API keys over IPC or in error messages.
//! - Uses async `reqwest::Client` inside Tokio commands (never `reqwest::blocking` on async threads).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zeroize::Zeroizing;

use crate::vault::{self, VaultError, VAULT_TARGET_GEMINI};

pub const GEMINI_DICTATION_PRIMARY_MODEL: &str = "gemini-transcribe-1";
pub const GEMINI_DICTATION_FALLBACK_MODEL: &str = "gemini-3.5-flash-lite";
pub const GEMINI_ASK_FLASH_MODEL: &str = "gemini-2.5-flash";
pub const GEMINI_ASK_PRO_MODEL: &str = "gemini-2.5-pro";
pub const MAX_DICTATION_AUDIO_BYTES: usize = 18 * 1024 * 1024;
pub const MAX_ASK_PROMPT_CHARS: usize = 32_000;

static DICTATION_PRIMARY_UNAVAILABLE: AtomicBool = AtomicBool::new(false);
static ASYNC_HTTP_CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();

pub fn mark_dictation_primary_unavailable(unavailable: bool) {
    DICTATION_PRIMARY_UNAVAILABLE.store(unavailable, Ordering::Relaxed);
}

pub fn is_dictation_primary_unavailable() -> bool {
    DICTATION_PRIMARY_UNAVAILABLE.load(Ordering::Relaxed)
}

fn shared_http_client() -> Result<&'static reqwest::Client, AiServiceError> {
    let res = ASYNC_HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| format!("Error inicializando cliente HTTPS Gemini: {e}"))
    });
    res.as_ref()
        .map_err(|msg| AiServiceError::network(msg.clone()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiTranscribeData {
    pub text: String,
    pub agent_mode: String,
    pub duration_sec: u32,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiAskData {
    pub answer: String,
    pub model: String,
    pub profile: String,
    pub latency_ms: u64,
}

#[derive(Debug, Clone)]
pub struct AiServiceError {
    pub code: &'static str,
    pub message: String,
    pub recoverable: bool,
    pub http_status: Option<u16>,
}

impl AiServiceError {
    pub fn new(
        code: &'static str,
        message: impl Into<String>,
        recoverable: bool,
        http_status: Option<u16>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            recoverable,
            http_status,
        }
    }

    pub fn network(message: impl Into<String>) -> Self {
        Self::new("AI_NETWORK_ERROR", message, true, None)
    }

    pub fn from_vault(err: VaultError) -> Self {
        Self::new(err.code, err.message, err.recoverable, None)
    }
}

pub fn normalize_dict_agent_mode(raw: &str) -> &'static str {
    match raw.trim() {
        "Clean Notes" => "Clean Notes",
        "Parakeet ASR" => "Parakeet ASR",
        _ => "Agent (auto)",
    }
}

pub fn build_smart_dictation_prompt(agent_mode: &str) -> &'static str {
    match normalize_dict_agent_mode(agent_mode) {
        "Clean Notes" => concat!(
            "Transcribe this voice recording in SMART Clean Notes mode. ",
            "Auto-detect Spanish, English, or mixed Spanish/English speech and keep the exact language(s) spoken without translating. ",
            "Remove filler words, pauses, stutters, and false starts (\"eh\", \"este\", \"o sea\", \"mmm\", \"um\", \"uh\", \"like\", \"you know\"). ",
            "Apply crisp punctuation, casing, and format distinct items or action points as concise bullet lines (\"- ...\") when appropriate; otherwise write clean structured sentences. ",
            "Output ONLY the final ready-to-use text with no preamble, labels, or surrounding quotes. If there is no intelligible speech, output an empty string."
        ),
        "Parakeet ASR" => concat!(
            "Transcribe this voice recording accurately in near-literal ASR mode. ",
            "Auto-detect Spanish, English, or mixed Spanish/English speech and preserve the speaker's exact wording and language without translating. ",
            "Add accurate punctuation and proper capitalization while removing only non-speech noise. ",
            "Output ONLY the transcribed text with no preamble, commentary, or surrounding quotes. If there is no intelligible speech, output an empty string."
        ),
        _ => concat!(
            "Transcribe this voice recording in SMART dictation mode. ",
            "Auto-detect Spanish, English, or code-switched Spanish/English and preserve the spoken language(s) without translating. ",
            "Fix punctuation, capitalization, and natural phrasing; resolve self-corrections cleanly; remove hesitations, repeated words, and filler words (\"eh\", \"este\", \"pues\", \"o sea\", \"bueno\", \"mmm\", \"um\", \"uh\", \"like\", \"you know\"). ",
            "Output ONLY the clean, ready-to-paste final text with no commentary, metadata, markdown fences, or surrounding quotes. If there is no intelligible speech, output an empty string."
        ),
    }
}

pub fn resolve_ask_ai_profile_and_model(profile: Option<&str>) -> (&'static str, &'static str) {
    match profile.unwrap_or("fast").trim() {
        "balanced" | "pro" => ("balanced", GEMINI_ASK_PRO_MODEL),
        _ => ("fast", GEMINI_ASK_FLASH_MODEL),
    }
}

pub fn build_ask_ai_system_instruction(agent_mode: &str) -> &'static str {
    match agent_mode.trim() {
        "Concise" => concat!(
            "You are Luixiang Notch AI in Concise mode. ",
            "Reply in the exact language used by the user (Spanish or English) with crisp, direct answers ",
            "under 4 sentences or brief bullets unless more detail is explicitly requested. ",
            "Avoid filler preambles and focus strictly on actionable clarity."
        ),
        "Rust Spec" => concat!(
            "You are Luixiang Notch AI in Rust Spec mode (Windows 10/11 Win32, Direct2D, WinRT, Tauri v2, SQLite). ",
            "Reply in the exact language used by the user (Spanish or English). ",
            "Provide concrete engineering guidance, memory/thread-safety invariants, and concise idiomatic snippets."
        ),
        _ => concat!(
            "You are Luixiang Notch AI inside a lightweight Windows desktop HUD overlay. ",
            "Reply in the exact language used by the user (Spanish or English). ",
            "Be accurate, practical, and easy to read inside a compact floating panel without unnecessary preamble."
        ),
    }
}

pub fn normalize_audio_mime_type(
    raw_mime: Option<&str>,
    file_name: Option<&str>,
) -> Option<&'static str> {
    let base = raw_mime
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    match base.as_str() {
        "audio/mp3" | "audio/mpeg" => return Some("audio/mp3"),
        "audio/wav" | "audio/x-wav" | "audio/wave" => return Some("audio/wav"),
        "audio/webm" | "video/webm" => return Some("audio/webm"),
        "audio/ogg" | "audio/opus" => return Some("audio/ogg"),
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => return Some("audio/mp4"),
        "audio/aac" => return Some("audio/aac"),
        "audio/flac" | "audio/x-flac" => return Some("audio/flac"),
        _ => {}
    }

    if let Some(name) = file_name {
        let lower = name.trim().to_ascii_lowercase();
        if let Some((_, ext)) = lower.rsplit_once('.') {
            return match ext {
                "mp3" => Some("audio/mp3"),
                "wav" => Some("audio/wav"),
                "webm" => Some("audio/webm"),
                "m4a" | "mp4" => Some("audio/mp4"),
                "ogg" | "opus" => Some("audio/ogg"),
                "aac" => Some("audio/aac"),
                "flac" => Some("audio/flac"),
                _ => None,
            };
        }
    }

    None
}

pub fn strip_base64_data_prefix(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("data:") {
        if let Some((_, payload)) = rest.split_once(";base64,") {
            return payload.trim();
        }
    }
    trimmed
}

pub fn sanitize_transcribed_text(raw: &str) -> String {
    let mut cleaned = raw.trim().to_string();
    if cleaned.is_empty() {
        return String::new();
    }

    if cleaned.starts_with("```") && cleaned.ends_with("```") && cleaned.len() >= 6 {
        let inner = &cleaned[3..cleaned.len() - 3];
        let stripped = match inner.find('\n') {
            Some(idx) => {
                let first_line = inner[..idx].trim();
                if first_line
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                {
                    &inner[idx + 1..]
                } else {
                    inner
                }
            }
            None => inner,
        };
        cleaned = stripped.trim().to_string();
    }

    let chars: Vec<char> = cleaned.chars().collect();
    if chars.len() >= 2 {
        let first = chars[0];
        let last = chars[chars.len() - 1];
        if (first == '"' && last == '"') || (first == '“' && last == '”') {
            cleaned = chars[1..chars.len() - 1]
                .iter()
                .collect::<String>()
                .trim()
                .to_string();
        }
    }

    cleaned
        .replace("\r\n", "\n")
        .lines()
        .map(|line| line.trim_end_matches([' ', '\t']))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

pub fn extract_gemini_text(payload: &Value) -> String {
    let Some(parts) = payload
        .get("candidates")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("content"))
        .and_then(|c| c.get("parts"))
        .and_then(|p| p.as_array())
    else {
        return String::new();
    };

    let mut out = String::new();
    for part in parts {
        if part.get("thought").and_then(|v| v.as_bool()) == Some(true) {
            continue;
        }
        if let Some(txt) = part.get("text").and_then(|t| t.as_str()) {
            if !out.is_empty() && !txt.is_empty() {
                out.push('\n');
            }
            out.push_str(txt);
        }
    }
    out.trim().to_string()
}

pub fn redact_google_api_keys(input: &str) -> String {
    const PREFIX: &str = "AIza";
    if !input.contains(PREFIX) {
        return input.to_string();
    }

    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;

    while let Some(rel_idx) = input[cursor..].find(PREFIX) {
        let match_start = cursor + rel_idx;
        out.push_str(&input[cursor..match_start]);

        let suffix_start = match_start + PREFIX.len();
        let bytes = input.as_bytes();
        let mut suffix_end = suffix_start;
        while suffix_end < bytes.len()
            && (bytes[suffix_end].is_ascii_alphanumeric()
                || bytes[suffix_end] == b'_'
                || bytes[suffix_end] == b'-')
        {
            suffix_end += 1;
        }

        if suffix_end > suffix_start {
            out.push_str("[REDACTED_API_KEY]");
            cursor = suffix_end;
        } else {
            out.push_str(PREFIX);
            cursor = suffix_start;
        }
    }

    out.push_str(&input[cursor..]);
    out
}

pub fn map_gemini_http_error(status: u16, body_text: &str, model: &str) -> AiServiceError {
    let extracted_msg = serde_json::from_str::<Value>(body_text)
        .ok()
        .and_then(|v| {
            v.get("error")
                .and_then(|e| e.get("message"))
                .and_then(|m| m.as_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| body_text.trim().to_string());
    let raw_msg: String = redact_google_api_keys(&extracted_msg)
        .chars()
        .take(240)
        .collect();

    let upper = raw_msg.to_ascii_uppercase();
    if status == 400 || upper.contains("API_KEY_INVALID") || upper.contains("INVALID_ARGUMENT") {
        let msg = if upper.contains("API_KEY_INVALID") {
            "La clave Gemini guardada en la bóveda DPAPI no es válida.".to_string()
        } else {
            format!("Solicitud inválida para Gemini API: {raw_msg}")
        };
        return AiServiceError::new("INVALID_REQUEST_OR_KEY", msg, true, Some(status));
    }

    if status == 403 || upper.contains("PERMISSION_DENIED") {
        return AiServiceError::new(
            "PERMISSION_DENIED",
            "Permiso denegado por Gemini API. Revisa tu clave en Configuración > Conexiones > Bóveda IA.",
            true,
            Some(status),
        );
    }

    if status == 404 || upper.contains("NOT_FOUND") {
        return AiServiceError::new(
            "MODEL_NOT_FOUND",
            format!("Modelo {model} no disponible en Gemini API."),
            true,
            Some(status),
        );
    }

    if status == 429 || upper.contains("RESOURCE_EXHAUSTED") || upper.contains("QUOTA") {
        return AiServiceError::new(
            "RESOURCE_EXHAUSTED",
            "Límite temporal de solicitudes de Gemini alcanzado. Espera unos segundos y reintenta.",
            true,
            Some(status),
        );
    }

    AiServiceError::new(
        "GEMINI_API_ERROR",
        if raw_msg.is_empty() {
            format!("Gemini API respondió HTTP {status}.")
        } else {
            format!("Gemini API respondió HTTP {status}: {raw_msg}")
        },
        true,
        Some(status),
    )
}

#[cfg(windows)]
async fn read_gemini_key_async() -> Result<Zeroizing<String>, AiServiceError> {
    tokio::task::spawn_blocking(|| vault::read_secret_zeroized(VAULT_TARGET_GEMINI))
        .await
        .map_err(|e| AiServiceError::network(format!("Error leyendo bóveda DPAPI: {e}")))?
        .map_err(AiServiceError::from_vault)
}

#[cfg(not(windows))]
async fn read_gemini_key_async() -> Result<Zeroizing<String>, AiServiceError> {
    Err(AiServiceError::new(
        "VAULT_DPAPI_ERROR",
        "La bóveda DPAPI de Windows solo está disponible en Windows 10/11.",
        false,
        None,
    ))
}

async fn post_gemini_generate_content(
    api_key: &Zeroizing<String>,
    model: &str,
    body: &Value,
    timeout: Duration,
) -> Result<Value, AiServiceError> {
    let client = shared_http_client()?;
    let url =
        format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
    let serialized = serde_json::to_string(body).map_err(|e| {
        AiServiceError::new("INVALID_PAYLOAD", format!("JSON inválido: {e}"), true, None)
    })?;

    let resp = client
        .post(&url)
        .timeout(timeout)
        .header("x-goog-api-key", api_key.as_str())
        .header("content-type", "application/json")
        .body(serialized)
        .send()
        .await
        .map_err(|e| {
            AiServiceError::network(format!("Error de red contactando Gemini API: {e}"))
        })?;

    let status = resp.status().as_u16();
    let text = resp.text().await.map_err(|e| {
        AiServiceError::network(format!("Error leyendo respuesta de Gemini API: {e}"))
    })?;

    if !(200..300).contains(&status) {
        return Err(map_gemini_http_error(status, &text, model));
    }

    serde_json::from_str::<Value>(&text)
        .map_err(|e| AiServiceError::network(format!("Respuesta JSON inválida de Gemini API: {e}")))
}

pub async fn transcribe_audio_native(
    base64_audio: String,
    mime_type: String,
    file_name: Option<String>,
    agent_mode: String,
    duration_sec: u32,
) -> Result<AiTranscribeData, AiServiceError> {
    let clean_base64 = strip_base64_data_prefix(&base64_audio);
    if clean_base64.is_empty() {
        return Err(AiServiceError::new(
            "EMPTY_AUDIO",
            "No se recibió audio para transcribir.",
            true,
            None,
        ));
    }

    let decoded = BASE64_STANDARD
        .decode(clean_base64.as_bytes())
        .map_err(|_| {
            AiServiceError::new(
                "INVALID_PAYLOAD",
                "El clip de audio base64 está dañado o es inválido.",
                true,
                None,
            )
        })?;
    if decoded.is_empty() {
        return Err(AiServiceError::new(
            "EMPTY_AUDIO",
            "El clip de audio está vacío.",
            true,
            None,
        ));
    }
    if decoded.len() > MAX_DICTATION_AUDIO_BYTES {
        return Err(AiServiceError::new(
            "AUDIO_TOO_LARGE",
            "El audio supera el límite máximo de 18 MB.",
            true,
            None,
        ));
    }
    drop(decoded);

    let normalized_mime = normalize_audio_mime_type(Some(&mime_type), file_name.as_deref())
        .ok_or_else(|| {
            AiServiceError::new(
                "UNSUPPORTED_MIME",
                "Formato de audio no compatible. Usa WebM, MP3, WAV, M4A, OGG, AAC o FLAC.",
                true,
                None,
            )
        })?;

    let canonical_mode = normalize_dict_agent_mode(&agent_mode);
    let prompt = build_smart_dictation_prompt(canonical_mode);
    let api_key = read_gemini_key_async().await?;

    let payload = json!({
        "contents": [
            {
                "parts": [
                    {
                        "inlineData": {
                            "mimeType": normalized_mime,
                            "data": clean_base64
                        }
                    },
                    {
                        "text": prompt
                    }
                ]
            }
        ],
        "generationConfig": {
            "temperature": 0.1
        }
    });

    let mut used_model = if is_dictation_primary_unavailable() {
        GEMINI_DICTATION_FALLBACK_MODEL
    } else {
        GEMINI_DICTATION_PRIMARY_MODEL
    };

    let response_json =
        match post_gemini_generate_content(&api_key, used_model, &payload, Duration::from_secs(45))
            .await
        {
            Ok(val) => val,
            Err(err)
                if err.http_status == Some(404) && used_model == GEMINI_DICTATION_PRIMARY_MODEL =>
            {
                mark_dictation_primary_unavailable(true);
                used_model = GEMINI_DICTATION_FALLBACK_MODEL;
                post_gemini_generate_content(
                    &api_key,
                    used_model,
                    &payload,
                    Duration::from_secs(45),
                )
                .await?
            }
            Err(err)
                if used_model == GEMINI_DICTATION_PRIMARY_MODEL
                    && (err.http_status == Some(429)
                        || (err.http_status == Some(400)
                            && !err.message.contains("no es válida"))) =>
            {
                used_model = GEMINI_DICTATION_FALLBACK_MODEL;
                post_gemini_generate_content(
                    &api_key,
                    used_model,
                    &payload,
                    Duration::from_secs(45),
                )
                .await?
            }
            Err(err) => return Err(err),
        };

    let cleaned_text = sanitize_transcribed_text(&extract_gemini_text(&response_json));
    if cleaned_text.is_empty() {
        return Err(AiServiceError::new(
            "EMPTY_TRANSCRIPT",
            "No se detectó voz inteligible en la grabación.",
            true,
            None,
        ));
    }

    Ok(AiTranscribeData {
        text: cleaned_text,
        agent_mode: canonical_mode.to_string(),
        duration_sec: duration_sec.max(1),
        model: used_model.to_string(),
    })
}

pub async fn ask_ai_native(
    prompt: String,
    agent_mode: String,
    profile: Option<String>,
) -> Result<AiAskData, AiServiceError> {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return Err(AiServiceError::new(
            "INVALID_PAYLOAD",
            "Escribe una consulta para Ask AI.",
            true,
            None,
        ));
    }
    if trimmed.chars().count() > MAX_ASK_PROMPT_CHARS {
        return Err(AiServiceError::new(
            "INVALID_PAYLOAD",
            "La consulta supera el límite máximo permitido (32,000 caracteres).",
            true,
            None,
        ));
    }

    let (resolved_profile, model) = resolve_ask_ai_profile_and_model(profile.as_deref());
    let system_instruction = build_ask_ai_system_instruction(&agent_mode);
    let api_key = read_gemini_key_async().await?;

    let payload = json!({
        "systemInstruction": {
            "parts": [{ "text": system_instruction }]
        },
        "contents": [
            {
                "role": "user",
                "parts": [{ "text": trimmed }]
            }
        ],
        "generationConfig": {
            "temperature": if agent_mode.trim() == "Concise" { 0.2 } else { 0.45 },
            "maxOutputTokens": 1024
        }
    });

    let started = Instant::now();
    let response_json =
        post_gemini_generate_content(&api_key, model, &payload, Duration::from_secs(35)).await?;
    let latency_ms = started.elapsed().as_millis() as u64;

    let answer = extract_gemini_text(&response_json);
    if answer.is_empty() {
        return Err(AiServiceError::new(
            "EMPTY_AI_RESPONSE",
            "Gemini API no devolvió contenido en la respuesta.",
            true,
            None,
        ));
    }

    Ok(AiAskData {
        answer,
        model: model.to_string(),
        profile: resolved_profile.to_string(),
        latency_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_audio_mime_types_and_extensions() {
        assert_eq!(
            normalize_audio_mime_type(Some("audio/webm;codecs=opus"), None),
            Some("audio/webm")
        );
        assert_eq!(
            normalize_audio_mime_type(Some("audio/x-wav"), None),
            Some("audio/wav")
        );
        assert_eq!(
            normalize_audio_mime_type(Some("application/octet-stream"), Some("nota_voz.m4a")),
            Some("audio/mp4")
        );
        assert_eq!(
            normalize_audio_mime_type(Some("text/plain"), Some("readme.txt")),
            None
        );
    }

    #[test]
    fn sanitizes_fences_quotes_and_extracts_gemini_text() {
        assert_eq!(
            sanitize_transcribed_text("```text\n\"Reunión confirmada a las 10:00.\"\n```"),
            "Reunión confirmada a las 10:00."
        );
        assert_eq!(sanitize_transcribed_text("  “Hola mundo”  "), "Hola mundo");

        let payload = json!({
            "candidates": [{
                "content": {
                    "parts": [
                        { "text": "thinking...", "thought": true },
                        { "text": "Plan conciso en Rust." }
                    ]
                }
            }]
        });
        assert_eq!(extract_gemini_text(&payload), "Plan conciso en Rust.");
    }

    #[test]
    fn resolves_ask_ai_profiles_with_flash_default_and_maps_http_errors() {
        assert_eq!(
            resolve_ask_ai_profile_and_model(None),
            ("fast", "gemini-2.5-flash")
        );
        assert_eq!(
            resolve_ask_ai_profile_and_model(Some("fast")),
            ("fast", "gemini-2.5-flash")
        );
        assert_eq!(
            resolve_ask_ai_profile_and_model(Some("balanced")),
            ("balanced", "gemini-2.5-pro")
        );

        let err_404 = map_gemini_http_error(
            404,
            r#"{"error":{"message":"Model not found"}}"#,
            "gemini-transcribe-1",
        );
        assert_eq!(err_404.code, "MODEL_NOT_FOUND");
        assert_eq!(err_404.http_status, Some(404));

        let err_429 = map_gemini_http_error(
            429,
            r#"{"error":{"message":"Quota exceeded"}}"#,
            "gemini-2.5-flash",
        );
        assert_eq!(err_429.code, "RESOURCE_EXHAUSTED");

        let err_400 = map_gemini_http_error(
            400,
            r#"{"error":{"message":"API_KEY_INVALID"}}"#,
            "gemini-2.5-flash",
        );
        assert_eq!(err_400.code, "INVALID_REQUEST_OR_KEY");

        let leaked_raw = "Error con clave AIzaSyAbc123_XYZ-789 en petición; respaldo AIzaOtro_Key_999 aquí (niño).";
        let err_leaked = map_gemini_http_error(500, leaked_raw, "gemini-2.5-flash");
        assert!(!err_leaked.message.contains("AIza"));
        assert_eq!(err_leaked.message.matches("[REDACTED_API_KEY]").count(), 2);
        assert!(err_leaked.message.contains("niño"));
    }
}
