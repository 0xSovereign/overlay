#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_handle;
mod commands;
mod constants;
mod window_custom;

use app_handle::OverlayState;
use window_custom::configure_overlay_window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
   tauri::Builder::default()
      .plugin(tauri_plugin_window_state::Builder::new().build())
      .plugin(tauri_plugin_shell::init())
      .plugin(tauri_plugin_process::init())
      .plugin(tauri_plugin_fs::init())
      .plugin(tauri_plugin_opener::init())
      .manage(OverlayState::default())
      .invoke_handler(tauri::generate_handler![commands::set_pinned])
      .setup(|app| {
         configure_overlay_window(&app.handle())?;
         Ok(())
      })
      .run(tauri::generate_context!())
      .expect("error while running tauri application");
}
