use crate::modules::LyricLine;
use crate::platform::audio::{AudioController, AudioSnapshot};
use crate::platform::bluetooth::{poll_connected_headset, BluetoothHeadset};
use crate::platform::gemini::ask_gemini;
use crate::platform::lyrics::fetch_synced_lyrics;
use crate::platform::notifications::ToastListener;
use crate::platform::ocr::{ocr_available, run_ocr_on_bmp_bytes};
use crate::platform::smtc::{MediaSnapshot, SmtcClient};

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const WM_APP_SERVICE_EVENT: u32 = WM_APP + 20;

const COMMAND_QUEUE_CAP: usize = 32;
const EVENT_QUEUE_CAP: usize = 64;
const LYRICS_CACHE_CAP: usize = 64;
const SMTC_POLL_INTERVAL: Duration = Duration::from_millis(500);
const AUDIO_POLL_INTERVAL: Duration = Duration::from_millis(1000);
const BLUETOOTH_POLL_INTERVAL: Duration = Duration::from_millis(3000);
const TOAST_POLL_INTERVAL: Duration = Duration::from_millis(400);

#[derive(Debug)]
pub enum ServiceCommand {
    MediaTogglePlayPause,
    MediaPrev,
    MediaNext,
    MediaSeekSecs(u32),
    AudioToggleMute,
    RunOcrFromClipboardBmp(Vec<u8>),
    AskGemini { prompt: String },
    FetchLyrics {
        title: String,
        artist: Option<String>,
        duration_secs: u32,
    },
    RefreshNow,
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum ServiceEvent {
    MediaUpdated(MediaSnapshot),
    AudioUpdated(AudioSnapshot),
    HeadsetConnected(BluetoothHeadset),
    OcrCompleted(Result<String, String>),
    GeminiReplied(Result<String, String>),
    LyricsLoaded {
        title: String,
        artist: Option<String>,
        lines: Vec<LyricLine>,
    },
    ExternalNotification {
        app: String,
        title: String,
        body: String,
    },
    ServiceHealth {
        smtc_ready: bool,
        ocr_ready: bool,
        audio_ready: bool,
    },
}

pub struct ServiceBridge {
    tx: SyncSender<ServiceCommand>,
    events: Arc<Mutex<VecDeque<ServiceEvent>>>,
    worker: Option<JoinHandle<()>>,
}

impl ServiceBridge {
    pub fn spawn(hwnd: HWND, data_dir: Option<PathBuf>) -> Self {
        let (tx, rx) = mpsc::sync_channel(COMMAND_QUEUE_CAP);
        let events = Arc::new(Mutex::new(VecDeque::with_capacity(16)));
        let events_worker = Arc::clone(&events);
        let hwnd_raw = hwnd.0 as isize;

        let worker = thread::Builder::new()
            .name("luixiang-local-services".to_string())
            .spawn(move || run_worker(hwnd_raw, data_dir, rx, events_worker))
            .ok();

        Self { tx, events, worker }
    }

    pub fn send(&self, cmd: ServiceCommand) {
        let _ = self.tx.try_send(cmd);
    }

    pub fn drain_events(&self) -> Vec<ServiceEvent> {
        let Ok(mut guard) = self.events.lock() else {
            return Vec::new();
        };
        guard.drain(..).collect()
    }

    pub fn shutdown(&mut self) {
        let _ = self.tx.try_send(ServiceCommand::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for ServiceBridge {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn emit_event(hwnd_raw: isize, queue: &Mutex<VecDeque<ServiceEvent>>, event: ServiceEvent) {
    if let Ok(mut guard) = queue.lock() {
        while guard.len() >= EVENT_QUEUE_CAP {
            guard.pop_front();
        }
        guard.push_back(event);
    }
    let hwnd = HWND(hwnd_raw as *mut _);
    let _ = unsafe { PostMessageW(hwnd, WM_APP_SERVICE_EVENT, WPARAM(0), LPARAM(0)) };
}

fn run_worker(
    hwnd_raw: isize,
    data_dir: Option<PathBuf>,
    rx: mpsc::Receiver<ServiceCommand>,
    events: Arc<Mutex<VecDeque<ServiceEvent>>>,
) {
    // WinRT async .get() and CoreAudio require an MTA apartment off the Win32 UI thread.
    let com_hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let com_initialized = com_hr.is_ok();

    let mut smtc = SmtcClient::init();
    let mut audio = AudioController::init();
    let mut toast_listener = ToastListener::init();
    let ocr_ready = ocr_available();

    emit_event(
        hwnd_raw,
        &events,
        ServiceEvent::ServiceHealth {
            smtc_ready: smtc.is_some(),
            ocr_ready,
            audio_ready: audio.is_some(),
        },
    );

    let mut last_media: Option<MediaSnapshot> = None;
    let mut last_audio: Option<AudioSnapshot> = None;
    let mut last_headset_name: Option<String> = None;
    let mut lyrics_cache: HashMap<(String, Option<String>), Vec<LyricLine>> = HashMap::new();
    let mut lyrics_cache_order: VecDeque<(String, Option<String>)> = VecDeque::new();

    let now = Instant::now();
    let mut next_smtc_poll = now;
    let mut next_audio_poll = now;
    let mut next_bt_poll = now + Duration::from_millis(500);
    let mut next_toast_poll = now + TOAST_POLL_INTERVAL;

    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(ServiceCommand::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(ServiceCommand::MediaTogglePlayPause) => {
                if smtc.is_none() {
                    smtc = SmtcClient::init();
                }
                if let Some(client) = &smtc {
                    let _ = client.toggle_play_pause();
                }
                next_smtc_poll = Instant::now();
            }
            Ok(ServiceCommand::MediaPrev) => {
                if smtc.is_none() {
                    smtc = SmtcClient::init();
                }
                if let Some(client) = &smtc {
                    let _ = client.skip_previous();
                }
                next_smtc_poll = Instant::now();
            }
            Ok(ServiceCommand::MediaNext) => {
                if smtc.is_none() {
                    smtc = SmtcClient::init();
                }
                if let Some(client) = &smtc {
                    let _ = client.skip_next();
                }
                next_smtc_poll = Instant::now();
            }
            Ok(ServiceCommand::MediaSeekSecs(secs)) => {
                if smtc.is_none() {
                    smtc = SmtcClient::init();
                }
                if let Some(client) = &smtc {
                    let _ = client.seek_seconds(secs);
                }
                next_smtc_poll = Instant::now();
            }
            Ok(ServiceCommand::AudioToggleMute) => {
                if audio.is_none() {
                    audio = AudioController::init();
                }
                if let Some(ctrl) = &audio {
                    if let Some(snap) = ctrl.toggle_mute() {
                        if last_audio != Some(snap) {
                            last_audio = Some(snap);
                            emit_event(hwnd_raw, &events, ServiceEvent::AudioUpdated(snap));
                        }
                    }
                }
                next_audio_poll = Instant::now() + AUDIO_POLL_INTERVAL;
            }
            Ok(ServiceCommand::RunOcrFromClipboardBmp(bmp)) => {
                let res = run_ocr_on_bmp_bytes(&bmp);
                emit_event(hwnd_raw, &events, ServiceEvent::OcrCompleted(res));
            }
            Ok(ServiceCommand::AskGemini { prompt }) => {
                let res = match &data_dir {
                    Some(dir) => ask_gemini(dir, &prompt),
                    None => Err("App data directory unavailable.".to_string()),
                };
                emit_event(hwnd_raw, &events, ServiceEvent::GeminiReplied(res));
            }
            Ok(ServiceCommand::FetchLyrics {
                title,
                artist,
                duration_secs,
            }) => {
                let key = (title.clone(), artist.clone());
                if let Some(cached) = lyrics_cache.get(&key) {
                    emit_event(
                        hwnd_raw,
                        &events,
                        ServiceEvent::LyricsLoaded {
                            title,
                            artist,
                            lines: cached.clone(),
                        },
                    );
                } else if let Ok(lines) = fetch_synced_lyrics(&title, artist.as_deref(), duration_secs)
                {
                    if lyrics_cache.len() >= LYRICS_CACHE_CAP {
                        if let Some(oldest) = lyrics_cache_order.pop_front() {
                            lyrics_cache.remove(&oldest);
                        }
                    }
                    lyrics_cache.insert(key.clone(), lines.clone());
                    lyrics_cache_order.push_back(key);
                    emit_event(
                        hwnd_raw,
                        &events,
                        ServiceEvent::LyricsLoaded {
                            title,
                            artist,
                            lines,
                        },
                    );
                }
            }
            Ok(ServiceCommand::RefreshNow) => {
                let instant = Instant::now();
                next_smtc_poll = instant;
                next_audio_poll = instant;
                next_bt_poll = instant;
            }
            Err(RecvTimeoutError::Timeout) => {}
        }

        let tick = Instant::now();

        if tick >= next_smtc_poll {
            if let Some(client) = &mut smtc {
                let snap = client.snapshot();
                if last_media.as_ref() != Some(&snap) {
                    last_media = Some(snap.clone());
                    emit_event(hwnd_raw, &events, ServiceEvent::MediaUpdated(snap));
                }
            }
            next_smtc_poll = tick + SMTC_POLL_INTERVAL;
        }

        if tick >= next_audio_poll {
            if let Some(ctrl) = &audio {
                let snap = ctrl.snapshot();
                if last_audio != Some(snap) {
                    last_audio = Some(snap);
                    emit_event(hwnd_raw, &events, ServiceEvent::AudioUpdated(snap));
                }
            }
            next_audio_poll = tick + AUDIO_POLL_INTERVAL;
        }

        if tick >= next_bt_poll {
            match poll_connected_headset() {
                Some(headset) => {
                    if last_headset_name.as_deref() != Some(headset.name.as_str()) {
                        last_headset_name = Some(headset.name.clone());
                        emit_event(hwnd_raw, &events, ServiceEvent::HeadsetConnected(headset));
                    }
                }
                None => {
                    last_headset_name = None;
                }
            }
            next_bt_poll = tick + BLUETOOTH_POLL_INTERVAL;
        }

        if tick >= next_toast_poll {
            for (app, title, body) in toast_listener.poll() {
                emit_event(
                    hwnd_raw,
                    &events,
                    ServiceEvent::ExternalNotification { app, title, body },
                );
            }
            next_toast_poll = tick + TOAST_POLL_INTERVAL;
        }
    }

    if com_initialized {
        unsafe { CoUninitialize() };
    }
}
