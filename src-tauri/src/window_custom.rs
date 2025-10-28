use tauri::{AppHandle, Manager};

use crate::app_handle::{attach_pinning_listeners, bump_topmost_soft, position_bottom_right};
use crate::constants::{MAIN_LABEL, PADDING_PX};

pub fn configure_overlay_window(app_handle: &AppHandle) -> tauri::Result<()> {
   let win = app_handle
      .get_webview_window(MAIN_LABEL)
      .expect("expected window 'main' from tauri.conf.json");

   win.set_always_on_top(true)?;
   win.set_decorations(false)?;
   win.set_skip_taskbar(true)?;
   win.set_ignore_cursor_events(true)?;

   position_bottom_right(app_handle, MAIN_LABEL, PADDING_PX)?;
   bump_topmost_soft(app_handle, MAIN_LABEL);

   let pinned_flag = {
      let st = app_handle.state::<crate::app_handle::OverlayState>();
      st.pinned.clone()
   };
   attach_pinning_listeners(app_handle, pinned_flag)?;

   Ok(())
}
