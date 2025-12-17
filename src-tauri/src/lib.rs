#![allow(unexpected_cfgs)]

#[cfg(target_os = "macos")]
mod macos;

use std::sync::atomic::{AtomicBool, Ordering};

static GLASS_APPLIED: AtomicBool = AtomicBool::new(false);

#[tauri::command]
fn liquid_glass_set_variant(window: tauri::Window, variant: i64) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        // validate early so frontend gets immediate feedback
        if !(0..=23).contains(&variant) {
            return Err("variant must be between 0 and 23".into());
        }

        let _ = window.run_on_main_thread(move || {
            let r = unsafe { crate::macos::liquid::set_variant(variant) };
            if let Err(e) = r {
                eprintln!("[tauri-liquid-glass] set_variant failed: {e}");
            }
        });

        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = (window, variant);
        Err("liquid glass is only supported on macOS".into())
    }
}

#[tauri::command]
fn liquid_glass_known_variants() -> Vec<(String, i64)> {
    #[cfg(target_os = "macos")]
    {
        macos::liquid::known_variants()
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    }
    #[cfg(not(target_os = "macos"))]
    {
        vec![]
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            liquid_glass_set_variant,
            liquid_glass_known_variants
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                use tauri::Manager;

                if let Some(window) = app.get_webview_window("main") {
                    macos::controls::setup_toolbar(&window);
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            #[cfg(target_os = "macos")]
            {
                let should_try = matches!(
                    event,
                    tauri::WindowEvent::Focused(true)
                        | tauri::WindowEvent::Resized(_)
                        | tauri::WindowEvent::Moved(_)
                );

                if should_try && !GLASS_APPLIED.swap(true, Ordering::SeqCst) {
                    let _ = window.run_on_main_thread({
                        let window = window.clone();
                        move || match window.ns_window() {
                            Ok(ns_window) => unsafe {
                                macos::liquid::apply_liquid_glass(ns_window as cocoa::base::id);
                            },
                            Err(err) => {
                                eprintln!("[tauri-liquid-glass] ns_window() failed: {err}");
                                GLASS_APPLIED.store(false, Ordering::SeqCst);
                            }
                        }
                    });
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
