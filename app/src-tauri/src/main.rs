//! The desktop app: opens the window and answers the React screens.

// Stops Windows from opening a console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anti_gaming_shared::MAX_DAILY_MINUTES;

/// Called from React with `invoke("max_daily_minutes")`.
#[tauri::command]
fn max_daily_minutes() -> u32 {
    MAX_DAILY_MINUTES
}

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![max_daily_minutes])
        .run(tauri::generate_context!())
}
