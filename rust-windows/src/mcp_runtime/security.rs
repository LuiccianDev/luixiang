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
    inspect_process_chain_with(
        pid,
        &chain,
        is_luixiang_helper_exe,
        verify_authenticode_offline,
    )
}

#[cfg(not(windows))]
pub fn inspect_pipe_peer(_raw_pipe_handle: isize) -> PeerProcessInfo {
    PeerProcessInfo::default()
}

pub(super) fn inspect_process_chain_with<FHelper, FVerify>(
    pid: u32,
    chain: &[(u32, String)],
    mut is_verified_helper: FHelper,
    mut verify_signer: FVerify,
) -> PeerProcessInfo
where
    FHelper: FnMut(&str) -> bool,
    FVerify: FnMut(&str) -> bool,
{
    let annotated: Vec<(u32, &str, bool)> = chain
        .iter()
        .map(|(p, exe)| (*p, exe.as_str(), is_verified_helper(exe)))
        .collect();

    // If direct peer is our verified stdio helper (`luixiang-mcp.exe`), attribute to the first
    // non-helper ancestor. Fail closed (empty target_exe) if no non-helper process is found.
    let target_exe = annotated
        .iter()
        .find(|(_, _, is_helper)| !*is_helper)
        .map(|(_, exe, _)| (*exe).to_string())
        .unwrap_or_default();

    // Check every non-helper ancestor in the collected chain for script runners.
    let is_script_runner = is_script_runner_executable(&target_exe)
        || annotated
            .iter()
            .any(|(_, exe, is_helper)| !*is_helper && is_script_runner_executable(exe));

    let signer_verified = if target_exe.is_empty() {
        false
    } else {
        verify_signer(&target_exe)
    };

    PeerProcessInfo {
        client_pid: pid,
        client_executable: target_exe,
        is_script_runner,
        signer_verified,
    }
}

fn has_luixiang_helper_basename(path: &str) -> bool {
    let base = path
        .trim()
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    base == "luixiang-mcp.exe" || base == "luixiang-mcp"
}

fn canonical_dirs_match(a: &std::path::Path, b: &std::path::Path) -> bool {
    #[cfg(windows)]
    {
        a.to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        a == b
    }
}

pub(super) fn compute_file_sha256(path: &std::path::Path) -> Option<[u8; 32]> {
    use ring::digest::{Context, SHA256};
    use std::io::Read;

    let mut file = std::fs::File::open(path).ok()?;
    let mut ctx = Context::new(&SHA256);
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        ctx.update(&buf[..n]);
    }
    let digest = ctx.finish();
    let mut out = [0u8; 32];
    out.copy_from_slice(digest.as_ref());
    Some(out)
}

fn parse_hex_sha256(hex: &str) -> Option<[u8; 32]> {
    let trimmed = hex.trim();
    if trimmed.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let pair = trimmed.get(i * 2..i * 2 + 2)?;
        *slot = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(out)
}

fn cached_expected_helper_sha256(host_exe: &std::path::Path) -> Option<[u8; 32]> {
    use std::sync::OnceLock;
    static EXPECTED_HELPER_SHA256: OnceLock<Option<[u8; 32]>> = OnceLock::new();

    *EXPECTED_HELPER_SHA256.get_or_init(|| {
        if let Some(env_hex) = option_env!("LUIXIANG_MCP_HELPER_SHA256") {
            return parse_hex_sha256(env_hex);
        }
        let canonical_host = std::fs::canonicalize(host_exe).ok()?;
        let install_dir = canonical_host.parent()?;
        let helper_exe = install_dir.join("luixiang-mcp.exe");
        if helper_exe.is_file() {
            return compute_file_sha256(&helper_exe);
        }
        let helper_bin = install_dir.join("luixiang-mcp");
        if helper_bin.is_file() {
            return compute_file_sha256(&helper_bin);
        }
        None
    })
}

pub(super) fn is_luixiang_helper_exe_with<FVerify>(
    candidate_path: &str,
    host_exe_path: &std::path::Path,
    expected_helper_sha256: Option<&[u8; 32]>,
    verify_authenticode: FVerify,
) -> bool
where
    FVerify: FnOnce(&str) -> bool,
{
    if !has_luixiang_helper_basename(candidate_path) {
        return false;
    }

    let Ok(canonical_host) = std::fs::canonicalize(host_exe_path) else {
        return false;
    };
    let Some(canonical_install_dir) = canonical_host.parent() else {
        return false;
    };
    let Ok(canonical_candidate) = std::fs::canonicalize(std::path::Path::new(candidate_path.trim()))
    else {
        return false;
    };

    let Some(canonical_name) = canonical_candidate.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if !has_luixiang_helper_basename(canonical_name) {
        return false;
    }

    let Some(canonical_candidate_dir) = canonical_candidate.parent() else {
        return false;
    };
    if !canonical_dirs_match(canonical_candidate_dir, canonical_install_dir) {
        return false;
    }

    let canonical_candidate_str = canonical_candidate.to_string_lossy();
    if verify_authenticode(&canonical_candidate_str) {
        return true;
    }

    if let Some(expected_digest) = expected_helper_sha256 {
        if let Some(actual_digest) = compute_file_sha256(&canonical_candidate) {
            return crate::command_bus::constant_time_eq(&actual_digest, expected_digest);
        }
    }

    false
}

#[cfg(windows)]
fn is_luixiang_helper_exe(path: &str) -> bool {
    let Ok(host_exe) = std::env::current_exe() else {
        return false;
    };
    let expected_digest = cached_expected_helper_sha256(&host_exe);
    is_luixiang_helper_exe_with(
        path,
        &host_exe,
        expected_digest.as_ref(),
        verify_authenticode_offline,
    )
}

#[cfg(windows)]
fn resolve_process_creation_time(pid: u32) -> Option<u64> {
    use windows::Win32::Foundation::{CloseHandle, FILETIME};
    use windows::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    if pid == 0 || pid == 4 {
        return None;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut creation = FILETIME::default();
        let mut exit = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        let ok = GetProcessTimes(handle, &mut creation, &mut exit, &mut kernel, &mut user).is_ok();
        let _ = CloseHandle(handle);
        if !ok {
            return None;
        }
        let ts = ((creation.dwHighDateTime as u64) << 32) | (creation.dwLowDateTime as u64);
        if ts == 0 {
            return None;
        }
        Some(ts)
    }
}

pub(super) fn collect_process_chain_with<FPath, FTime>(
    start_pid: u32,
    parent_map: &HashMap<u32, u32>,
    mut resolve_image_path: FPath,
    mut resolve_creation_time: FTime,
) -> Vec<(u32, String)>
where
    FPath: FnMut(u32) -> Option<String>,
    FTime: FnMut(u32) -> Option<u64>,
{
    use std::collections::HashSet;

    let mut chain = Vec::new();
    let mut visited = HashSet::new();
    let mut cur = start_pid;
    let mut cur_created: Option<u64> = None;

    for _ in 0..16 {
        if cur == 0 || cur == 4 || !visited.insert(cur) {
            break;
        }
        // Fail closed when full image path cannot be resolved.
        let Some(exe_path) = resolve_image_path(cur) else {
            break;
        };
        let base = exe_path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(
            base.as_str(),
            "explorer.exe"
                | "services.exe"
                | "svchost.exe"
                | "wininit.exe"
                | "csrss.exe"
                | "smss.exe"
        ) {
            break;
        }
        chain.push((cur, exe_path));

        let Some(&ppid) = parent_map.get(&cur) else {
            break;
        };
        if ppid == 0 || ppid == 4 || ppid == cur {
            break;
        }

        // Fail closed if creation timestamps cannot be queried or parent started after child
        // (indicating a recycled parent PID).
        let child_created = match cur_created {
            Some(ts) => ts,
            None => match resolve_creation_time(cur) {
                Some(ts) => ts,
                None => break,
            },
        };
        let Some(parent_created) = resolve_creation_time(ppid) else {
            break;
        };
        if parent_created > child_created {
            break;
        }

        cur = ppid;
        cur_created = Some(parent_created);
    }
    chain
}

#[cfg(windows)]
fn collect_process_chain(start_pid: u32) -> Vec<(u32, String)> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut parent_map: HashMap<u32, u32> = HashMap::new();
    unsafe {
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    parent_map.insert(entry.th32ProcessID, entry.th32ParentProcessID);
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
    }

    collect_process_chain_with(
        start_pid,
        &parent_map,
        resolve_process_image_path,
        resolve_process_creation_time,
    )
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
