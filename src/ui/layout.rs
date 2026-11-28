use crate::modules::{AppModules, ServiceId, ServiceStatus, ShelfTab, TodoStore};
use crate::ui::state::{NotchMode, NotchPage};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectF {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl RectF {
    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }

    pub fn width(&self) -> f32 {
        (self.right - self.left).max(0.0)
    }

    pub fn height(&self) -> f32 {
        (self.bottom - self.top).max(0.0)
    }

    pub fn center(&self) -> (f32, f32) {
        ((self.left + self.right) * 0.5, (self.top + self.bottom) * 0.5)
    }

    pub fn to_d2d(self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.left,
            top: self.top,
            right: self.right,
            bottom: self.bottom,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    PrevPage,
    NextPage,
    SelectPage(NotchPage),
    OpenAskLuixiang,
    OpenSettings,
    AskSubmit,
    AskCopyAnswer,
    AskClear,
    AskOpenSettings,
    DockHoverZone,
    MusicPlayPause,
    MusicPrev,
    MusicNext,
    MusicLyrics,
    MusicVolume,
    MusicProgressBar,
    MusicSeekLyric(usize),
    PomodoroStartPause,
    PomodoroReset,
    WaterDrink,
    WaterToggleBell,
    WaterSettings,
    WaterToggleView,
    ShelfClear,
    ShelfOpenFile(usize),
    ShelfSelectTab(ShelfTab),
    ShelfCopyClipboard(usize),
    TodoAddToggle,
    TodoEditToggle,
    TodoToggleItem(usize),
    TodoDeleteItem(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DockLayout {
    pub pill: RectF,
    pub page_slots: Vec<(NotchPage, RectF)>,
    pub divider_x: f32,
    pub ask_slot: RectF,
    pub settings_slot: RectF,
}

pub fn dock_trigger_rect(width: f32, height: f32) -> RectF {
    let trigger_w = 160.0;
    let left = (width - trigger_w) * 0.5;
    RectF::new(left, height - 30.0, left + trigger_w, height - 4.0)
}

pub fn dock_pill_rect(width: f32, height: f32) -> RectF {
    compute_dock_layout(width, height).pill
}

pub fn compute_dock_layout(width: f32, height: f32) -> DockLayout {
    compute_dock_layout_for_pages(width, height, &NotchPage::ALL)
}

pub fn compute_dock_layout_for_pages(width: f32, height: f32, pages: &[NotchPage]) -> DockLayout {
    let slot_w = 30.0;
    let slot_gap = 3.0;
    let pad_x = 10.0;
    let n = pages.len();
    let pages_w = if n > 0 {
        (n as f32) * slot_w + ((n - 1) as f32) * slot_gap
    } else {
        0.0
    };
    let pill_w = pad_x + pages_w + 7.0 + 6.0 + slot_w + slot_gap + slot_w + pad_x;
    let left = (width - pill_w) * 0.5;
    let pill = RectF::new(left, height - 40.0, left + pill_w, height - 8.0);
    let slot_top = pill.top + 3.0;
    let slot_bottom = pill.bottom - 3.0;

    let mut x = pill.left + pad_x;
    let mut page_slots = Vec::with_capacity(n);
    for &page in pages {
        page_slots.push((page, RectF::new(x, slot_top, x + slot_w, slot_bottom)));
        x += slot_w + slot_gap;
    }

    let divider_x = pill.left + pad_x + pages_w + 7.0;
    let ask_left = divider_x + 6.0;
    let ask_slot = RectF::new(ask_left, slot_top, ask_left + slot_w, slot_bottom);
    let settings_left = ask_slot.right + slot_gap;
    let settings_slot = RectF::new(settings_left, slot_top, settings_left + slot_w, slot_bottom);

    DockLayout {
        pill,
        page_slots,
        divider_x,
        ask_slot,
        settings_slot,
    }
}

pub fn todo_display_order(todo: &TodoStore, ordered: bool) -> Vec<usize> {
    if !ordered {
        return (0..todo.items.len()).collect();
    }
    let mut indices = Vec::with_capacity(todo.items.len());
    for (idx, item) in todo.items.iter().enumerate() {
        if !item.done {
            indices.push(idx);
        }
    }
    for (idx, item) in todo.items.iter().enumerate() {
        if item.done {
            indices.push(idx);
        }
    }
    indices
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitRegion {
    pub rect: RectF,
    pub action: UiAction,
}

pub fn compute_hit_regions(
    mode: &NotchMode,
    width: f32,
    height: f32,
    dock_open: bool,
    modules: &AppModules,
) -> Vec<HitRegion> {
    compute_hit_regions_with_options(
        mode,
        width,
        height,
        dock_open,
        modules,
        &NotchPage::ALL,
        false,
    )
}

pub fn compute_hit_regions_with_options(
    mode: &NotchMode,
    width: f32,
    height: f32,
    dock_open: bool,
    modules: &AppModules,
    pages: &[NotchPage],
    todo_ordered: bool,
) -> Vec<HitRegion> {
    if matches!(mode, NotchMode::AskLuixiang) {
        let mut regions = Vec::with_capacity(5);
        regions.push(HitRegion {
            rect: RectF::new(width - 90.0, 47.0, width - 32.0, 75.0),
            action: UiAction::AskSubmit,
        });
        let gemini_ready = matches!(
            modules.services.status(ServiceId::AiGemini),
            Some(ServiceStatus::Ready | ServiceStatus::Configured)
        );
        if !gemini_ready && modules.ask.last_response.is_none() && modules.ask.last_error.is_none()
        {
            regions.push(HitRegion {
                rect: RectF::new(width * 0.5 - 66.0, 134.0, width * 0.5 + 66.0, 160.0),
                action: UiAction::AskOpenSettings,
            });
        }
        if modules.ask.last_response.is_some() {
            regions.push(HitRegion {
                rect: RectF::new(width - 156.0, height - 34.0, width - 96.0, height - 10.0),
                action: UiAction::AskCopyAnswer,
            });
        }
        regions.push(HitRegion {
            rect: RectF::new(width - 88.0, height - 34.0, width - 28.0, height - 10.0),
            action: UiAction::AskClear,
        });
        regions.push(HitRegion {
            rect: RectF::new(width - 134.0, 14.0, width - 28.0, 36.0),
            action: UiAction::AskOpenSettings,
        });
        return regions;
    }

    let NotchMode::Expanded { page } = *mode else {
        return Vec::new();
    };

    let lyrics_split = page == NotchPage::Music && modules.music.lyrics_open;
    let mut regions = Vec::with_capacity(28);

    if !lyrics_split {
        let mid_y = height * 0.5;
        regions.push(HitRegion {
            rect: RectF::new(17.0, mid_y - 15.0, 45.0, mid_y + 13.0),
            action: UiAction::PrevPage,
        });
        regions.push(HitRegion {
            rect: RectF::new(width - 45.0, mid_y - 15.0, width - 17.0, mid_y + 13.0),
            action: UiAction::NextPage,
        });

        if dock_open {
            let dock = compute_dock_layout_for_pages(width, height, pages);
            for (candidate, rect) in dock.page_slots {
                regions.push(HitRegion {
                    rect,
                    action: UiAction::SelectPage(candidate),
                });
            }
            regions.push(HitRegion {
                rect: dock.ask_slot,
                action: UiAction::OpenAskLuixiang,
            });
            regions.push(HitRegion {
                rect: dock.settings_slot,
                action: UiAction::OpenSettings,
            });
        } else {
            let active_w = 18.0;
            let inactive_w = 5.0;
            let gap = 6.0;
            let n = pages.len().max(1) as f32;
            let total_dots_w = active_w + inactive_w * (n - 1.0) + gap * (n - 1.0);
            let mut dot_x = (width - total_dots_w) * 0.5;
            let dot_cy = height - 18.0;
            for &candidate in pages {
                let w = if candidate == page { active_w } else { inactive_w };
                regions.push(HitRegion {
                    rect: RectF::new(dot_x - 2.0, dot_cy - 8.0, dot_x + w + 2.0, dot_cy + 8.0),
                    action: UiAction::SelectPage(candidate),
                });
                dot_x += w + gap;
            }
            regions.push(HitRegion {
                rect: dock_trigger_rect(width, height),
                action: UiAction::DockHoverZone,
            });
        }
    }

    match page {
        NotchPage::Music if lyrics_split => {
            regions.push(HitRegion {
                rect: RectF::new(82.0, 102.0, 244.0, 122.0),
                action: UiAction::MusicProgressBar,
            });
            regions.push(HitRegion {
                rect: RectF::new(62.0, 128.0, 96.0, 158.0),
                action: UiAction::MusicLyrics,
            });
            regions.push(HitRegion {
                rect: RectF::new(112.0, 128.0, 146.0, 158.0),
                action: UiAction::MusicPrev,
            });
            regions.push(HitRegion {
                rect: RectF::new(162.0, 128.0, 196.0, 158.0),
                action: UiAction::MusicPlayPause,
            });
            regions.push(HitRegion {
                rect: RectF::new(212.0, 128.0, 246.0, 158.0),
                action: UiAction::MusicNext,
            });

            let visible = modules.music.visible_lyric_window(4);
            for (row_idx, (lyric_idx, _, _)) in visible.into_iter().enumerate() {
                let top = 28.0 + (row_idx as f32) * 34.0;
                regions.push(HitRegion {
                    rect: RectF::new(318.0, top, width - 28.0, top + 30.0),
                    action: UiAction::MusicSeekLyric(lyric_idx),
                });
            }
        }
        NotchPage::Music => {
            regions.push(HitRegion {
                rect: RectF::new(114.0, 104.0, 372.0, 124.0),
                action: UiAction::MusicProgressBar,
            });
            regions.push(HitRegion {
                rect: RectF::new(72.0, 128.0, 108.0, 158.0),
                action: UiAction::MusicLyrics,
            });
            regions.push(HitRegion {
                rect: RectF::new(178.0, 128.0, 214.0, 158.0),
                action: UiAction::MusicPrev,
            });
            regions.push(HitRegion {
                rect: RectF::new(228.0, 126.0, 264.0, 160.0),
                action: UiAction::MusicPlayPause,
            });
            regions.push(HitRegion {
                rect: RectF::new(278.0, 128.0, 314.0, 158.0),
                action: UiAction::MusicNext,
            });
            regions.push(HitRegion {
                rect: RectF::new(382.0, 128.0, 418.0, 158.0),
                action: UiAction::MusicVolume,
            });
        }
        NotchPage::Pomodoro => {
            regions.push(HitRegion {
                rect: RectF::new(330.0, 56.0, 408.0, 86.0),
                action: UiAction::PomodoroStartPause,
            });
            regions.push(HitRegion {
                rect: RectF::new(416.0, 56.0, 446.0, 86.0),
                action: UiAction::PomodoroReset,
            });
        }
        NotchPage::Water => {
            regions.push(HitRegion {
                rect: RectF::new(166.0, 56.0, 210.0, 80.0),
                action: UiAction::WaterToggleBell,
            });
            regions.push(HitRegion {
                rect: RectF::new(48.0, 128.0, 122.0, 158.0),
                action: UiAction::WaterDrink,
            });
            regions.push(HitRegion {
                rect: RectF::new(128.0, 128.0, 212.0, 158.0),
                action: UiAction::WaterSettings,
            });
            regions.push(HitRegion {
                rect: RectF::new(238.0, 50.0, 434.0, 158.0),
                action: UiAction::WaterToggleView,
            });
        }
        NotchPage::Shelf => {
            regions.push(HitRegion {
                rect: RectF::new(50.0, 45.0, 110.0, 65.0),
                action: UiAction::ShelfSelectTab(ShelfTab::Files),
            });
            regions.push(HitRegion {
                rect: RectF::new(114.0, 45.0, 194.0, 65.0),
                action: UiAction::ShelfSelectTab(ShelfTab::Clipboard),
            });

            match modules.shelf.active_tab {
                ShelfTab::Files => {
                    if !modules.shelf.files.is_empty() {
                        regions.push(HitRegion {
                            rect: RectF::new(382.0, 45.0, 442.0, 65.0),
                            action: UiAction::ShelfClear,
                        });
                        let count = modules.shelf.files.len().min(4);
                        for idx in 0..count {
                            let col = idx % 2;
                            let row = idx / 2;
                            let left = if col == 0 { 62.0 } else { 252.0 };
                            let top = if row == 0 { 76.0 } else { 118.0 };
                            regions.push(HitRegion {
                                rect: RectF::new(left, top, left + 178.0, top + 34.0),
                                action: UiAction::ShelfOpenFile(idx),
                            });
                        }
                    }
                }
                ShelfTab::Clipboard => {
                    if !modules.shelf.clipboard_items.is_empty() {
                        regions.push(HitRegion {
                            rect: RectF::new(382.0, 45.0, 442.0, 65.0),
                            action: UiAction::ShelfClear,
                        });
                        let count = modules.shelf.clipboard_items.len().min(3);
                        for idx in 0..count {
                            let top = 74.0 + (idx as f32) * 28.0;
                            regions.push(HitRegion {
                                rect: RectF::new(60.0, top, 432.0, top + 24.0),
                                action: UiAction::ShelfCopyClipboard(idx),
                            });
                        }
                    }
                }
            }
        }
        NotchPage::TodoList => {
            regions.push(HitRegion {
                rect: RectF::new(48.0, 128.0, 138.0, 158.0),
                action: UiAction::TodoAddToggle,
            });
            regions.push(HitRegion {
                rect: RectF::new(144.0, 128.0, 228.0, 158.0),
                action: UiAction::TodoEditToggle,
            });

            let max_rows = if modules.todo.adding { 2 } else { 3 };
            let start_y = if modules.todo.adding { 86.0 } else { 52.0 };
            let row_h = 31.0;
            let row_gap = 6.0;
            let ordered_indices = todo_display_order(&modules.todo, todo_ordered);
            for (row_idx, &item_idx) in ordered_indices.iter().take(max_rows).enumerate() {
                let top = start_y + (row_idx as f32) * (row_h + row_gap);
                let bottom = top + row_h;
                if modules.todo.edit_mode {
                    regions.push(HitRegion {
                        rect: RectF::new(242.0, top, 412.0, bottom),
                        action: UiAction::TodoToggleItem(item_idx),
                    });
                    regions.push(HitRegion {
                        rect: RectF::new(414.0, top, 438.0, bottom),
                        action: UiAction::TodoDeleteItem(item_idx),
                    });
                } else {
                    regions.push(HitRegion {
                        rect: RectF::new(242.0, top, 438.0, bottom),
                        action: UiAction::TodoToggleItem(item_idx),
                    });
                }
            }
        }
        NotchPage::Widgets => {}
    }

    regions
}

pub fn hit_test(regions: &[HitRegion], x: f32, y: f32) -> Option<UiAction> {
    regions
        .iter()
        .find(|region| region.rect.contains(x, y))
        .map(|region| region.action)
}

pub fn region_for(regions: &[HitRegion], action: UiAction) -> Option<RectF> {
    regions
        .iter()
        .find(|region| region.action == action)
        .map(|region| region.rect)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Settings;
    use crate::modules::MusicState;
    use crate::ui::state::{
        EXPANDED_HEIGHT, EXPANDED_WIDTH, LYRICS_EXPANDED_HEIGHT, LYRICS_EXPANDED_WIDTH,
    };
    use std::path::PathBuf;

    #[test]
    fn hit_regions_match_controls_across_pages() {
        let settings = Settings::default();
        let mut modules = AppModules::load(None, &settings);
        modules.todo.add("Ship notch UI");
        modules.todo.edit_mode = true;
        modules.shelf.add_path(PathBuf::from(r"C:\Temp\report.pdf"));

        let music_regions = compute_hit_regions(
            &NotchMode::Expanded {
                page: NotchPage::Music,
            },
            EXPANDED_WIDTH,
            EXPANDED_HEIGHT,
            false,
            &modules,
        );
        let play_rect = region_for(&music_regions, UiAction::MusicPlayPause).unwrap();
        let (px, py) = play_rect.center();
        assert_eq!(hit_test(&music_regions, px, py), Some(UiAction::MusicPlayPause));

        let bar_rect = region_for(&music_regions, UiAction::MusicProgressBar).unwrap();
        let (bx, by) = bar_rect.center();
        assert_eq!(hit_test(&music_regions, bx, by), Some(UiAction::MusicProgressBar));

        let next_rect = region_for(&music_regions, UiAction::NextPage).unwrap();
        let (nx, ny) = next_rect.center();
        assert_eq!(hit_test(&music_regions, nx, ny), Some(UiAction::NextPage));

        modules.music = MusicState::demo_synced_preview();
        let lyrics_regions = compute_hit_regions(
            &NotchMode::Expanded {
                page: NotchPage::Music,
            },
            LYRICS_EXPANDED_WIDTH,
            LYRICS_EXPANDED_HEIGHT,
            false,
            &modules,
        );
        let split_bar = region_for(&lyrics_regions, UiAction::MusicProgressBar).unwrap();
        let (sbx, sby) = split_bar.center();
        assert_eq!(hit_test(&lyrics_regions, sbx, sby), Some(UiAction::MusicProgressBar));
        let line_rect = region_for(&lyrics_regions, UiAction::MusicSeekLyric(1)).unwrap();
        let (lx, ly) = line_rect.center();
        assert_eq!(hit_test(&lyrics_regions, lx, ly), Some(UiAction::MusicSeekLyric(1)));

        let water_regions = compute_hit_regions(
            &NotchMode::Expanded {
                page: NotchPage::Water,
            },
            EXPANDED_WIDTH,
            EXPANDED_HEIGHT,
            false,
            &modules,
        );
        let toggle_view = region_for(&water_regions, UiAction::WaterToggleView).unwrap();
        assert!(toggle_view.contains(330.0, 108.0));

        let todo_regions = compute_hit_regions(
            &NotchMode::Expanded {
                page: NotchPage::TodoList,
            },
            EXPANDED_WIDTH,
            EXPANDED_HEIGHT,
            false,
            &modules,
        );
        let del_rect = region_for(&todo_regions, UiAction::TodoDeleteItem(0)).unwrap();
        let (dx, dy) = del_rect.center();
        assert_eq!(hit_test(&todo_regions, dx, dy), Some(UiAction::TodoDeleteItem(0)));

        let shelf_regions = compute_hit_regions(
            &NotchMode::Expanded {
                page: NotchPage::Shelf,
            },
            EXPANDED_WIDTH,
            EXPANDED_HEIGHT,
            false,
            &modules,
        );
        let file_rect = region_for(&shelf_regions, UiAction::ShelfOpenFile(0)).unwrap();
        let (fx, fy) = file_rect.center();
        assert_eq!(hit_test(&shelf_regions, fx, fy), Some(UiAction::ShelfOpenFile(0)));

        assert!(
            compute_hit_regions(&NotchMode::Collapsed, 200.0, 36.0, false, &modules).is_empty()
        );
    }

    #[test]
    fn dock_hit_regions_resolve_all_pages_and_settings_gear() {
        let settings = Settings::default();
        let modules = AppModules::load(None, &settings);

        let closed = compute_hit_regions(
            &NotchMode::Expanded {
                page: NotchPage::Water,
            },
            EXPANDED_WIDTH,
            EXPANDED_HEIGHT,
            false,
            &modules,
        );
        let trigger = region_for(&closed, UiAction::DockHoverZone).unwrap();
        assert!(trigger.contains(EXPANDED_WIDTH * 0.5, EXPANDED_HEIGHT - 18.0));

        let open = compute_hit_regions(
            &NotchMode::Expanded {
                page: NotchPage::Water,
            },
            EXPANDED_WIDTH,
            EXPANDED_HEIGHT,
            true,
            &modules,
        );
        for page in NotchPage::ALL {
            let slot = region_for(&open, UiAction::SelectPage(page)).unwrap();
            let (cx, cy) = slot.center();
            assert_eq!(hit_test(&open, cx, cy), Some(UiAction::SelectPage(page)));
        }
        let ask = region_for(&open, UiAction::OpenAskLuixiang).unwrap();
        let (ax, ay) = ask.center();
        assert_eq!(hit_test(&open, ax, ay), Some(UiAction::OpenAskLuixiang));
        let gear = region_for(&open, UiAction::OpenSettings).unwrap();
        let (gx, gy) = gear.center();
        assert_eq!(hit_test(&open, gx, gy), Some(UiAction::OpenSettings));

        let ask_regions = compute_hit_regions(
            &NotchMode::AskLuixiang,
            crate::ui::state::ASK_WIDTH,
            crate::ui::state::ASK_HEIGHT,
            false,
            &modules,
        );
        let send = region_for(&ask_regions, UiAction::AskSubmit).unwrap();
        let (sx, sy) = send.center();
        assert_eq!(hit_test(&ask_regions, sx, sy), Some(UiAction::AskSubmit));
        assert!(region_for(&ask_regions, UiAction::AskClear).is_some());
    }

    #[test]
    fn todo_display_order_and_dynamic_dock_layout_match_options() {
        let mut store = TodoStore::default();
        store.add("Done first");
        store.add("Pending second");
        store.add("Done third");
        store.add("Pending fourth");
        let _ = store.toggle(0);
        let _ = store.toggle(2);

        assert_eq!(todo_display_order(&store, false), vec![0, 1, 2, 3]);
        assert_eq!(todo_display_order(&store, true), vec![1, 3, 0, 2]);

        let settings = Settings::default();
        let mut modules = AppModules::load(None, &settings);
        modules.todo = store;
        let ordered_regions = compute_hit_regions_with_options(
            &NotchMode::Expanded {
                page: NotchPage::TodoList,
            },
            EXPANDED_WIDTH,
            EXPANDED_HEIGHT,
            false,
            &modules,
            &NotchPage::ALL,
            true,
        );
        let first_row = region_for(&ordered_regions, UiAction::TodoToggleItem(1)).unwrap();
        let second_row = region_for(&ordered_regions, UiAction::TodoToggleItem(3)).unwrap();
        let third_row = region_for(&ordered_regions, UiAction::TodoToggleItem(0)).unwrap();
        assert!(first_row.top < second_row.top);
        assert!(second_row.top < third_row.top);

        let five_pages = crate::ui::state::enabled_pages(false);
        let dock_five = compute_dock_layout_for_pages(EXPANDED_WIDTH, EXPANDED_HEIGHT, &five_pages);
        let dock_six = compute_dock_layout(EXPANDED_WIDTH, EXPANDED_HEIGHT);
        assert_eq!(dock_five.page_slots.len(), 5);
        assert!(dock_five.pill.width() < dock_six.pill.width());
    }
}
