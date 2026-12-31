//! Puts Vietnamese into apps that mishandle the Vietnamese keyboard built into Windows.
//!
//! While a listed app is in front and the keyboard is set to Vietnamese, letters are taken before
//! Windows sees them and finished text is sent instead, so the app never gets a half-typed word.
//! No key is looked at while any other app is in front.
#![windows_subsystem = "windows"]

mod app;
mod keyboard;
mod rules;
mod startup;
mod tray;

use std::path::PathBuf;

/// `%APPDATA%\VietnameseFix`, or the folder after `--data-dir`.
fn folder() -> PathBuf {
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--data-dir"
            && let Some(folder) = args.next()
        {
            return folder.into();
        }
    }
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("VietnameseFix")
}

fn main() {
    // The installer asks the running copy to leave before it replaces the file.
    if std::env::args().any(|arg| arg == "--quit") {
        return app::quit_running();
    }
    if let Err(error) = app::run(folder().join("rules.json")) {
        app::fatal(&format!("Không chạy được: {}", error.message()));
        std::process::exit(1);
    }
}
