use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsWallpaperDto {
    pub path: String,
    pub exists: bool,
    pub data_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutostartStatusDto {
    pub enabled: bool,
    pub executable_path: String,
}

// ============================================================================
// Windows Desktop Wallpaper (`SPI_GETDESKWALLPAPER` / `SPI_SETDESKWALLPAPER`) & Autostart
// ============================================================================

const MAX_WALLPAPER_BYTES: usize = 25 * 1024 * 1024;
#[cfg(windows)]
const AUTOSTART_REGISTRY_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
#[cfg(windows)]
const AUTOSTART_REGISTRY_VALUE: &str = "LuixiangNotch";

/// Validates and decodes an image data URL (`data:image/(png|jpeg|jpg|webp|bmp);base64,...`),
/// returning `(canonical_ext, decoded_bytes)`.
pub fn parse_wallpaper_data_url(data_url: &str) -> Result<(&'static str, Vec<u8>), String> {
    use base64::Engine as _;

    let trimmed = data_url.trim();
    let (header, payload) = trimmed
        .split_once(',')
        .ok_or_else(|| "Wallpaper data URL must contain a comma separator".to_string())?;

    let header_lower = header.trim().to_ascii_lowercase();
    let subtype = header_lower
        .strip_prefix("data:image/")
        .and_then(|rest| rest.strip_suffix(";base64"))
        .ok_or_else(|| {
            "Wallpaper data URL must use format data:image/(png|jpeg|jpg|webp|bmp);base64,..."
                .to_string()
        })?;

    let ext = match subtype {
        "png" => "png",
        "jpeg" | "jpg" => "jpg",
        "webp" => "webp",
        "bmp" => "bmp",
        _ => {
            return Err(format!(
                "Unsupported wallpaper image format '{subtype}'; expected png, jpeg, jpg, webp, or bmp"
            ));
        }
    };

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(payload.trim())
        .map_err(|e| format!("Invalid wallpaper base64 payload: {e}"))?;

    if bytes.is_empty() {
        return Err("Wallpaper image payload cannot be empty".to_string());
    }
    if bytes.len() > MAX_WALLPAPER_BYTES {
        return Err(format!(
            "Wallpaper image exceeds 25 MiB limit ({} bytes)",
            bytes.len()
        ));
    }

    Ok((ext, bytes))
}

/// Sanitizes a wallpaper filename stem, keeping ASCII alphanumeric/`-`/`_`, stripping
/// path separators and extensions, defaulting to `"custom"` if empty, max 48 chars.
pub fn sanitize_wallpaper_stem(name: &str) -> String {
    let file_part = name.trim().rsplit(['/', '\\']).next().unwrap_or("");
    let without_ext = match file_part.rsplit_once('.') {
        Some((stem, _)) => stem,
        None => file_part,
    };

    let sanitized: String = without_ext
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(48)
        .collect();

    if sanitized.is_empty() {
        "custom".to_string()
    } else {
        sanitized
    }
}

#[cfg(windows)]
fn wallpaper_mime_from_extension(path: &std::path::Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "bmp" => Some("image/bmp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

#[cfg(windows)]
fn encode_wallpaper_file_data_url(path: &std::path::Path) -> Option<String> {
    use base64::Engine as _;

    let mime = wallpaper_mime_from_extension(path)?;
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() == 0 || meta.len() > MAX_WALLPAPER_BYTES as u64 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    if bytes.is_empty() || bytes.len() > MAX_WALLPAPER_BYTES {
        return None;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Some(format!("data:{mime};base64,{b64}"))
}

#[cfg(windows)]
fn to_wide_null(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Reads the active Windows desktop wallpaper path and base64 data URL (if <= 25 MiB).
pub fn get_windows_wallpaper() -> Result<WindowsWallpaperDto, String> {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::path::Path;
        use windows::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETDESKWALLPAPER,
        };

        let mut buf = vec![0u16; 1024];
        unsafe {
            SystemParametersInfoW(
                SPI_GETDESKWALLPAPER,
                buf.len() as u32,
                Some(buf.as_mut_ptr() as *mut c_void),
                Default::default(),
            )
            .map_err(|e| format!("SystemParametersInfoW(SPI_GETDESKWALLPAPER) failed: {e}"))?;
        }

        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let path = String::from_utf16_lossy(&buf[..end]).trim().to_string();
        let file_path = Path::new(&path);
        let exists = !path.is_empty() && file_path.is_file();
        let data_url = if exists {
            encode_wallpaper_file_data_url(file_path)
        } else {
            None
        };

        Ok(WindowsWallpaperDto {
            path,
            exists,
            data_url,
        })
    }

    #[cfg(not(windows))]
    {
        Ok(WindowsWallpaperDto {
            path: String::new(),
            exists: false,
            data_url: None,
        })
    }
}

/// Saves a base64 image data URL under `%LOCALAPPDATA%\Luixiang\wallpapers` and applies it
/// as the Windows desktop wallpaper via `SPI_SETDESKWALLPAPER`.
pub fn set_windows_wallpaper_from_data_url(
    data_url: &str,
    name: &str,
) -> Result<WindowsWallpaperDto, String> {
    let (ext, bytes) = parse_wallpaper_data_url(data_url)?;
    let stem = sanitize_wallpaper_stem(name);

    let local_appdata = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(std::path::PathBuf::from)
        .ok_or_else(|| "LOCALAPPDATA environment variable is not available".to_string())?;
    let wallpapers_dir = local_appdata.join("Luixiang").join("wallpapers");
    std::fs::create_dir_all(&wallpapers_dir)
        .map_err(|e| format!("Failed to create wallpapers directory: {e}"))?;

    let target_path = wallpapers_dir.join(format!("wallpaper_{stem}.{ext}"));
    let tmp_path = wallpapers_dir.join(format!(".wallpaper_{stem}_{}.tmp", std::process::id()));

    if let Err(e) = std::fs::write(&tmp_path, &bytes) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!("Failed to write temporary wallpaper file: {e}"));
    }
    if let Err(e) = std::fs::rename(&tmp_path, &target_path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!("Failed to commit wallpaper file: {e}"));
    }

    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use windows::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
        };

        let path_str = target_path.to_string_lossy().to_string();
        let mut wide_path = to_wide_null(&path_str);

        unsafe {
            SystemParametersInfoW(
                SPI_SETDESKWALLPAPER,
                0,
                Some(wide_path.as_mut_ptr() as *mut c_void),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )
            .map_err(|e| format!("SystemParametersInfoW(SPI_SETDESKWALLPAPER) failed: {e}"))?;
        }

        Ok(WindowsWallpaperDto {
            path: path_str,
            exists: true,
            data_url: Some(data_url.to_string()),
        })
    }

    #[cfg(not(windows))]
    {
        let _ = target_path;
        Err("Setting Windows desktop wallpaper is only supported on Windows".to_string())
    }
}

#[cfg(windows)]
struct RegKeyGuard(windows::Win32::System::Registry::HKEY);

#[cfg(windows)]
impl Drop for RegKeyGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::System::Registry::RegCloseKey(self.0);
        }
    }
}

fn current_executable_path_string() -> Result<String, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Failed to resolve current executable path: {e}"))?;
    Ok(exe.to_string_lossy().to_string())
}

/// Queries whether Luixiang opt-in autostart is registered in
/// `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`"LuixiangNotch"`).
pub fn get_windows_autostart() -> Result<AutostartStatusDto, String> {
    let executable_path = current_executable_path_string()?;

    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS};
        use windows::Win32::System::Registry::{
            RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE,
        };

        let subkey_wide = to_wide_null(AUTOSTART_REGISTRY_SUBKEY);
        let value_wide = to_wide_null(AUTOSTART_REGISTRY_VALUE);
        let mut hkey = HKEY::default();

        let open_err = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey_wide.as_ptr()),
                0,
                KEY_QUERY_VALUE,
                &mut hkey,
            )
        };

        if open_err == ERROR_FILE_NOT_FOUND {
            return Ok(AutostartStatusDto {
                enabled: false,
                executable_path,
            });
        }
        if open_err != ERROR_SUCCESS {
            return Err(format!(
                "RegOpenKeyExW(Run, KEY_QUERY_VALUE) failed: {:?}",
                open_err
            ));
        }
        let guard = RegKeyGuard(hkey);

        let mut data_len: u32 = 0;
        let query_err = unsafe {
            RegQueryValueExW(
                guard.0,
                PCWSTR(value_wide.as_ptr()),
                None,
                None,
                None,
                Some(&mut data_len),
            )
        };

        let enabled = if query_err == ERROR_SUCCESS || query_err == ERROR_MORE_DATA {
            data_len > 0
        } else if query_err == ERROR_FILE_NOT_FOUND {
            false
        } else {
            return Err(format!(
                "RegQueryValueExW(LuixiangNotch) failed: {:?}",
                query_err
            ));
        };

        Ok(AutostartStatusDto {
            enabled,
            executable_path,
        })
    }

    #[cfg(not(windows))]
    {
        Ok(AutostartStatusDto {
            enabled: false,
            executable_path,
        })
    }
}

/// Enables or disables Luixiang opt-in autostart in
/// `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`"LuixiangNotch"`).
pub fn set_windows_autostart(enabled: bool) -> Result<AutostartStatusDto, String> {
    let executable_path = current_executable_path_string()?;

    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
        use windows::Win32::System::Registry::{
            RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE,
            REG_SZ,
        };

        let subkey_wide = to_wide_null(AUTOSTART_REGISTRY_SUBKEY);
        let value_wide = to_wide_null(AUTOSTART_REGISTRY_VALUE);
        let mut hkey = HKEY::default();

        let open_err = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey_wide.as_ptr()),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            )
        };

        if !enabled && open_err == ERROR_FILE_NOT_FOUND {
            return Ok(AutostartStatusDto {
                enabled: false,
                executable_path,
            });
        }
        if open_err != ERROR_SUCCESS {
            return Err(format!(
                "RegOpenKeyExW(Run, KEY_SET_VALUE) failed: {:?}",
                open_err
            ));
        }
        let guard = RegKeyGuard(hkey);

        if enabled {
            let quoted_command = format!("\"{executable_path}\"");
            let data_wide = to_wide_null(&quoted_command);
            let data_bytes = unsafe {
                std::slice::from_raw_parts(
                    data_wide.as_ptr() as *const u8,
                    data_wide.len() * std::mem::size_of::<u16>(),
                )
            };
            let set_err = unsafe {
                RegSetValueExW(
                    guard.0,
                    PCWSTR(value_wide.as_ptr()),
                    0,
                    REG_SZ,
                    Some(data_bytes),
                )
            };
            if set_err != ERROR_SUCCESS {
                return Err(format!(
                    "RegSetValueExW(LuixiangNotch) failed: {:?}",
                    set_err
                ));
            }
        } else {
            let del_err = unsafe { RegDeleteValueW(guard.0, PCWSTR(value_wide.as_ptr())) };
            if del_err != ERROR_SUCCESS && del_err != ERROR_FILE_NOT_FOUND {
                return Err(format!(
                    "RegDeleteValueW(LuixiangNotch) failed: {:?}",
                    del_err
                ));
            }
        }

        Ok(AutostartStatusDto {
            enabled,
            executable_path,
        })
    }

    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err("Windows autostart is only supported on Windows".to_string())
    }
}
