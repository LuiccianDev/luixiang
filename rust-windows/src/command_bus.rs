//! Unified Command Bus, Notch Approval Gate (120s timeout + WTS_SESSION_LOCK) & Zero-Payload Audit
//!
//! Both the opt-in Android Companion Bridge (DeskDeck v1.1/v1.2) and the opt-in local MCP server
//! (`luixiang-mcp` over `stdio` + Windows Named Pipe) dispatch through this single policy engine.

use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, oneshot, Mutex as AsyncMutex, OwnedMutexGuard, TryLockError};

pub const APPROVAL_TIMEOUT_SECS: u32 = 120;

/// Windows clipboard formats set by password managers (1Password, Bitwarden, KeePass)
/// that MUST be excluded from MCP reads and Android sync.
pub const CONCEALED_CLIPBOARD_FORMATS: &[&str] = &[
    "ExcludeClipboardContentFromMonitorProcessing",
    "CanIncludeInClipboardHistory",
    "org.nspasteboard.ConcealedType",
];

pub trait RuntimeEventSink: Send + Sync + 'static {
    fn emit_json(&self, event: &str, payload: serde_json::Value);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandChannel {
    Mcp,
    Android,
    LocalNotch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    Ok,
    Denied,
    Expired,
    Blocked,
}

/// Strictly zero-payload audit log entry. Never stores arguments, clipboard text, or return bodies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZeroPayloadAuditEntry {
    pub timestamp_utc_secs: u64,
    pub channel: CommandChannel,
    pub client_id: String,
    pub action_name: String,
    pub outcome: AuditOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalKind {
    Permission,
    Choice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalState {
    Pending,
    Allowed,
    AlwaysAllowed,
    Denied,
    ChoiceSelected,
    Expired,
    LockedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionSource {
    Notch,
    Android,
    System,
}

impl ResolutionSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Notch => "notch",
            Self::Android => "android",
            Self::System => "system",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApprovalResolutionOutcome {
    pub request_id: String,
    pub state: ApprovalState,
    pub choice_label: Option<String>,
    pub source: ResolutionSource,
}

fn default_timeout_secs() -> u32 {
    APPROVAL_TIMEOUT_SECS
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingApproval {
    pub request_id: String,
    pub channel: CommandChannel,
    pub client_name: String,
    pub signer_verified: bool,
    pub is_script_runner: bool,
    pub kind: ApprovalKind,
    pub summary: String,
    pub choices: Vec<String>,
    pub selected_choice: Option<String>,
    pub remaining_secs: u32,
    pub mirrored_to_android: bool,
    pub state: ApprovalState,
    #[serde(default)]
    pub client_executable: String,
    #[serde(default)]
    pub signer_label: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub command_preview: Option<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u32,
}

impl PendingApproval {
    pub fn new_permission(
        request_id: impl Into<String>,
        client_name: impl Into<String>,
        summary: impl Into<String>,
        signer_verified: bool,
        is_script_runner: bool,
        mirrored_to_android: bool,
    ) -> Self {
        let signer_label = compute_signer_label("", signer_verified, is_script_runner);
        Self {
            request_id: request_id.into(),
            channel: CommandChannel::Mcp,
            client_name: client_name.into(),
            signer_verified,
            is_script_runner,
            kind: ApprovalKind::Permission,
            summary: summary.into(),
            choices: Vec::new(),
            selected_choice: None,
            remaining_secs: APPROVAL_TIMEOUT_SECS,
            mirrored_to_android,
            state: ApprovalState::Pending,
            client_executable: String::new(),
            signer_label,
            title: "Solicitud de permiso".to_string(),
            command_preview: None,
            timeout_secs: APPROVAL_TIMEOUT_SECS,
        }
    }

    pub fn new_choice(
        request_id: impl Into<String>,
        client_name: impl Into<String>,
        summary: impl Into<String>,
        choices: Vec<String>,
        signer_verified: bool,
        is_script_runner: bool,
        mirrored_to_android: bool,
    ) -> Self {
        let mut p = Self::new_permission(
            request_id,
            client_name,
            summary,
            signer_verified,
            is_script_runner,
            mirrored_to_android,
        );
        p.kind = ApprovalKind::Choice;
        p.choices = choices;
        p.title = "Decisión de agente".to_string();
        p
    }

    pub fn with_execution_metadata(
        mut self,
        client_executable: impl Into<String>,
        title: impl Into<String>,
        command_preview: Option<String>,
        timeout_secs: u32,
    ) -> Self {
        let exe = client_executable.into();
        let timeout = timeout_secs.max(1);
        self.signer_label = compute_signer_label(&exe, self.signer_verified, self.is_script_runner);
        self.client_executable = exe;
        self.title = title.into();
        self.command_preview = command_preview;
        self.timeout_secs = timeout;
        self.remaining_secs = timeout;
        self
    }

    /// Formats this approval prompt as a DeskDeck v1.2 `agent_prompt` WebSocket payload.
    pub fn to_android_prompt_json(&self) -> serde_json::Value {
        let mut obj = serde_json::json!({
            "type": "agent_prompt",
            "promptId": self.request_id,
            "kind": self.kind,
            "clientName": self.client_name,
            "signerVerified": self.signer_verified,
            "isScriptRunner": self.is_script_runner,
            "title": self.title,
            "detail": self.summary,
            "remainingSec": self.remaining_secs,
        });
        if let Some(map) = obj.as_object_mut() {
            if let Some(preview) = &self.command_preview {
                map.insert("commandPreview".to_string(), serde_json::Value::String(preview.clone()));
            }
            if !self.choices.is_empty() {
                map.insert("choices".to_string(), serde_json::json!(self.choices));
            }
        }
        obj
    }

    /// Advances the 120-second deadline and auto-denies once expired.
    pub fn tick(&mut self, elapsed_secs: u32) -> ApprovalState {
        if self.state != ApprovalState::Pending {
            return self.state;
        }
        self.remaining_secs = self.remaining_secs.saturating_sub(elapsed_secs);
        if self.remaining_secs == 0 {
            self.state = ApprovalState::Expired;
        }
        self.state
    }

    /// Auto-denies immediately when Windows broadcasts `WTS_SESSION_LOCK`.
    pub fn on_workstation_locked(&mut self) -> ApprovalState {
        if self.state == ApprovalState::Pending {
            self.state = ApprovalState::LockedOut;
        }
        self.state
    }
}

pub fn compute_signer_label(
    client_executable: &str,
    signer_verified: bool,
    is_script_runner: bool,
) -> String {
    let exe_base = client_executable
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .trim();
    if is_script_runner {
        if exe_base.is_empty() {
            "Script runner (concede acceso a cualquier script ejecutado)".to_string()
        } else if signer_verified {
            format!("Script runner firmado ({exe_base}) · acceso amplio a scripts")
        } else {
            format!("Script runner ({exe_base}) · sin aislamiento de script")
        }
    } else if signer_verified {
        if exe_base.is_empty() {
            "Firma Authenticode verificada".to_string()
        } else {
            format!("Authenticode verificado ({exe_base})")
        }
    } else if exe_base.is_empty() {
        "Cliente local sin firma Authenticode".to_string()
    } else {
        format!("Binario local sin firma ({exe_base})")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TickResult {
    Tick {
        request_id: String,
        remaining_secs: u32,
    },
    Expired(ApprovalResolutionOutcome),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolveError {
    NotFound,
    AlreadyResolved,
    InvalidDecision,
    UnauthorizedSource,
}

struct ActiveGate {
    prompt: PendingApproval,
    client_key: String,
    action_name: String,
    allow_always_cache: bool,
    waiter: Option<oneshot::Sender<ApprovalResolutionOutcome>>,
}

struct CoordinatorInner {
    active: Option<ActiveGate>,
    always_allowed_actions: HashSet<(String, String)>,
    recent_resolved: VecDeque<String>,
    workstation_locked: bool,
}

/// Unified 120s Notch Approval Gate shared idempotently between MCP, Notch UI, DeskDeck Android,
/// and Win32 `WTS_SESSION_LOCK` / `WTS_SESSION_UNLOCK`.
pub struct ApprovalCoordinator {
    gate_mutex: Arc<AsyncMutex<()>>,
    inner: Mutex<CoordinatorInner>,
}

impl Default for ApprovalCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

impl ApprovalCoordinator {
    pub fn new() -> Self {
        Self {
            gate_mutex: Arc::new(AsyncMutex::new(())),
            inner: Mutex::new(CoordinatorInner {
                active: None,
                always_allowed_actions: HashSet::new(),
                recent_resolved: VecDeque::with_capacity(64),
                workstation_locked: false,
            }),
        }
    }

    pub async fn acquire_gate(&self) -> OwnedMutexGuard<()> {
        Arc::clone(&self.gate_mutex).lock_owned().await
    }

    pub fn try_acquire_gate(&self) -> Result<OwnedMutexGuard<()>, TryLockError> {
        Arc::clone(&self.gate_mutex).try_lock_owned()
    }

    pub fn current_prompt(&self) -> Option<PendingApproval> {
        self.inner
            .lock()
            .ok()
            .and_then(|g| g.active.as_ref().map(|a| a.prompt.clone()))
    }

    pub fn is_always_allowed(&self, client_key: &str, action_name: &str) -> bool {
        let Ok(guard) = self.inner.lock() else {
            return false;
        };
        guard
            .always_allowed_actions
            .contains(&(client_key.to_string(), action_name.to_string()))
    }

    pub fn clear_always_allowed(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.always_allowed_actions.clear();
        }
    }

    pub fn is_workstation_locked(&self) -> bool {
        self.inner
            .lock()
            .map(|g| g.workstation_locked)
            .unwrap_or(false)
    }

    pub fn open_gate(
        &self,
        prompt: PendingApproval,
        client_key: impl Into<String>,
        action_name: impl Into<String>,
        allow_always_cache: bool,
    ) -> oneshot::Receiver<ApprovalResolutionOutcome> {
        let (tx, rx) = oneshot::channel();
        if let Ok(mut guard) = self.inner.lock() {
            if guard.workstation_locked {
                let req_id = prompt.request_id.clone();
                record_recent_id(&mut guard.recent_resolved, req_id.clone());
                let outcome = ApprovalResolutionOutcome {
                    request_id: req_id,
                    state: ApprovalState::LockedOut,
                    choice_label: None,
                    source: ResolutionSource::System,
                };
                let _ = tx.send(outcome);
                return rx;
            }
            guard.active = Some(ActiveGate {
                prompt,
                client_key: client_key.into(),
                action_name: action_name.into(),
                allow_always_cache,
                waiter: Some(tx),
            });
        }
        rx
    }

    pub fn cancel_if_active(&self, request_id: &str) -> bool {
        let Ok(mut guard) = self.inner.lock() else {
            return false;
        };
        let matches = guard
            .active
            .as_ref()
            .is_some_and(|a| a.prompt.request_id == request_id);
        if matches {
            guard.active = None;
            record_recent_id(&mut guard.recent_resolved, request_id.to_string());
        }
        matches
    }

    pub fn tick_active(&self, elapsed_secs: u32) -> Option<TickResult> {
        let mut guard = self.inner.lock().ok()?;
        let next_state = {
            let active = guard.active.as_mut()?;
            active.prompt.tick(elapsed_secs)
        };
        if next_state == ApprovalState::Expired {
            let mut gate = guard.active.take()?;
            let req_id = gate.prompt.request_id.clone();
            record_recent_id(&mut guard.recent_resolved, req_id.clone());
            let outcome = ApprovalResolutionOutcome {
                request_id: req_id,
                state: ApprovalState::Expired,
                choice_label: None,
                source: ResolutionSource::System,
            };
            if let Some(tx) = gate.waiter.take() {
                let _ = tx.send(outcome.clone());
            }
            Some(TickResult::Expired(outcome))
        } else {
            let active = guard.active.as_ref()?;
            Some(TickResult::Tick {
                request_id: active.prompt.request_id.clone(),
                remaining_secs: active.prompt.remaining_secs,
            })
        }
    }

    pub fn resolve(
        &self,
        request_id: &str,
        state: ApprovalState,
        choice_label: Option<String>,
        source: ResolutionSource,
    ) -> Result<ApprovalResolutionOutcome, ResolveError> {
        if state == ApprovalState::Pending {
            return Err(ResolveError::InvalidDecision);
        }

        let mut guard = self
            .inner
            .lock()
            .map_err(|_| ResolveError::NotFound)?;

        let Some(active) = guard.active.as_ref() else {
            return if guard.recent_resolved.iter().any(|id| id == request_id) {
                Err(ResolveError::AlreadyResolved)
            } else {
                Err(ResolveError::NotFound)
            };
        };

        if active.prompt.request_id != request_id {
            return if guard.recent_resolved.iter().any(|id| id == request_id) {
                Err(ResolveError::AlreadyResolved)
            } else {
                Err(ResolveError::NotFound)
            };
        }

        if active.prompt.state != ApprovalState::Pending {
            return Err(ResolveError::AlreadyResolved);
        }

        if source == ResolutionSource::Android
            && (!active.prompt.mirrored_to_android
                || active.prompt.channel == CommandChannel::Android)
        {
            return Err(ResolveError::UnauthorizedSource);
        }

        let mut gate = guard.active.take().ok_or(ResolveError::NotFound)?;
        let effective_state = if state == ApprovalState::AlwaysAllowed && !gate.allow_always_cache {
            ApprovalState::Allowed
        } else {
            state
        };
        gate.prompt.state = effective_state;
        if effective_state == ApprovalState::ChoiceSelected {
            gate.prompt.selected_choice = choice_label.clone();
        }
        if effective_state == ApprovalState::AlwaysAllowed && gate.allow_always_cache {
            guard
                .always_allowed_actions
                .insert((gate.client_key.clone(), gate.action_name.clone()));
        }

        let req_id = gate.prompt.request_id.clone();
        record_recent_id(&mut guard.recent_resolved, req_id.clone());

        let outcome = ApprovalResolutionOutcome {
            request_id: req_id,
            state: effective_state,
            choice_label: gate.prompt.selected_choice.clone(),
            source,
        };

        if let Some(tx) = gate.waiter.take() {
            let _ = tx.send(outcome.clone());
        }

        Ok(outcome)
    }

    /// Marks the workstation as locked, immediately clears session-scoped `AlwaysAllow` grants,
    /// and resolves any active pending prompt as `LockedOut` when Windows broadcasts
    /// `WTS_SESSION_LOCK`.
    pub fn on_workstation_locked(&self) -> Option<ApprovalResolutionOutcome> {
        let mut guard = self.inner.lock().ok()?;
        guard.workstation_locked = true;
        guard.always_allowed_actions.clear();

        let should_lock = guard
            .active
            .as_ref()
            .is_some_and(|g| g.prompt.state == ApprovalState::Pending);
        if !should_lock {
            return None;
        }

        let mut gate = guard.active.take()?;
        gate.prompt.on_workstation_locked();
        let req_id = gate.prompt.request_id.clone();
        record_recent_id(&mut guard.recent_resolved, req_id.clone());

        let outcome = ApprovalResolutionOutcome {
            request_id: req_id,
            state: ApprovalState::LockedOut,
            choice_label: None,
            source: ResolutionSource::System,
        };
        if let Some(tx) = gate.waiter.take() {
            let _ = tx.send(outcome.clone());
        }
        Some(outcome)
    }

    /// Clears the persistent workstation-locked flag when Windows broadcasts `WTS_SESSION_UNLOCK`.
    pub fn on_workstation_unlocked(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.workstation_locked = false;
        }
    }
}

fn record_recent_id(recent: &mut VecDeque<String>, id: String) {
    if recent.len() >= 64 {
        recent.pop_front();
    }
    recent.push_back(id);
}

pub fn format_agent_prompt_ws_json(prompt: &PendingApproval) -> Option<String> {
    serde_json::to_string(&prompt.to_android_prompt_json()).ok()
}

pub fn format_agent_prompt_resolved_ws_json(
    request_id: &str,
    resolution: ApprovalState,
) -> Option<String> {
    serde_json::to_string(&serde_json::json!({
        "type": "agent_prompt_resolved",
        "promptId": request_id,
        "resolution": resolution,
    }))
    .ok()
}

pub fn emit_prompt_opened(
    events: &dyn RuntimeEventSink,
    android_tx: Option<&broadcast::Sender<String>>,
    prompt: &PendingApproval,
) {
    events.emit_json("agent:prompt_opened", serde_json::json!({ "prompt": prompt }));
    if prompt.mirrored_to_android {
        if let Some(tx) = android_tx {
            if let Some(json) = format_agent_prompt_ws_json(prompt) {
                let _ = tx.send(json);
            }
        }
    }
}

pub fn emit_prompt_tick(events: &dyn RuntimeEventSink, request_id: &str, remaining_secs: u32) {
    events.emit_json(
        "agent:prompt_tick",
        serde_json::json!({
            "requestId": request_id,
            "remainingSec": remaining_secs,
        }),
    );
}

pub fn emit_prompt_resolved(
    events: &dyn RuntimeEventSink,
    android_tx: Option<&broadcast::Sender<String>>,
    outcome: &ApprovalResolutionOutcome,
) {
    events.emit_json(
        "agent:prompt_resolved",
        serde_json::json!({
            "requestId": outcome.request_id,
            "resolution": outcome.state,
            "choiceLabel": outcome.choice_label,
            "resolvedBy": outcome.source.as_str(),
        }),
    );
    if let Some(tx) = android_tx {
        if let Some(json) = format_agent_prompt_resolved_ws_json(&outcome.request_id, outcome.state) {
            let _ = tx.send(json);
        }
    }
}

/// Returns true if a Windows clipboard item is marked concealed by a password manager.
pub fn is_clipboard_concealed(format_names: &[&str]) -> bool {
    format_names.iter().any(|fmt| {
        CONCEALED_CLIPBOARD_FORMATS
            .iter()
            .any(|banned| fmt.eq_ignore_ascii_case(banned))
    })
}

/// Constant-time byte slice equality for Bearer token validation (mirrors `FixedTimeEquals`).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn first_responder_wins_race_and_always_allow_caches_session() {
        let coord = Arc::new(ApprovalCoordinator::new());
        let prompt = PendingApproval::new_permission(
            "req-race-1",
            "Claude Code",
            "Inspect shelf",
            true,
            false,
            true,
        );
        let rx = coord.open_gate(prompt, "claude_code", "shelf_list", true);

        let c1 = Arc::clone(&coord);
        let c2 = Arc::clone(&coord);
        let h1 = tokio::spawn(async move {
            c1.resolve("req-race-1", ApprovalState::AlwaysAllowed, None, ResolutionSource::Notch)
        });
        let h2 = tokio::spawn(async move {
            c2.resolve("req-race-1", ApprovalState::Denied, None, ResolutionSource::Android)
        });

        let (r1, r2) = tokio::join!(h1, h2);
        let ok_count = [r1.unwrap().is_ok(), r2.unwrap().is_ok()]
            .into_iter()
            .filter(|b| *b)
            .count();
        assert_eq!(ok_count, 1, "exactly one responder must win");

        let outcome = rx.await.expect("waiter must receive winning resolution");
        assert_eq!(outcome.request_id, "req-race-1");
        assert!(coord.current_prompt().is_none());

        if outcome.state == ApprovalState::AlwaysAllowed {
            assert!(coord.is_always_allowed("claude_code", "shelf_list"));
        }

        // Session lock clears AlwaysAllow grants
        coord.on_workstation_locked();
        assert!(!coord.is_always_allowed("claude_code", "shelf_list"));
    }

    #[tokio::test]
    async fn tick_expiration_and_workstation_lock_cancel_waiters() {
        let coord = ApprovalCoordinator::new();

        // Expiration test
        let p1 = PendingApproval::new_permission("req-exp-1", "Codex", "OCR", true, false, false)
            .with_execution_metadata("codex.exe", "OCR", None, 2);
        let rx1 = coord.open_gate(p1, "codex", "screen_capture_ocr", true);
        assert!(matches!(
            coord.tick_active(1),
            Some(TickResult::Tick { remaining_secs: 1, .. })
        ));
        assert!(matches!(
            coord.tick_active(1),
            Some(TickResult::Expired(ApprovalResolutionOutcome {
                state: ApprovalState::Expired,
                ..
            }))
        ));
        let out1 = rx1.await.expect("rx1");
        assert_eq!(out1.state, ApprovalState::Expired);

        // Workstation lock test
        let p2 = PendingApproval::new_permission("req-lock-1", "Node", "Run", false, true, true);
        let rx2 = coord.open_gate(p2, "node", "shelf_list", true);
        let lock_out = coord.on_workstation_locked().expect("locked outcome");
        assert_eq!(lock_out.state, ApprovalState::LockedOut);
        assert_eq!(lock_out.source, ResolutionSource::System);
        assert_eq!(rx2.await.expect("rx2").state, ApprovalState::LockedOut);
        assert!(coord.current_prompt().is_none());
    }

    #[tokio::test]
    async fn android_cannot_self_approve_notch_only_or_unmirrored_prompts() {
        let coord = ApprovalCoordinator::new();

        // 1. Android-originated critical gate (SystemPower / ProcessKill) with mirrored_to_android = false
        let mut power_prompt = PendingApproval::new_permission(
            "ab-power-1",
            "Pixel-9",
            "Solicitud de energía desde Android: shutdown",
            true,
            false,
            false,
        );
        power_prompt.channel = CommandChannel::Android;
        let rx_power = coord.open_gate(power_prompt, "Pixel-9", "system_power", false);

        assert_eq!(
            coord.resolve("ab-power-1", ApprovalState::Allowed, None, ResolutionSource::Android),
            Err(ResolveError::UnauthorizedSource),
            "Android must never self-approve SystemPower/ProcessKill gates"
        );
        assert!(
            coord.current_prompt().is_some(),
            "Rejected Android resolution must leave the Notch gate pending"
        );
        let notch_out = coord
            .resolve("ab-power-1", ApprovalState::Denied, None, ResolutionSource::Notch)
            .expect("Local Notch must still resolve Android critical gate");
        assert_eq!(notch_out.state, ApprovalState::Denied);
        assert_eq!(rx_power.await.expect("rx_power").state, ApprovalState::Denied);

        // 2. Defense-in-depth: even if mirrored_to_android were true, channel == Android is blocked
        let mut kill_prompt = PendingApproval::new_permission(
            "ab-kill-1",
            "Pixel-9",
            "Finalizar proceso notepad.exe (PID 1234)",
            true,
            false,
            true,
        );
        kill_prompt.channel = CommandChannel::Android;
        let _rx_kill = coord.open_gate(kill_prompt, "Pixel-9", "process_kill", false);
        assert_eq!(
            coord.resolve("ab-kill-1", ApprovalState::Allowed, None, ResolutionSource::Android),
            Err(ResolveError::UnauthorizedSource),
            "Android channel gates must always require local Notch resolution"
        );
        coord.cancel_if_active("ab-kill-1");

        // 3. Unmirrored MCP prompt cannot be resolved by Android
        let mcp_unmirrored = PendingApproval::new_permission(
            "mcp-unmirrored-1",
            "Claude Code",
            "Herramienta MCP: shelf_list",
            true,
            false,
            false,
        );
        let rx_mcp = coord.open_gate(mcp_unmirrored, "claude.exe", "shelf_list", true);
        assert_eq!(
            coord.resolve(
                "mcp-unmirrored-1",
                ApprovalState::Allowed,
                None,
                ResolutionSource::Android,
            ),
            Err(ResolveError::UnauthorizedSource),
            "Unmirrored MCP prompts must not be resolvable from Android"
        );
        let local_mcp_out = coord
            .resolve(
                "mcp-unmirrored-1",
                ApprovalState::Allowed,
                None,
                ResolutionSource::Notch,
            )
            .expect("Local Notch can resolve unmirrored MCP prompt");
        assert_eq!(local_mcp_out.state, ApprovalState::Allowed);
        assert_eq!(rx_mcp.await.expect("rx_mcp").state, ApprovalState::Allowed);

        // 4. Mirrored MCP prompt CAN still be resolved by Android
        let mcp_mirrored = PendingApproval::new_permission(
            "mcp-mirrored-1",
            "Claude Code",
            "Herramienta MCP: shelf_list",
            true,
            false,
            true,
        );
        let rx_mirrored = coord.open_gate(mcp_mirrored, "claude.exe", "shelf_list", true);
        let android_ok = coord
            .resolve(
                "mcp-mirrored-1",
                ApprovalState::Allowed,
                None,
                ResolutionSource::Android,
            )
            .expect("Mirrored MCP prompt should be resolvable from Android");
        assert_eq!(android_ok.state, ApprovalState::Allowed);
        assert_eq!(rx_mirrored.await.expect("rx_mirrored").state, ApprovalState::Allowed);
    }

    #[tokio::test]
    async fn always_allow_degrades_to_allow_once_when_caching_disabled() {
        let coord = ApprovalCoordinator::new();
        let prompt = PendingApproval::new_permission(
            "mcp-nocache-1",
            "node.exe",
            "Herramienta MCP: screen_capture_ocr",
            false,
            true,
            false,
        );
        let rx = coord.open_gate(prompt, "c:\\program files\\nodejs\\node.exe", "screen_capture_ocr", false);

        let out = coord
            .resolve(
                "mcp-nocache-1",
                ApprovalState::AlwaysAllowed,
                None,
                ResolutionSource::Notch,
            )
            .expect("resolve should succeed with degraded state");
        assert_eq!(
            out.state,
            ApprovalState::Allowed,
            "AlwaysAllowed must degrade to Allowed when allow_always_cache is false"
        );
        assert_eq!(rx.await.expect("rx").state, ApprovalState::Allowed);
        assert!(
            !coord.is_always_allowed("c:\\program files\\nodejs\\node.exe", "screen_capture_ocr"),
            "Degraded decision must never populate always_allowed_actions cache"
        );
    }

    #[tokio::test]
    async fn open_gate_fails_closed_while_workstation_locked_and_recovers_after_unlock() {
        let coord = ApprovalCoordinator::new();
        assert!(!coord.is_workstation_locked());

        // Lock workstation with no active prompt
        assert!(coord.on_workstation_locked().is_none());
        assert!(coord.is_workstation_locked());

        // Attempting to open a new gate while locked must fail closed as LockedOut
        // without storing an ActiveGate.
        let blocked_prompt = PendingApproval::new_permission(
            "req-while-locked-1",
            "Claude Code",
            "Inspect shelf",
            true,
            false,
            true,
        );
        let rx_blocked = coord.open_gate(blocked_prompt, "claude_code", "shelf_list", true);
        assert!(
            coord.current_prompt().is_none(),
            "open_gate while locked must not store an ActiveGate"
        );
        let blocked_out = rx_blocked.await.expect("locked outcome");
        assert_eq!(blocked_out.request_id, "req-while-locked-1");
        assert_eq!(blocked_out.state, ApprovalState::LockedOut);
        assert_eq!(blocked_out.source, ResolutionSource::System);

        // Unlocking restores normal gate admission
        coord.on_workstation_unlocked();
        assert!(!coord.is_workstation_locked());

        let normal_prompt = PendingApproval::new_permission(
            "req-after-unlock-1",
            "Claude Code",
            "Inspect shelf",
            true,
            false,
            true,
        );
        let rx_normal = coord.open_gate(normal_prompt, "claude_code", "shelf_list", true);
        assert_eq!(
            coord.current_prompt().as_ref().map(|p| p.request_id.as_str()),
            Some("req-after-unlock-1")
        );
        let resolved = coord
            .resolve(
                "req-after-unlock-1",
                ApprovalState::Allowed,
                None,
                ResolutionSource::Notch,
            )
            .expect("resolve after unlock");
        assert_eq!(resolved.state, ApprovalState::Allowed);
        assert_eq!(rx_normal.await.expect("rx_normal").state, ApprovalState::Allowed);
    }

    #[test]
    fn pending_approval_serializes_camel_case_keys_and_round_trips() {
        let mut prompt = PendingApproval::new_permission(
            "mcp-1734120000000-1",
            "Claude Desktop",
            "List items currently stored in the Notch File Tray (Shelf).",
            true,
            false,
            true,
        );
        prompt.client_executable = "C:\\Users\\Dev\\AppData\\Local\\Claude\\claude.exe".to_string();
        prompt.signer_label = "Authenticode verificado (claude.exe)".to_string();
        prompt.title = "Herramienta MCP: shelf_list".to_string();
        prompt.command_preview = Some("shelf_list(limit)".to_string());
        prompt.remaining_secs = 118;

        let val = serde_json::to_value(&prompt).expect("serialize PendingApproval");
        let obj = val.as_object().expect("JSON object");

        for expected_key in [
            "requestId",
            "channel",
            "clientName",
            "signerVerified",
            "isScriptRunner",
            "kind",
            "summary",
            "choices",
            "selectedChoice",
            "remainingSecs",
            "mirroredToAndroid",
            "state",
            "clientExecutable",
            "signerLabel",
            "title",
            "commandPreview",
            "timeoutSecs",
        ] {
            assert!(
                obj.contains_key(expected_key),
                "Missing expected camelCase key `{expected_key}` in serialized PendingApproval"
            );
        }

        for forbidden_snake_key in [
            "request_id",
            "client_name",
            "signer_verified",
            "is_script_runner",
            "selected_choice",
            "remaining_secs",
            "mirrored_to_android",
            "client_executable",
            "signer_label",
            "command_preview",
            "timeout_secs",
        ] {
            assert!(
                !obj.contains_key(forbidden_snake_key),
                "Unexpected snake_case key `{forbidden_snake_key}` in serialized PendingApproval"
            );
        }

        let round_tripped: PendingApproval =
            serde_json::from_value(val).expect("deserialize camelCase PendingApproval");
        assert_eq!(round_tripped.request_id, prompt.request_id);
        assert_eq!(round_tripped.client_name, prompt.client_name);
        assert_eq!(round_tripped.remaining_secs, 118);
        assert_eq!(round_tripped.timeout_secs, APPROVAL_TIMEOUT_SECS);
        assert_eq!(round_tripped.command_preview.as_deref(), Some("shelf_list(limit)"));
    }
}
