use std::sync::{
   atomic::{AtomicBool, Ordering},
   Arc,
};

use tauri::{AppHandle, Manager, PhysicalPosition, WindowEvent};

use crate::constants::{MAIN_LABEL, PADDING_PX};

#[derive(Clone)]
pub struct OverlayState {
   pub pinned: Arc<AtomicBool>,
}

impl Default for OverlayState {
   fn default() -> Self {
      Self {
         // pinned by default
         pinned: Arc::new(AtomicBool::new(true)),
      }
   }
}

pub fn position_bottom_right(app: &AppHandle, label: &str, padding: i32) -> tauri::Result<()> {
   if let Some(win) = app.get_webview_window(label) {
      let monitor = win
         .current_monitor()?
         .or_else(|| app.primary_monitor().ok().flatten());

      if let Some(monitor) = monitor {
         let screen_pos = monitor.position();
         let screen_size = monitor.size();
         let outer = win.outer_size()?;
         let x = screen_pos.x + (screen_size.width as i32 - outer.width as i32 - padding);
         let taskbar_height = 32; // px
         let y = screen_pos.y
            + (screen_size.height as i32 - outer.height as i32 - padding - taskbar_height);

         win.set_position(PhysicalPosition::new(x, y))?;
      }
   }
   Ok(())
}

pub fn bump_topmost_soft(app: &AppHandle, label: &str) {
   if let Some(win) = app.get_webview_window(label) {
      let _ = win.set_always_on_top(false);
      let _ = win.set_always_on_top(true);
   }
}

pub fn attach_pinning_listeners(
   app_handle: &AppHandle,
   pinned_flag: Arc<AtomicBool>,
) -> tauri::Result<()> {
   if let Some(win) = app_handle.get_webview_window(MAIN_LABEL) {
      let app_for_events = app_handle.clone();

      win.on_window_event(move |e| {
         if !pinned_flag.load(Ordering::Relaxed) {
            return;
         }

         match e {
            WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. }
            | WindowEvent::Moved(_) => {
               let _ = position_bottom_right(&app_for_events, MAIN_LABEL, PADDING_PX);
               bump_topmost_soft(&app_for_events, MAIN_LABEL);
            }

            WindowEvent::Focused(false) | WindowEvent::ThemeChanged(_) => {
               bump_topmost_soft(&app_for_events, MAIN_LABEL);
            }

            _ => {}
         }
      });
   }
   Ok(())
}
