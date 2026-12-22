use super::*;

/// Applies `SetThreadExecutionState` to prevent display/system sleep while Stay Awake is active.
/// NOTE: On Windows `SetThreadExecutionState` is thread-affine; production code should drive it
/// exclusively via `StayAwakeManager` so the flag lives on one dedicated persistent OS thread.
pub fn apply_stay_awake(enabled: bool) -> Result<bool, String> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Power::{
            SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
        };
        let flags = if enabled {
            ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED
        } else {
            ES_CONTINUOUS
        };
        // SAFETY: Valid thread execution state flag combination.
        let prev = unsafe { SetThreadExecutionState(flags) };
        if prev.0 == 0 {
            return Err("SetThreadExecutionState failed".to_string());
        }
        Ok(enabled)
    }

    #[cfg(not(windows))]
    {
        Ok(enabled)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StayAwakeStateSnapshot {
    pub enabled: bool,
    pub duration_minutes: u32,
    pub remaining_seconds: u32,
}

impl Default for StayAwakeStateSnapshot {
    fn default() -> Self {
        Self {
            enabled: false,
            duration_minutes: 60,
            remaining_seconds: 3600,
        }
    }
}

enum StayAwakeCmd {
    Set {
        enabled: bool,
        duration_minutes: Option<u32>,
        reply: std::sync::mpsc::Sender<Result<StayAwakeStateSnapshot, String>>,
    },
    Shutdown,
}

/// Thread-affine owner of Windows `SetThreadExecutionState` + optional auto-expiry countdown.
#[derive(Clone)]
pub struct StayAwakeManager {
    state: std::sync::Arc<std::sync::Mutex<StayAwakeStateSnapshot>>,
    active_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    tx: Option<std::sync::mpsc::Sender<StayAwakeCmd>>,
}

impl StayAwakeManager {
    /// Lightweight test double that avoids touching host OS power state during unit tests.
    pub fn mock_for_tests(active_flag: std::sync::Arc<std::sync::atomic::AtomicBool>) -> Self {
        Self {
            state: std::sync::Arc::new(std::sync::Mutex::new(StayAwakeStateSnapshot::default())),
            active_flag,
            tx: None,
        }
    }

    /// Spawns a dedicated persistent thread that owns `SetThreadExecutionState` for the entire app lifetime.
    pub fn spawn(
        active_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
        events: std::sync::Arc<dyn crate::command_bus::RuntimeEventSink>,
        android_outbound_tx: tokio::sync::broadcast::Sender<String>,
    ) -> Self {
        let state = std::sync::Arc::new(std::sync::Mutex::new(StayAwakeStateSnapshot::default()));
        let (tx, rx) = std::sync::mpsc::channel::<StayAwakeCmd>();

        let state_bg = std::sync::Arc::clone(&state);
        let flag_bg = std::sync::Arc::clone(&active_flag);

        let _ = std::thread::Builder::new()
            .name("luixiang-stay-awake".to_string())
            .spawn(move || {
                let mut current = StayAwakeStateSnapshot::default();
                let mut expires_at: Option<std::time::Instant> = None;

                loop {
                    let wait = if current.enabled {
                        std::time::Duration::from_secs(1)
                    } else {
                        std::time::Duration::from_secs(5)
                    };

                    match rx.recv_timeout(wait) {
                        Ok(StayAwakeCmd::Shutdown) => {
                            if current.enabled {
                                let _ = apply_stay_awake(false);
                            }
                            flag_bg.store(false, std::sync::atomic::Ordering::Release);
                            break;
                        }
                        Ok(StayAwakeCmd::Set {
                            enabled,
                            duration_minutes,
                            reply,
                        }) => {
                            let res = apply_stay_awake(enabled);
                            match res {
                                Ok(active) => {
                                    let mins = duration_minutes
                                        .unwrap_or(current.duration_minutes)
                                        .clamp(15, 240);
                                    current.enabled = active;
                                    current.duration_minutes = mins;
                                    current.remaining_seconds = mins * 60;
                                    expires_at = if active {
                                        Some(
                                            std::time::Instant::now()
                                                + std::time::Duration::from_secs(
                                                    (mins as u64) * 60,
                                                ),
                                        )
                                    } else {
                                        None
                                    };
                                    flag_bg.store(active, std::sync::atomic::Ordering::Release);
                                    if let Ok(mut g) = state_bg.lock() {
                                        *g = current;
                                    }
                                    let _ = reply.send(Ok(current));
                                }
                                Err(e) => {
                                    let _ = reply.send(Err(e));
                                }
                            }
                        }
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                            if current.enabled {
                                let _ = apply_stay_awake(false);
                            }
                            break;
                        }
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                            if current.enabled {
                                if let Some(deadline) = expires_at {
                                    let now = std::time::Instant::now();
                                    if now >= deadline {
                                        let _ = apply_stay_awake(false);
                                        current.enabled = false;
                                        current.remaining_seconds = 0;
                                        expires_at = None;
                                        flag_bg.store(false, std::sync::atomic::Ordering::Release);
                                        if let Ok(mut g) = state_bg.lock() {
                                            *g = current;
                                        }
                                        events.emit_json(
                                            "bridge:stay_awake_set",
                                            serde_json::json!({
                                                "enabled": false,
                                                "durationMinutes": current.duration_minutes,
                                                "remainingSeconds": 0,
                                            }),
                                        );
                                        if let Ok(ws_json) =
                                            serde_json::to_string(&serde_json::json!({
                                                "type": "stay_awake",
                                                "enabled": false,
                                                "durationMinutes": current.duration_minutes,
                                                "remainingSeconds": 0,
                                            }))
                                        {
                                            let _ = android_outbound_tx.send(ws_json);
                                        }
                                    } else {
                                        current.remaining_seconds =
                                            deadline.saturating_duration_since(now).as_secs()
                                                as u32;
                                        if let Ok(mut g) = state_bg.lock() {
                                            *g = current;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            });

        Self {
            state,
            active_flag,
            tx: Some(tx),
        }
    }

    pub fn snapshot(&self) -> StayAwakeStateSnapshot {
        self.state.lock().map(|g| *g).unwrap_or_default()
    }

    pub fn set(
        &self,
        enabled: bool,
        duration_minutes: Option<u32>,
    ) -> Result<StayAwakeStateSnapshot, String> {
        let Some(ref tx) = self.tx else {
            let mut g = self
                .state
                .lock()
                .map_err(|_| "StayAwake lock poisoned".to_string())?;
            let mins = duration_minutes
                .unwrap_or(g.duration_minutes)
                .clamp(15, 240);
            g.enabled = enabled;
            g.duration_minutes = mins;
            g.remaining_seconds = mins * 60;
            self.active_flag
                .store(enabled, std::sync::atomic::Ordering::Release);
            return Ok(*g);
        };

        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        tx.send(StayAwakeCmd::Set {
            enabled,
            duration_minutes,
            reply: reply_tx,
        })
        .map_err(|_| "StayAwake thread stopped".to_string())?;
        reply_rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .map_err(|_| "StayAwake command timed out".to_string())?
    }

    pub fn shutdown(&self) {
        if let Some(ref tx) = self.tx {
            let _ = tx.send(StayAwakeCmd::Shutdown);
        }
    }
}
