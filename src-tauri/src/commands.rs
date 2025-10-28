use crate::app_handle::OverlayState;
use tauri::State;

// Optional
#[tauri::command]
pub fn set_pinned(state: State<OverlayState>, pinned: bool) {
   state
      .pinned
      .store(pinned, std::sync::atomic::Ordering::Relaxed);
}
