//! Official Google Gemini API client over WinRT HTTPS with Windows DPAPI key storage.

use crate::modules::{validate_api_key_format, validate_https_url};
use crate::platform::dpapi::{protect_bytes, unprotect_bytes};

use std::fs;
use std::io;
use std::path::Path;

use windows::core::HSTRING;
use windows::Foundation::Uri;
use windows::Storage::Streams::UnicodeEncoding;
use windows::Web::Http::{HttpClient, HttpStringContent};

pub const GEMINI_ENDPOINT: &str =
    "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent";

const ALLOWED_GEMINI_HOSTS: [&str; 1] = ["generativelanguage.googleapis.com"];
const KEY_FILENAME: &str = "ai.key";

pub fn save_gemini_api_key(data_dir: &Path, raw_key: &str) -> Result<(), String> {
    let clean = validate_api_key_format(raw_key).map_err(|e| e.to_string())?;
    let cipher = protect_bytes(clean.as_bytes())
        .map_err(|e| format!("DPAPI key protection failed: {e}"))?;
    fs::create_dir_all(data_dir)
        .map_err(|e| format!("failed to prepare app data folder: {e}"))?;
    fs::write(data_dir.join(KEY_FILENAME), cipher)
        .map_err(|e| format!("failed to write encrypted key: {e}"))
}

pub fn clear_gemini_api_key(data_dir: &Path) -> Result<(), String> {
    match fs::remove_file(data_dir.join(KEY_FILENAME)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("failed to remove key file: {e}")),
    }
}

pub fn has_gemini_api_key(data_dir: Option<&Path>) -> bool {
    data_dir
        .map(|dir| dir.join(KEY_FILENAME))
        .and_then(|path| fs::metadata(path).ok())
        .map(|meta| meta.is_file() && meta.len() > 0)
        .unwrap_or(false)
}

pub fn load_gemini_api_key(data_dir: &Path) -> Result<String, String> {
    let cipher = fs::read(data_dir.join(KEY_FILENAME))
        .map_err(|_| "Gemini API key not configured. Paste your key in Settings > Ask Luixiang.".to_string())?;
    let mut plain = unprotect_bytes(&cipher)
        .map_err(|_| "Failed to decrypt stored Gemini API key via DPAPI.".to_string())?;
    let raw = String::from_utf8(plain.clone())
        .map_err(|_| "Stored Gemini API key is not valid UTF-8.".to_string())?;
    plain.fill(0);
    validate_api_key_format(&raw).map_err(|e| e.to_string())
}

pub fn build_gemini_request_body(prompt: &str) -> String {
    let mut escaped = String::with_capacity(prompt.len() + 16);
    for ch in prompt.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                escaped.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => escaped.push(c),
        }
    }
    format!(r#"{{"contents":[{{"parts":[{{"text":"{escaped}"}}]}}]}}"#)
}

pub fn extract_gemini_response_text(body: &str) -> Result<String, String> {
    let root = parse_json(body).ok_or_else(|| "Invalid JSON response from Gemini API.".to_string())?;

    if let Some(err_msg) = root
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(JsonValue::as_str)
    {
        return Err(err_msg.to_string());
    }

    let parts = root
        .get("candidates")
        .and_then(JsonValue::as_array)
        .and_then(|arr| arr.first())
        .and_then(|cand| cand.get("content"))
        .and_then(|content| content.get("parts"))
        .and_then(JsonValue::as_array)
        .ok_or_else(|| "Gemini returned no answer candidates.".to_string())?;

    let mut out = String::new();
    for part in parts {
        if let Some(text) = part.get("text").and_then(JsonValue::as_str) {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(text);
        }
    }

    let trimmed = out.trim();
    if trimmed.is_empty() {
        Err("Gemini returned an empty response.".to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

pub fn ask_gemini(data_dir: &Path, prompt: &str) -> Result<String, String> {
    let trimmed_prompt = prompt.trim();
    if trimmed_prompt.is_empty() {
        return Err("Enter a question first.".to_string());
    }

    let validated_url = validate_https_url(GEMINI_ENDPOINT, &ALLOWED_GEMINI_HOSTS)
        .map_err(|e| format!("Endpoint validation failed: {e}"))?;
    let mut api_key = load_gemini_api_key(data_dir)?;

    let result = send_gemini_post(&validated_url, &api_key, trimmed_prompt);
    zeroize_string(&mut api_key);
    result
}

fn send_gemini_post(validated_url: &str, api_key: &str, prompt: &str) -> Result<String, String> {
    let client = HttpClient::new().map_err(|e| format!("HTTP client init failed: {e}"))?;
    let headers = client
        .DefaultRequestHeaders()
        .map_err(|e| format!("HTTP header access failed: {e}"))?;
    // Key travels strictly in the request header, never in the URL query string.
    let attached = headers
        .TryAppendWithoutValidation(&HSTRING::from("x-goog-api-key"), &HSTRING::from(api_key))
        .map_err(|_| "Failed to attach API key header.".to_string())?;
    if !attached {
        return Err("Failed to attach API key header.".to_string());
    }

    let uri = Uri::CreateUri(&HSTRING::from(validated_url))
        .map_err(|e| format!("Failed to parse Gemini URI: {e}"))?;
    let body = build_gemini_request_body(prompt);
    let content = HttpStringContent::CreateFromStringWithEncodingAndMediaType(
        &HSTRING::from(&body),
        UnicodeEncoding::Utf8,
        &HSTRING::from("application/json"),
    )
    .map_err(|e| format!("Failed to encode request payload: {e}"))?;

    let response = client
        .PostAsync(&uri, &content)
        .map_err(|e| format!("Gemini request dispatch failed: {e}"))?
        .get()
        .map_err(|_| "Network request to Gemini failed. Check your connection.".to_string())?;

    let status_code = response.StatusCode().map(|s| s.0).unwrap_or(0);
    let resp_body = response
        .Content()
        .and_then(|c| c.ReadAsStringAsync())
        .and_then(|op| op.get())
        .map(|s| s.to_string())
        .unwrap_or_default();

    match extract_gemini_response_text(&resp_body) {
        Ok(text) => Ok(text),
        Err(msg) => {
            if status_code >= 400 && msg.starts_with("Invalid JSON") {
                Err(format!("Gemini API returned HTTP {status_code}."))
            } else {
                Err(msg)
            }
        }
    }
}

fn zeroize_string(secret: &mut String) {
    // SAFETY: writing ASCII zeroes preserves UTF-8 validity before clearing.
    unsafe {
        secret.as_bytes_mut().fill(0);
    }
    secret.clear();
}

#[derive(Debug)]
enum JsonValue {
    Object(Vec<(String, JsonValue)>),
    Array(Vec<JsonValue>),
    String(String),
    Primitive,
}

impl JsonValue {
    fn get(&self, key: &str) -> Option<&JsonValue> {
        let Self::Object(entries) = self else {
            return None;
        };
        entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

fn parse_json(input: &str) -> Option<JsonValue> {
    let mut parser = JsonParser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    let val = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos == parser.bytes.len() {
        Some(val)
    } else {
        None
    }
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\n' | b'\r' | b'\t') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self, depth: usize) -> Option<JsonValue> {
        if depth > 64 {
            return None;
        }
        self.skip_ws();
        match self.peek()? {
            b'{' => self.parse_object(depth + 1),
            b'[' => self.parse_array(depth + 1),
            b'"' => self.parse_string().map(JsonValue::String),
            b't' => self.consume_literal(b"true").map(|_| JsonValue::Primitive),
            b'f' => self.consume_literal(b"false").map(|_| JsonValue::Primitive),
            b'n' => self.consume_literal(b"null").map(|_| JsonValue::Primitive),
            b'-' | b'0'..=b'9' => self.consume_number().map(|_| JsonValue::Primitive),
            _ => None,
        }
    }

    fn parse_object(&mut self, depth: usize) -> Option<JsonValue> {
        self.pos += 1;
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Some(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return None;
            }
            self.pos += 1;
            let val = self.parse_value(depth)?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Some(JsonValue::Object(entries));
                }
                _ => return None,
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Option<JsonValue> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Some(JsonValue::Array(items));
        }
        loop {
            let val = self.parse_value(depth)?;
            items.push(val);
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(JsonValue::Array(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.peek() != Some(b'"') {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            match b {
                b'"' => {
                    self.pos += 1;
                    return Some(out);
                }
                b'\\' => {
                    self.pos += 1;
                    let esc = *self.bytes.get(self.pos)?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                    return None;
                                }
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return None;
                                }
                                let combined = 0x10000
                                    + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                out.push(char::from_u32(combined)?);
                            } else {
                                out.push(char::from_u32(code as u32)?);
                            }
                        }
                        _ => return None,
                    }
                }
                0x00..=0x1F => return None,
                _ => {
                    let rest = std::str::from_utf8(&self.bytes[self.pos..]).ok()?;
                    let ch = rest.chars().next()?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
        None
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        let slice = self.bytes.get(self.pos..self.pos + 4)?;
        let s = std::str::from_utf8(slice).ok()?;
        let val = u16::from_str_radix(s, 16).ok()?;
        self.pos += 4;
        Some(val)
    }

    fn consume_literal(&mut self, lit: &[u8]) -> Option<()> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Some(())
        } else {
            None
        }
    }

    fn consume_number(&mut self) -> Option<()> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let mut saw_digit = false;
        while let Some(b'0'..=b'9') = self.peek() {
            saw_digit = true;
            self.pos += 1;
        }
        if !saw_digit {
            return None;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            let mut frac = false;
            while let Some(b'0'..=b'9') = self.peek() {
                frac = true;
                self.pos += 1;
            }
            if !frac {
                return None;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let mut exp = false;
            while let Some(b'0'..=b'9') = self.peek() {
                exp = true;
                self.pos += 1;
            }
            if !exp {
                return None;
            }
        }
        if self.pos > start {
            Some(())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_gemini_request_body_escapes_quotes_newlines_and_backslashes() {
        let body = build_gemini_request_body("Say \"hi\"\\\nnext\tline");
        assert_eq!(
            body,
            r#"{"contents":[{"parts":[{"text":"Say \"hi\"\\\nnext\tline"}]}]}"#
        );
        let parsed = parse_json(&body).expect("request body must be valid JSON");
        let text = parsed
            .get("contents")
            .and_then(JsonValue::as_array)
            .and_then(|a| a.first())
            .and_then(|c| c.get("parts"))
            .and_then(JsonValue::as_array)
            .and_then(|p| p.first())
            .and_then(|o| o.get("text"))
            .and_then(JsonValue::as_str);
        assert_eq!(text, Some("Say \"hi\"\\\nnext\tline"));
    }

    #[test]
    fn extract_gemini_response_text_handles_replies_escapes_errors_and_malformed_json() {
        let normal = r#"{"candidates":[{"content":{"parts":[{"text":"Hello from Gemini!"}]}}]}"#;
        assert_eq!(
            extract_gemini_response_text(normal).unwrap(),
            "Hello from Gemini!"
        );

        let escaped = r#"{"candidates":[{"content":{"parts":[{"text":"Line 1\nLine \"2\" \u00e9 \uD83D\uDE00"}]}}]}"#;
        assert_eq!(
            extract_gemini_response_text(escaped).unwrap(),
            "Line 1\nLine \"2\" é 😀"
        );

        let api_err = r#"{"error":{"code":400,"message":"API key not valid. Please pass a valid API key."}}"#;
        assert_eq!(
            extract_gemini_response_text(api_err).unwrap_err(),
            "API key not valid. Please pass a valid API key."
        );

        assert!(extract_gemini_response_text("{not valid json").is_err());
    }

    #[test]
    fn dpapi_gemini_key_save_load_and_clear_round_trip() {
        let dir = std::env::temp_dir().join("luixiang_gemini_key_round_trip_test");
        let _ = fs::remove_dir_all(&dir);

        assert!(!has_gemini_api_key(Some(&dir)));
        let sample = "AIzaSyD-TestKeyForDpapiRoundTrip123456";
        save_gemini_api_key(&dir, &format!("  {sample}\n")).expect("save should succeed");
        assert!(has_gemini_api_key(Some(&dir)));

        let raw_disk = fs::read(dir.join(KEY_FILENAME)).unwrap();
        assert!(!raw_disk.windows(sample.len()).any(|w| w == sample.as_bytes()));

        let loaded = load_gemini_api_key(&dir).expect("load should decrypt stored key");
        assert_eq!(loaded, sample);

        clear_gemini_api_key(&dir).expect("clear should succeed");
        assert!(!has_gemini_api_key(Some(&dir)));
        assert!(load_gemini_api_key(&dir).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
