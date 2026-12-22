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

/// Returns the Win32 `CreateFile` security QoS flags (`SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS`)
/// that prevent a Named Pipe server from impersonating the connecting client's Windows token.
#[cfg(windows)]
pub fn anonymous_pipe_client_qos_flags() -> u32 {
    use windows::Win32::Storage::FileSystem::{SECURITY_ANONYMOUS, SECURITY_SQOS_PRESENT};
    (SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS).0
}

/// Strips the Win32 extended-length prefix (`\\?\`) when present (preserving `\\?\UNC\`).
fn strip_win32_extended_prefix(path: &str) -> &str {
    if path.len() > 4
        && path.starts_with(r"\\?\")
        && !path[4..].to_ascii_uppercase().starts_with("UNC\\")
    {
        &path[4..]
    } else {
        path
    }
}

/// Normalizes a Windows executable path for case-insensitive equality comparison.
/// Canonicalizes existing paths when possible, strips `\\?\` prefix, converts `/` to `\`,
/// and lowercases ASCII characters.
pub fn normalize_windows_path_for_compare(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let resolved = std::fs::canonicalize(trimmed)
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| trimmed.to_string());
    let without_prefix = strip_win32_extended_prefix(&resolved);
    without_prefix.replace('/', "\\").to_ascii_lowercase()
}

/// Computes the expected `luixiang.exe` server executable paths relative to `luixiang-mcp.exe`,
/// matching the sibling and `helpers\luixiang-mcp.exe` layouts in `mcp_client_config::resolve_mcp_helper_path`.
pub fn expected_luixiang_server_paths(helper_exe_path: &str) -> Vec<String> {
    let trimmed = helper_exe_path.trim().trim_end_matches(['\\', '/']);
    let Some(last_sep) = trimmed.rfind(['\\', '/']) else {
        return Vec::new();
    };
    let dir = &trimmed[..last_sep];
    if dir.is_empty() {
        return Vec::new();
    }

    let mut expected = vec![format!("{dir}\\luixiang.exe")];
    if let Some(parent_sep) = dir.rfind(['\\', '/']) {
        let dir_name = &dir[parent_sep + 1..];
        let parent_dir = &dir[..parent_sep];
        if dir_name.eq_ignore_ascii_case("helpers") && !parent_dir.is_empty() {
            expected.push(format!("{parent_dir}\\luixiang.exe"));
        }
    }
    expected
}

/// Validates pipe server identity inputs against owner SID, expected `luixiang.exe` install paths,
/// and offline Authenticode signature parity.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn validate_pipe_server_identity_inputs(
    pipe_owner_sid: &str,
    expected_user_sid: &str,
    server_image_path: &str,
    helper_exe_path: &str,
    helper_is_signed: bool,
    server_is_signed: bool,
) -> Result<(), String> {
    let expected_sid = expected_user_sid.trim();
    let owner_sid = pipe_owner_sid.trim();
    if !expected_sid.starts_with("S-1-") {
        return Err("Unable to resolve current Windows user SID for pipe verification".to_string());
    }
    if owner_sid.is_empty() || !owner_sid.eq_ignore_ascii_case(expected_sid) {
        return Err(format!(
            "Named Pipe owner SID mismatch (expected {expected_sid}, got {owner_sid})"
        ));
    }

    let normalized_server = normalize_windows_path_for_compare(server_image_path);
    if normalized_server.is_empty() {
        return Err("Unable to resolve Named Pipe server executable path".to_string());
    }

    let expected_paths = expected_luixiang_server_paths(helper_exe_path);
    let path_matches = expected_paths
        .iter()
        .any(|candidate| normalize_windows_path_for_compare(candidate) == normalized_server);
    if !path_matches {
        return Err(format!(
            "Named Pipe server executable '{server_image_path}' does not match expected luixiang.exe"
        ));
    }

    if helper_is_signed && !server_is_signed {
        return Err(format!(
            "Named Pipe server executable '{server_image_path}' failed offline Authenticode verification"
        ));
    }

    Ok(())
}

#[cfg(windows)]
struct OwnedLocalSecurityDescriptor(windows::Win32::Security::PSECURITY_DESCRIPTOR);

#[cfg(windows)]
impl Drop for OwnedLocalSecurityDescriptor {
    fn drop(&mut self) {
        use windows::Win32::Foundation::{LocalFree, HLOCAL};
        if !self.0 .0.is_null() {
            unsafe {
                let _ = LocalFree(HLOCAL(self.0 .0));
            }
        }
    }
}

#[cfg(windows)]
fn query_pipe_owner_sid(raw_pipe_handle: isize) -> Result<String, String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{LocalFree, ERROR_SUCCESS, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::{
        ConvertSidToStringSidW, GetSecurityInfo, SE_KERNEL_OBJECT,
    };
    use windows::Win32::Security::{OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID};

    let mut owner_sid = PSID::default();
    let mut sd = PSECURITY_DESCRIPTOR::default();

    let status = unsafe {
        GetSecurityInfo(
            HANDLE(raw_pipe_handle as *mut c_void),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&mut owner_sid),
            None,
            None,
            None,
            Some(&mut sd),
        )
    };
    let _sd_guard = OwnedLocalSecurityDescriptor(sd);

    if status != ERROR_SUCCESS {
        return Err(format!(
            "GetSecurityInfo failed for Named Pipe handle (Win32 error {})",
            status.0
        ));
    }
    if owner_sid.0.is_null() {
        return Err("Named Pipe security descriptor has no owner SID".to_string());
    }

    let mut sid_pwstr = PWSTR::null();
    unsafe {
        ConvertSidToStringSidW(owner_sid, &mut sid_pwstr)
            .map_err(|e| format!("ConvertSidToStringSidW failed for pipe owner SID: {e}"))?;
    }
    if sid_pwstr.is_null() {
        return Err("ConvertSidToStringSidW returned null pointer".to_string());
    }
    let sid_str = unsafe {
        let converted = sid_pwstr
            .to_string()
            .map_err(|e| format!("Invalid UTF-16 pipe owner SID: {e}"));
        let _ = LocalFree(HLOCAL(sid_pwstr.0 as *mut c_void));
        converted?
    };
    Ok(sid_str)
}

#[cfg(windows)]
fn query_pipe_server_pid(raw_pipe_handle: isize) -> Result<u32, String> {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;

    let mut server_pid: u32 = 0;
    unsafe {
        GetNamedPipeServerProcessId(HANDLE(raw_pipe_handle as *mut c_void), &mut server_pid)
            .map_err(|e| format!("GetNamedPipeServerProcessId failed: {e}"))?;
    }
    if server_pid == 0 {
        return Err("GetNamedPipeServerProcessId returned PID 0".to_string());
    }
    Ok(server_pid)
}

/// Verifies that an opened Named Pipe handle belongs to the current Windows user SID and is served
/// by the expected `luixiang.exe` binary relative to the current `luixiang-mcp.exe` executable.
/// When `luixiang-mcp.exe` itself carries a valid offline Authenticode signature, the server
/// executable must also pass `verify_authenticode_offline`.
#[cfg(windows)]
pub fn verify_pipe_server_identity(raw_pipe_handle: isize) -> Result<(), String> {
    let helper_exe = std::env::current_exe()
        .map_err(|e| format!("Failed to resolve current helper executable path: {e}"))?;
    let helper_exe_str = helper_exe.to_string_lossy();
    verify_pipe_server_identity_for_helper(raw_pipe_handle, &helper_exe_str)
}

/// Variant of [`verify_pipe_server_identity`] accepting an explicit helper executable path.
#[cfg(windows)]
pub fn verify_pipe_server_identity_for_helper(
    raw_pipe_handle: isize,
    helper_exe_path: &str,
) -> Result<(), String> {
    let owner_sid = query_pipe_owner_sid(raw_pipe_handle)?;
    let expected_sid = current_user_sid();

    let server_pid = query_pipe_server_pid(raw_pipe_handle)?;
    let server_image_path = resolve_process_image_path(server_pid).ok_or_else(|| {
        format!("Unable to resolve executable image path for Named Pipe server PID {server_pid}")
    })?;

    let helper_clean = strip_win32_extended_prefix(helper_exe_path);
    let server_clean = strip_win32_extended_prefix(&server_image_path);
    let helper_is_signed = verify_authenticode_offline(helper_clean);
    let server_is_signed = if helper_is_signed {
        verify_authenticode_offline(server_clean)
    } else {
        false
    };

    validate_pipe_server_identity_inputs(
        &owner_sid,
        &expected_sid,
        &server_image_path,
        helper_exe_path,
        helper_is_signed,
        server_is_signed,
    )
}

