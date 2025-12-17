use objc2::{rc::Retained, MainThreadOnly};
use objc2_app_kit::{NSToolbar, NSWindow, NSWindowToolbarStyle};
use objc2_foundation::{ns_string, MainThreadMarker};

pub fn setup_toolbar<R: tauri::Runtime>(window: &tauri::WebviewWindow<R>) {
    unsafe {
        let mtm = MainThreadMarker::new().expect("must be on main thread");
        let ns_window = window.ns_window().expect("Failed to get ns_window") as *mut NSWindow;

        let toolbar: Retained<NSToolbar> =
            NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), ns_string!("main_toolbar"));

        (*ns_window).setToolbar(Some(&toolbar));
        (*ns_window).setToolbarStyle(NSWindowToolbarStyle::Unified);
    }
}
