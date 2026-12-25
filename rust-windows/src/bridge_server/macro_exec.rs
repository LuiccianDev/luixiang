//! Safe, strictly whitelisted Windows macro & power-profile executor for DeskDeck Control Deck.
//!
//! Security & stability guarantees:
//! - Zero shell invocation (`cmd /C` / `powershell -Command` are never used).
//! - Only explicitly whitelisted desktop apps, hotkeys, and Windows power-scheme GUIDs execute.
//! - Missing applications (e.g. Steam or Discord not installed) return a clear, localized error
//!   instead of failing silently or crashing.
//! - Per-action cooldown prevents accidental touch-spam from freezing the host.

use std::collections::HashMap;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_CONTROL, VK_ESCAPE, VK_F10, VK_LWIN, VK_MENU, VK_SHIFT, VK_SNAPSHOT,
};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MACRO_COOLDOWN: Duration = Duration::from_millis(650);

const GUID_POWER_SAVER: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";
const GUID_BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
const GUID_HIGH_PERF: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
const GUID_ULTIMATE_PERF: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";

fn cooldown_map() -> &'static Mutex<HashMap<String, Instant>> {
    static MAP: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(super) fn check_and_record_cooldown(key: &str, now: Instant) -> Result<(), String> {
    let mut guard = cooldown_map()
        .lock()
        .map_err(|_| "Cooldown lock error".to_string())?;
    guard.retain(|_, ts| now.duration_since(*ts) < MACRO_COOLDOWN * 10);
    if let Some(prev) = guard.get(key) {
        if now.duration_since(*prev) < MACRO_COOLDOWN {
            return Err("Espera un momento antes de repetir esta acción.".to_string());
        }
    }
    if guard.len() >= 128 && !guard.contains_key(key) {
        return Err("Demasiadas acciones simultáneas.".to_string());
    }
    guard.insert(key.to_string(), now);
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum WhitelistedMacro {
    LaunchApp(&'static str),
    Hotkey(&'static str),
    PowerPlan(&'static str),
    EventOnly,
}

pub(super) fn classify_whitelisted_macro(
    action_type: &str,
    payload: &str,
) -> Result<WhitelistedMacro, String> {
    let kind = action_type.trim().to_ascii_uppercase();
    let raw = payload.trim();
    let lower = raw.to_ascii_lowercase();
    let upper = raw.to_ascii_uppercase();

    match kind.as_str() {
        "APP_LAUNCH" => match lower.as_str() {
            "steam" => Ok(WhitelistedMacro::LaunchApp("steam")),
            "discord" => Ok(WhitelistedMacro::LaunchApp("discord")),
            "spotify" => Ok(WhitelistedMacro::LaunchApp("spotify")),
            "wt.exe" | "terminal" => Ok(WhitelistedMacro::LaunchApp("terminal")),
            "warp" | "warp.exe" => Ok(WhitelistedMacro::LaunchApp("warp")),
            "antigravity" | "antigravity.exe" => Ok(WhitelistedMacro::LaunchApp("antigravity")),
            "whatsapp" | "whatsapp.exe" => Ok(WhitelistedMacro::LaunchApp("whatsapp")),
            "code" | "vscode" => Ok(WhitelistedMacro::LaunchApp("code")),
            "explorer" | "files" => Ok(WhitelistedMacro::LaunchApp("explorer")),
            "browser" | "edge" | "chrome" => Ok(WhitelistedMacro::LaunchApp("browser")),
            "chat_dock" => Ok(WhitelistedMacro::EventOnly),
            _ => Err(format!(
                "Aplicación '{raw}' no está en la lista blanca de seguridad."
            )),
        },
        "HOTKEY" => match upper.as_str() {
            "F12" | "SCREENSHOT" | "WIN+PRTSC" => Ok(WhitelistedMacro::Hotkey("SCREENSHOT")),
            "WIN+SHIFT+S" => Ok(WhitelistedMacro::Hotkey("WIN+SHIFT+S")),
            "ALT+F10" => Ok(WhitelistedMacro::Hotkey("ALT+F10")),
            "ALT+R" => Ok(WhitelistedMacro::Hotkey("ALT+R")),
            "CTRL+SHIFT+M" => Ok(WhitelistedMacro::Hotkey("CTRL+SHIFT+M")),
            "CTRL+SHIFT+D" => Ok(WhitelistedMacro::Hotkey("CTRL+SHIFT+D")),
            "CTRL+SHIFT+ESC" => Ok(WhitelistedMacro::Hotkey("CTRL+SHIFT+ESC")),
            _ => Err(format!(
                "Atajo '{raw}' no está permitido en la lista blanca."
            )),
        },
        "SYSTEM" => match lower.as_str() {
            "power_plan_high" => Ok(WhitelistedMacro::PowerPlan("performance")),
            "power_plan_silent" => Ok(WhitelistedMacro::PowerPlan("silent")),
            "power_plan_gaming" => Ok(WhitelistedMacro::PowerPlan("gaming")),
            // PC Controls (lock/display_sleep) and local app settings remain event-only per user spec
            "open_settings" | "lock_workstation" | "display_sleep" => {
                Ok(WhitelistedMacro::EventOnly)
            }
            _ => Err(format!("Acción de sistema '{raw}' no permitida.")),
        },
        "MEDIA" => Ok(WhitelistedMacro::EventOnly),
        "OBS" | "WEBHOOK" => {
            if raw.is_empty() {
                Err(format!(
                    "La acción '{kind}' requiere un payload no vacío."
                ))
            } else {
                Ok(WhitelistedMacro::EventOnly)
            }
        }
        _ => Err(format!("Tipo de macro '{action_type}' no soportado.")),
    }
}

fn env_path(var: &str, rel: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(|base| PathBuf::from(base).join(rel))
}

fn first_existing(candidates: &[Option<PathBuf>]) -> Option<PathBuf> {
    candidates
        .iter()
        .flatten()
        .find(|p| p.is_file())
        .cloned()
}

fn spawn_detached(exe: &Path, args: &[&str]) -> Result<(), String> {
    Command::new(exe)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("No se pudo iniciar {}: {e}", exe.display()))
}

fn launch_whitelisted_app(app_key: &str) -> Result<String, String> {
    match app_key {
        "steam" => {
            let candidates = [
                Some(PathBuf::from(r"C:\Program Files (x86)\Steam\steam.exe")),
                Some(PathBuf::from(r"C:\Program Files\Steam\steam.exe")),
                env_path("LOCALAPPDATA", r"Steam\steam.exe"),
            ];
            let exe = first_existing(&candidates)
                .ok_or_else(|| "Steam no está instalado en esta PC.".to_string())?;
            spawn_detached(&exe, &[])?;
            Ok("Steam iniciado.".to_string())
        }
        "discord" => {
            if let Some(updater) = env_path("LOCALAPPDATA", r"Discord\Update.exe").filter(|p| p.is_file()) {
                spawn_detached(&updater, &["--processStart", "Discord.exe"])?;
                return Ok("Discord iniciado.".to_string());
            }
            let candidates = [
                env_path("LOCALAPPDATA", r"Discord\Discord.exe"),
                env_path("LOCALAPPDATA", r"DiscordPTB\Update.exe"),
            ];
            let exe = first_existing(&candidates)
                .ok_or_else(|| "Discord no está instalado en esta PC.".to_string())?;
            spawn_detached(&exe, &[])?;
            Ok("Discord iniciado.".to_string())
        }
        "spotify" => {
            let candidates = [
                env_path("APPDATA", r"Spotify\Spotify.exe"),
                env_path("LOCALAPPDATA", r"Microsoft\WindowsApps\Spotify.exe"),
                env_path("LOCALAPPDATA", r"Spotify\Spotify.exe"),
            ];
            let exe = first_existing(&candidates)
                .ok_or_else(|| "Spotify no está instalado en esta PC.".to_string())?;
            spawn_detached(&exe, &[])?;
            Ok("Spotify iniciado.".to_string())
        }
        "code" => {
            let candidates = [
                env_path("LOCALAPPDATA", r"Programs\Microsoft VS Code\Code.exe"),
                Some(PathBuf::from(r"C:\Program Files\Microsoft VS Code\Code.exe")),
            ];
            let exe = first_existing(&candidates)
                .ok_or_else(|| "VS Code no está instalado en esta PC.".to_string())?;
            spawn_detached(&exe, &[])?;
            Ok("VS Code iniciado.".to_string())
        }
        "terminal" => {
            let candidates = [
                env_path("LOCALAPPDATA", r"Microsoft\WindowsApps\wt.exe"),
                Some(PathBuf::from(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe")),
            ];
            let exe = first_existing(&candidates)
                .ok_or_else(|| "Terminal no disponible en esta PC.".to_string())?;
            spawn_detached(&exe, &[])?;
            Ok("Terminal abierto.".to_string())
        }
        "warp" => {
            let candidates = [
                env_path("LOCALAPPDATA", r"Programs\Warp\warp.exe"),
                Some(PathBuf::from(r"C:\Program Files\Warp\warp.exe")),
            ];
            let exe = first_existing(&candidates)
                .ok_or_else(|| "Warp no está instalado en esta PC.".to_string())?;
            spawn_detached(&exe, &[])?;
            Ok("Warp iniciado.".to_string())
        }
        "antigravity" => {
            let candidates = [
                env_path("LOCALAPPDATA", r"Programs\antigravity\Antigravity.exe"),
                env_path("LOCALAPPDATA", r"Programs\Antigravity IDE\Antigravity.exe"),
                Some(PathBuf::from(r"C:\Program Files\Antigravity\Antigravity.exe")),
            ];
            let exe = first_existing(&candidates)
                .ok_or_else(|| "Antigravity no está instalado en esta PC.".to_string())?;
            spawn_detached(&exe, &[])?;
            Ok("Antigravity iniciado.".to_string())
        }
        "whatsapp" => {
            let direct_candidates = [
                env_path("LOCALAPPDATA", r"WhatsApp\WhatsApp.exe"),
                env_path("LOCALAPPDATA", r"Microsoft\WindowsApps\WhatsApp.exe"),
            ];
            if let Some(exe) = first_existing(&direct_candidates) {
                spawn_detached(&exe, &[])?;
                return Ok("WhatsApp iniciado.".to_string());
            }
            const WA_MSIX_PKG: &str = "5319275A.WhatsAppDesktop_cv1g1gvanyjgm";
            let has_msix = env_path("LOCALAPPDATA", &format!(r"Packages\{WA_MSIX_PKG}"))
                .is_some_and(|p| p.is_dir());
            if has_msix {
                let explorer = PathBuf::from(r"C:\Windows\explorer.exe");
                spawn_detached(&explorer, &[r"shell:AppsFolder\5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App"])?;
                return Ok("WhatsApp iniciado.".to_string());
            }
            Err("WhatsApp no está instalado en esta PC.".to_string())
        }
        "explorer" => {
            let exe = PathBuf::from(r"C:\Windows\explorer.exe");
            spawn_detached(&exe, &[])?;
            Ok("Explorador de archivos abierto.".to_string())
        }
        "browser" => {
            let candidates = [
                Some(PathBuf::from(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe")),
                Some(PathBuf::from(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe")),
                Some(PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe")),
            ];
            let exe = first_existing(&candidates)
                .ok_or_else(|| "No se encontró navegador (Edge/Chrome) instalado.".to_string())?;
            spawn_detached(&exe, &[])?;
            Ok("Navegador iniciado.".to_string())
        }
        _ => Err("Aplicación no permitida.".to_string()),
    }
}

#[cfg(windows)]
fn make_key_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

#[cfg(windows)]
fn send_key_chord(keys: &[VIRTUAL_KEY]) -> Result<(), String> {
    let mut inputs = Vec::with_capacity(keys.len() * 2);
    for &vk in keys {
        inputs.push(make_key_input(vk, false));
    }
    for &vk in keys.iter().rev() {
        inputs.push(make_key_input(vk, true));
    }
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        Err("Windows bloqueó el envío del atajo (posible ventana elevada/UAC).".to_string())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn execute_whitelisted_hotkey(hotkey: &str) -> Result<String, String> {
    match hotkey {
        "SCREENSHOT" => {
            send_key_chord(&[VK_LWIN, VK_SNAPSHOT])?;
            Ok("Captura guardada en Imágenes\\Capturas de pantalla.".to_string())
        }
        "WIN+SHIFT+S" => {
            send_key_chord(&[VK_LWIN, VK_SHIFT, VIRTUAL_KEY(0x53)])?;
            Ok("Herramienta de recorte abierta.".to_string())
        }
        "ALT+F10" => {
            send_key_chord(&[VK_MENU, VK_F10])?;
            Ok("Save Clip (Alt+F10) enviado.".to_string())
        }
        "ALT+R" => {
            send_key_chord(&[VK_MENU, VIRTUAL_KEY(0x52)])?;
            Ok("FPS Overlay (Alt+R) enviado.".to_string())
        }
        "CTRL+SHIFT+M" => {
            send_key_chord(&[VK_CONTROL, VK_SHIFT, VIRTUAL_KEY(0x4D)])?;
            Ok("Atajo Mic Mute enviado.".to_string())
        }
        "CTRL+SHIFT+D" => {
            send_key_chord(&[VK_CONTROL, VK_SHIFT, VIRTUAL_KEY(0x44)])?;
            Ok("Atajo Deafen enviado.".to_string())
        }
        "CTRL+SHIFT+ESC" => {
            send_key_chord(&[VK_CONTROL, VK_SHIFT, VK_ESCAPE])?;
            Ok("Administrador de tareas abierto.".to_string())
        }
        _ => Err("Atajo no permitido.".to_string()),
    }
}

#[cfg(not(windows))]
fn execute_whitelisted_hotkey(_hotkey: &str) -> Result<String, String> {
    Err("Los atajos nativos solo están disponibles en Windows.".to_string())
}

pub(super) fn parse_powercfg_available_guids(stdout: &str) -> Vec<String> {
    let mut guids = Vec::new();
    for token in stdout.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| !c.is_ascii_hexdigit() && c != '-');
        if cleaned.len() == 36
            && cleaned.chars().nth(8) == Some('-')
            && cleaned.chars().nth(13) == Some('-')
            && cleaned.chars().nth(18) == Some('-')
            && cleaned.chars().nth(23) == Some('-')
        {
            guids.push(cleaned.to_ascii_lowercase());
        }
    }
    guids
}

pub(super) fn select_power_guid_for_profile(
    profile: &str,
    available_guids: &[String],
) -> (&'static str, &'static str) {
    let has = |g: &str| available_guids.iter().any(|x| x.eq_ignore_ascii_case(g));
    match profile {
        "silent" => {
            if has(GUID_POWER_SAVER) {
                (GUID_POWER_SAVER, "Ahorro de energía")
            } else {
                (GUID_BALANCED, "Equilibrado (fallback Modern Standby)")
            }
        }
        "gaming" | "performance" => {
            if has(GUID_HIGH_PERF) {
                (GUID_HIGH_PERF, "Alto rendimiento")
            } else if has(GUID_ULTIMATE_PERF) {
                (GUID_ULTIMATE_PERF, "Máximo rendimiento")
            } else {
                (GUID_BALANCED, "Equilibrado (fallback Modern Standby)")
            }
        }
        _ => (GUID_BALANCED, "Equilibrado"),
    }
}

pub(super) fn apply_windows_power_profile(profile: &str) -> Result<String, String> {
    check_and_record_cooldown(&format!("power:{profile}"), Instant::now())?;

    let mut list_cmd = Command::new("powercfg");
    list_cmd.arg("/list");
    #[cfg(windows)]
    list_cmd.creation_flags(CREATE_NO_WINDOW);
    let list_out = list_cmd
        .output()
        .map_err(|e| format!("No se pudo consultar planes de energía (powercfg): {e}"))?;

    let stdout = String::from_utf8_lossy(&list_out.stdout);
    let available = parse_powercfg_available_guids(&stdout);
    let (target_guid, plan_label) = select_power_guid_for_profile(profile, &available);

    let mut set_cmd = Command::new("powercfg");
    set_cmd.args(["/setactive", target_guid]);
    #[cfg(windows)]
    set_cmd.creation_flags(CREATE_NO_WINDOW);
    let status = set_cmd
        .status()
        .map_err(|e| format!("No se pudo aplicar el plan de energía: {e}"))?;

    if status.success() {
        Ok(format!("Plan de energía aplicado: {plan_label}"))
    } else {
        Err(format!(
            "Windows rechazó el cambio al plan {plan_label} (código {:?}).",
            status.code()
        ))
    }
}

pub(super) fn execute_whitelisted_macro(
    action_type: &str,
    payload: &str,
    label: &str,
) -> Result<String, String> {
    let classified = classify_whitelisted_macro(action_type, payload)?;
    // SEC-M7: Canonical cooldown key prevents casing/alias bypass and unbounded map growth.
    let cooldown_key = match &classified {
        WhitelistedMacro::LaunchApp(app) => format!("app:{app}"),
        WhitelistedMacro::Hotkey(hk) => format!("hotkey:{hk}"),
        WhitelistedMacro::PowerPlan(plan) => format!("power:{plan}"),
        WhitelistedMacro::EventOnly => {
            format!("event:{}", action_type.trim().to_ascii_uppercase())
        }
    };
    check_and_record_cooldown(&cooldown_key, Instant::now())?;

    match classified {
        WhitelistedMacro::LaunchApp(app) => launch_whitelisted_app(app),
        WhitelistedMacro::Hotkey(hk) => execute_whitelisted_hotkey(hk),
        WhitelistedMacro::PowerPlan(plan) => apply_windows_power_profile(plan),
        WhitelistedMacro::EventOnly => Ok(format!("Action dispatched: {label}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitelist_accepts_approved_apps_and_hotkeys_and_blocks_game_bar_and_shells() {
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "steam").unwrap(),
            WhitelistedMacro::LaunchApp("steam")
        );
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "discord").unwrap(),
            WhitelistedMacro::LaunchApp("discord")
        );
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "spotify").unwrap(),
            WhitelistedMacro::LaunchApp("spotify")
        );
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "warp").unwrap(),
            WhitelistedMacro::LaunchApp("warp")
        );
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "warp.exe").unwrap(),
            WhitelistedMacro::LaunchApp("warp")
        );
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "antigravity").unwrap(),
            WhitelistedMacro::LaunchApp("antigravity")
        );
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "Antigravity.exe").unwrap(),
            WhitelistedMacro::LaunchApp("antigravity")
        );
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "whatsapp").unwrap(),
            WhitelistedMacro::LaunchApp("whatsapp")
        );
        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "whatsapp.exe").unwrap(),
            WhitelistedMacro::LaunchApp("whatsapp")
        );
        assert_eq!(
            classify_whitelisted_macro("HOTKEY", "F12").unwrap(),
            WhitelistedMacro::Hotkey("SCREENSHOT")
        );
        assert_eq!(
            classify_whitelisted_macro("HOTKEY", "ALT+F10").unwrap(),
            WhitelistedMacro::Hotkey("ALT+F10")
        );
        assert_eq!(
            classify_whitelisted_macro("HOTKEY", "ALT+R").unwrap(),
            WhitelistedMacro::Hotkey("ALT+R")
        );

        assert_eq!(
            classify_whitelisted_macro("APP_LAUNCH", "chat_dock").unwrap(),
            WhitelistedMacro::EventOnly
        );
        assert_eq!(
            classify_whitelisted_macro("OBS", "toggle_stream").unwrap(),
            WhitelistedMacro::EventOnly
        );
        assert_eq!(
            classify_whitelisted_macro("OBS", "scene:Main").unwrap(),
            WhitelistedMacro::EventOnly
        );
        assert_eq!(
            classify_whitelisted_macro("WEBHOOK", "https://hooks.local/stream").unwrap(),
            WhitelistedMacro::EventOnly
        );

        // Blocked: Game Bar, arbitrary shell/executables, empty OBS/WEBHOOK payloads
        assert!(classify_whitelisted_macro("HOTKEY", "WIN+G").is_err());
        assert!(classify_whitelisted_macro("APP_LAUNCH", "cmd.exe /c whoami").is_err());
        assert!(classify_whitelisted_macro("APP_LAUNCH", "powershell.exe").is_err());
        assert!(classify_whitelisted_macro("APP_LAUNCH", "warp.exe /c whoami").is_err());
        assert!(classify_whitelisted_macro("OBS", "").is_err());
        assert!(classify_whitelisted_macro("OBS", "   ").is_err());
        assert!(classify_whitelisted_macro("WEBHOOK", "").is_err());
        assert!(classify_whitelisted_macro("WEBHOOK", "   ").is_err());
    }

    #[test]
    fn powercfg_parser_and_modern_standby_fallback_work() {
        let sample = "\
Existing Power Schemes (* Active)
-----------------------------------
Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced) *
Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
";
        let guids = parse_powercfg_available_guids(sample);
        assert_eq!(guids.len(), 2);
        assert_eq!(
            select_power_guid_for_profile("performance", &guids).0,
            GUID_HIGH_PERF
        );
        // Silent falls back safely to Balanced when Power Saver GUID is absent
        assert_eq!(
            select_power_guid_for_profile("silent", &guids).0,
            GUID_BALANCED
        );

        // Modern Standby laptop with only Balanced
        let only_balanced = vec![GUID_BALANCED.to_string()];
        assert_eq!(
            select_power_guid_for_profile("gaming", &only_balanced).0,
            GUID_BALANCED
        );
    }

    #[test]
    fn cooldown_blocks_rapid_duplicate_macro_triggers() {
        let now = Instant::now();
        assert!(check_and_record_cooldown("test:rapid_key", now).is_ok());
        assert!(check_and_record_cooldown("test:rapid_key", now + Duration::from_millis(100)).is_err());
        assert!(check_and_record_cooldown("test:rapid_key", now + Duration::from_millis(700)).is_ok());
    }
}
