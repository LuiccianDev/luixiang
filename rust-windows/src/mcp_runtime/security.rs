use super::*;

/// Resolves the current Windows User SID (e.g., `S-1-5-21-...`) via `OpenProcessToken` +
/// `GetTokenInformation(TokenUser)` + `ConvertSidToStringSidW`.
pub fn current_user_sid() -> String {
    #[cfg(windows)]
    {
        if let Some(sid) = resolve_windows_current_user_sid() {
            return sid;
        }
    }
    std::env::var("USERNAME").unwrap_or_else(|_| "local-user".to_string())
}

pub fn default_user_pipe_path() -> String {
    build_user_named_pipe_path(&current_user_sid())
}

#[cfg(windows)]
fn resolve_windows_current_user_sid() -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;

        let mut needed: u32 = 0;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
        if needed == 0 {
            let _ = CloseHandle(token);
            return None;
        }

        let mut buf = vec![0u8; needed as usize];
        let ok = GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr() as *mut c_void),
            needed,
            &mut needed,
        )
        .is_ok();
        let _ = CloseHandle(token);
        if !ok {
            return None;
        }

        let token_user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut sid_pwstr = PWSTR::null();
        if ConvertSidToStringSidW(token_user.User.Sid, &mut sid_pwstr).is_err()
            || sid_pwstr.is_null()
        {
            return None;
        }
        let sid_str = sid_pwstr.to_string().ok();
        let _ = LocalFree(HLOCAL(sid_pwstr.0 as *mut c_void));
        sid_str
    }
}

#[derive(Debug, Clone)]
pub struct PeerProcessInfo {
    pub client_pid: u32,
    pub client_executable: String,
    pub is_script_runner: bool,
    pub signer_verified: bool,
}

impl Default for PeerProcessInfo {
    fn default() -> Self {
        Self {
            client_pid: 0,
            client_executable: String::new(),
            is_script_runner: false,
            signer_verified: false,
        }
    }
}

pub fn build_pending_approval_from_peer(
    request_id: impl Into<String>,
    client_name: impl Into<String>,
    title: impl Into<String>,
    summary: impl Into<String>,
    command_preview: Option<String>,
    timeout_secs: u32,
    mirrored_to_android: bool,
    peer: &PeerProcessInfo,
) -> PendingApproval {
    PendingApproval::new_permission(
        request_id,
        client_name,
        summary,
        peer.signer_verified,
        peer.is_script_runner,
        mirrored_to_android,
    )
    .with_execution_metadata(&peer.client_executable, title, command_preview, timeout_secs)
}

#[cfg(windows)]
pub fn inspect_pipe_peer(raw_pipe_handle: isize) -> PeerProcessInfo {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Pipes::GetNamedPipeClientProcessId;

    let mut pid: u32 = 0;
    let ok = unsafe {
        GetNamedPipeClientProcessId(HANDLE(raw_pipe_handle as *mut c_void), &mut pid).is_ok()
    };
    if !ok || pid == 0 {
        return PeerProcessInfo::default();
    }

    let chain = collect_process_chain(pid);
    // If direct peer is our stdio helper (`luixiang-mcp.exe`), inspect its hosting parent.
    let target_pid = chain
        .iter()
        .find(|(_, exe)| !is_luixiang_helper_exe(exe))
        .map(|(p, _)| *p)
        .unwrap_or(pid);

    let target_exe = chain
        .iter()
        .find(|(p, _)| *p == target_pid)
        .map(|(_, exe)| exe.clone())
        .or_else(|| resolve_process_image_path(target_pid))
        .unwrap_or_default();

    let is_script_runner = if chain.first().is_some_and(|(_, e)| is_luixiang_helper_exe(e)) {
        // Check immediate launcher chain before stopping at a non-runner desktop app.
        let mut flagged = is_script_runner_executable(&target_exe);
        if !flagged && is_shell_wrapper(&target_exe) {
            flagged = true;
        }
        flagged
    } else {
        is_script_runner_executable(&target_exe)
    };

    let signer_verified = if target_exe.is_empty() {
        false
    } else {
        verify_authenticode_offline(&target_exe)
    };

    PeerProcessInfo {
        client_pid: pid,
        client_executable: target_exe,
        is_script_runner,
        signer_verified,
    }
}

#[cfg(not(windows))]
pub fn inspect_pipe_peer(_raw_pipe_handle: isize) -> PeerProcessInfo {
    PeerProcessInfo::default()
}

fn is_luixiang_helper_exe(path: &str) -> bool {
    let base = path
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    base == "luixiang-mcp.exe" || base == "luixiang-mcp"
}

fn is_shell_wrapper(path: &str) -> bool {
    is_script_runner_executable(path)
}

#[cfg(windows)]
fn collect_process_chain(start_pid: u32) -> Vec<(u32, String)> {
    use std::collections::HashSet;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut parent_map: HashMap<u32, (u32, String)> = HashMap::new();
    unsafe {
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    let end = entry
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExeFile.len());
                    let exe_name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                    parent_map.insert(entry.th32ProcessID, (entry.th32ParentProcessID, exe_name));
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
    }

    let mut chain = Vec::new();
    let mut visited = HashSet::new();
    let mut cur = start_pid;
    for _ in 0..16 {
        if cur == 0 || cur == 4 || !visited.insert(cur) {
            break;
        }
        let full_path = resolve_process_image_path(cur).or_else(|| {
            parent_map
                .get(&cur)
                .map(|(_, name)| name.clone())
        });
        let Some(exe_path) = full_path else {
            break;
        };
        let base = exe_path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(
            base.as_str(),
            "explorer.exe" | "services.exe" | "svchost.exe" | "wininit.exe" | "csrss.exe" | "smss.exe"
        ) {
            break;
        }
        chain.push((cur, exe_path));
        match parent_map.get(&cur) {
            Some((ppid, _)) if *ppid != cur => cur = *ppid,
            _ => break,
        }
    }
    chain
}

#[cfg(windows)]
fn verify_authenticode_offline(file_path: &str) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::Security::WinTrust::{
        WinVerifyTrust, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
        WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE,
        WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
        WTD_UI_NONE,
    };

    let wide: Vec<u16> = file_path.encode_utf16().chain(Some(0)).collect();
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(wide.as_ptr()),
        hFile: HANDLE::default(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL,
        ..Default::default()
    };

    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let status = unsafe {
        WinVerifyTrust(
            HWND::default(),
            &mut action,
            &mut data as *mut _ as *mut c_void,
        )
    };
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        let _ = WinVerifyTrust(
            HWND::default(),
            &mut action,
            &mut data as *mut _ as *mut c_void,
        );
    }
    status == 0
}

pub fn build_user_sid_sddl(user_sid: &str) -> String {
    let clean = user_sid.trim();
    if clean.starts_with("S-1-") {
        format!("D:P(A;;GA;;;{clean})")
    } else {
        // Fallback only when SID lookup failed in non-standard environments: restrict to current user.
        "D:P(A;;GA;;;OW)".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_user_sid_sddl_formats_valid_sid_and_falls_back_to_owner_rights() {
        assert_eq!(
            build_user_sid_sddl("S-1-5-21-100-200-300-1001"),
            "D:P(A;;GA;;;S-1-5-21-100-200-300-1001)"
        );
        assert_eq!(
            build_user_sid_sddl("  S-1-5-18  "),
            "D:P(A;;GA;;;S-1-5-18)"
        );
        assert_eq!(build_user_sid_sddl(""), "D:P(A;;GA;;;OW)");
        assert_eq!(build_user_sid_sddl("local-user"), "D:P(A;;GA;;;OW)");
        assert_eq!(build_user_sid_sddl("S-2-0-0"), "D:P(A;;GA;;;OW)");
    }

    #[test]
    fn helper_exe_detection_and_pending_approval_from_peer_preserve_security_flags() {
        assert!(is_luixiang_helper_exe(r"C:\Apps\Luixiang\luixiang-mcp.exe"));
        assert!(is_luixiang_helper_exe("/usr/local/bin/LUIXIANG-MCP"));
        assert!(!is_luixiang_helper_exe(r"C:\Apps\Luixiang\luixiang.exe"));

        let default_peer = PeerProcessInfo::default();
        assert_eq!(default_peer.client_pid, 0);
        assert!(!default_peer.signer_verified);
        assert!(!default_peer.is_script_runner);

        let verified_peer = PeerProcessInfo {
            client_pid: 777,
            client_executable: r"C:\Apps\Cursor\Cursor.exe".to_string(),
            is_script_runner: false,
            signer_verified: true,
        };
        let prompt = build_pending_approval_from_peer(
            "req-sec-1",
            "Cursor",
            "MCP Tool",
            "Read clipboard",
            Some("clipboard_recent(limit)".to_string()),
            90,
            true,
            &verified_peer,
        );
        assert_eq!(prompt.request_id, "req-sec-1");
        assert_eq!(prompt.client_name, "Cursor");
        assert!(prompt.signer_verified);
        assert!(!prompt.is_script_runner);
        assert!(prompt.mirrored_to_android);
        assert_eq!(prompt.remaining_secs, 90);
        assert_eq!(
            prompt.command_preview.as_deref(),
            Some("clipboard_recent(limit)")
        );
    }
}
