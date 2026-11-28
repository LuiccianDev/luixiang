pub mod ask;
pub mod focus;
pub mod integrations;
pub mod music;
pub mod shelf;
pub mod todo;
pub mod water;

#[allow(unused_imports)]
pub use ask::AskLuixiangState;
#[allow(unused_imports)]
pub use focus::{FocusPhase, FocusTimer};
#[allow(unused_imports)]
pub use integrations::{
    extract_host, validate_api_key_format, validate_calendar_url, validate_https_or_webcal_url,
    validate_https_url, AiProvider, CalendarProvider, IntegrationError, LyricLine, LyricsProvider,
    OcrProvider, OfflineIntegrations, RatesProvider, ServiceDescriptor,
    ServiceEntry, ServiceId, ServiceRegistry, ServiceStatus, ServiceTransport,
};
#[allow(unused_imports)]
pub use music::MusicState;
#[allow(unused_imports)]
pub use shelf::{ShelfStore, ShelfTab};
#[allow(unused_imports)]
pub use todo::{TodoItem, TodoStore};
#[allow(unused_imports)]
pub use water::{WaterTracker, WaterViewMode};

use crate::config::Settings;
use std::path::Path;

#[derive(Debug)]
pub struct AppModules {
    pub music: MusicState,
    pub todo: TodoStore,
    pub water: WaterTracker,
    pub focus: FocusTimer,
    pub shelf: ShelfStore,
    pub ask: AskLuixiangState,
    pub integrations: OfflineIntegrations,
    pub services: ServiceRegistry,
}

impl AppModules {
    pub fn load(data_dir: Option<&Path>, settings: &Settings) -> Self {
        let todo = data_dir
            .and_then(|d| TodoStore::load_from(&d.join("todo.txt")).ok())
            .unwrap_or_default();

        let water = data_dir
            .and_then(|d| WaterTracker::load_from(&d.join("water.txt")).ok())
            .unwrap_or_default();

        let mut shelf = data_dir
            .and_then(|d| ShelfStore::load_from(&d.join("shelf.txt")).ok())
            .unwrap_or_default();
        if settings.shelf_clear {
            shelf.clear();
        }

        let focus = FocusTimer::from_settings(
            settings.focus_minutes,
            settings.short_break_minutes,
            settings.long_break_minutes,
        );

        let mut services = ServiceRegistry::from_data_dir(data_dir);
        services.set_lyrics_enabled(settings.lyrics);

        Self {
            music: MusicState::default(),
            todo,
            water,
            focus,
            shelf,
            ask: AskLuixiangState::default(),
            integrations: OfflineIntegrations,
            services,
        }
    }
}
