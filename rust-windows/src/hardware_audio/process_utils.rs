/// Maps a Windows executable stem to UI display name, accent color, and glyph.
pub fn classify_audio_session_app(exe_or_name: &str) -> (&'static str, &'static str, &'static str) {
    let lower = exe_or_name.trim().to_ascii_lowercase();
    if lower.contains("spotify") {
        ("Spotify", "#1DB954", "music")
    } else if lower.contains("chrome")
        || lower.contains("msedge")
        || lower.contains("firefox")
        || lower.contains("brave")
    {
        let label = if lower.contains("msedge") {
            "Edge"
        } else if lower.contains("firefox") {
            "Firefox"
        } else if lower.contains("brave") {
            "Brave"
        } else {
            "Chrome"
        };
        (label, "#38BDF8", "browser")
    } else if lower.contains("discord")
        || lower.contains("teams")
        || lower.contains("zoom")
        || lower.contains("meet")
    {
        let label = if lower.contains("discord") {
            "Discord"
        } else if lower.contains("teams") {
            "Teams"
        } else {
            "Zoom"
        };
        (label, "#818CF8", "call")
    } else if lower.contains("vlc")
        || lower.contains("foobar")
        || lower.contains("music")
        || lower.contains("tidal")
    {
        ("Media Player", "#F472B6", "music")
    } else {
        ("Audio App", "#A78BFA", "podcast")
    }
}

#[cfg(windows)]
pub(super) struct ComApartmentGuard(bool);

#[cfg(windows)]
impl ComApartmentGuard {
    pub(super) fn init_mta() -> Self {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        // S_OK (0) or S_FALSE (1) means we owe a CoUninitialize; RPC_E_CHANGED_MODE means STA already init.
        Self(hr.is_ok())
    }
}

#[cfg(windows)]
impl Drop for ComApartmentGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

#[cfg(windows)]
pub fn resolve_process_image_path(pid: u32) -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    if pid == 0 || pid == 4 {
        return None;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

#[cfg(windows)]
pub(super) fn resolve_process_exe_name(pid: u32) -> Option<String> {
    let path = resolve_process_image_path(pid)?;
    let fname = path.rsplit(['\\', '/']).next().unwrap_or(&path);
    let stem = fname.strip_suffix(".exe").unwrap_or(fname);
    Some(stem.to_string())
}
