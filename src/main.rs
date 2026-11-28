#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod config;
mod modules;
mod platform;
mod ui;

use config::{data_dir, Settings};
use modules::AppModules;
use platform::SingleInstanceGuard;
use std::path::PathBuf;
use ui::NotchWindow;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

fn main() {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--write-ico" {
            let ico_path = args
                .next()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("assets/luixiang.ico"));
            if let Err(err) = platform::write_ico_file(&ico_path) {
                eprintln!("ico export error: {err}");
                std::process::exit(1);
            }
            println!("{}", ico_path.display());
            return;
        }
        if arg == "--export-previews" {
            let dir = args
                .next()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("previews"));
            match ui::preview::export_all_previews(&dir) {
                Ok(paths) => {
                    for path in paths {
                        println!("{}", path.display());
                    }
                    let ico_path = std::path::Path::new("assets/luixiang.ico");
                    if let Err(err) = platform::write_ico_file(ico_path) {
                        eprintln!("ico export error: {err}");
                        std::process::exit(1);
                    }
                    println!("{}", ico_path.display());
                    return;
                }
                Err(err) => {
                    eprintln!("export error: {err}");
                    std::process::exit(1);
                }
            }
        }
    }

    let Ok(Some(_guard)) = SingleInstanceGuard::acquire() else {
        return;
    };

    let dir = data_dir();
    let settings = dir
        .as_deref()
        .and_then(|d| Settings::load_from(&d.join("settings.txt")).ok())
        .unwrap_or_default();

    let modules = AppModules::load(dir.as_deref(), &settings);

    if let Ok(window) = NotchWindow::create(settings, modules) {
        window.run_message_loop();
    }
}
