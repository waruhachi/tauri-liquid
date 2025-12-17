#![cfg(target_os = "macos")]

use std::sync::{Mutex, OnceLock};

use cocoa::appkit::{
    NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState,
    NSVisualEffectView,
};
use cocoa::base::{id, nil};
use cocoa::foundation::NSString;
use objc::runtime::{Class, Sel};
use objc::{msg_send, sel, sel_impl};

#[link(name = "Foundation", kind = "framework")]
extern "C" {
    fn NSClassFromString(name: id) -> *const Class;
}

#[link(name = "objc")]
extern "C" {
    fn objc_msgSend();
}

// Store as an address to satisfy Send/Sync rules for statics.
static GLASS_VIEW_ADDR: OnceLock<Mutex<Option<usize>>> = OnceLock::new();

fn glass_store() -> &'static Mutex<Option<usize>> {
    GLASS_VIEW_ADDR.get_or_init(|| Mutex::new(None))
}

unsafe fn sel_from_str(name: &str) -> Sel {
    Sel::register(name)
}

unsafe fn responds(obj: id, s: Sel) -> bool {
    let r: bool = msg_send![obj, respondsToSelector: s];
    r
}

unsafe fn resolve_setter(obj: id, key: &str) -> Option<Sel> {
    if key.is_empty() {
        return None;
    }

    // private: set_<key>:
    let private_name = format!("set_{}:", key);
    let s = sel_from_str(&private_name);
    if responds(obj, s) {
        return Some(s);
    }

    // public: set<Key>:
    let mut chars = key.chars();
    let first = chars.next().unwrap();
    let rest: String = chars.collect();
    let public_name = format!("set{}{}:", first.to_ascii_uppercase(), rest);
    let s = sel_from_str(&public_name);
    if responds(obj, s) {
        return Some(s);
    }

    None
}

unsafe fn set_int_property(obj: id, key: &str, value: i64) -> bool {
    let Some(setter) = resolve_setter(obj, key) else {
        eprintln!("[tauri-liquid-glass] No setter found for key '{key}'");
        return false;
    };

    type MsgSendInt = unsafe extern "C" fn(id, Sel, i64);
    let f: MsgSendInt = std::mem::transmute(objc_msgSend as *const ());
    f(obj, setter, value);
    true
}

/// Call this ONLY on the main thread.
pub unsafe fn apply_liquid_glass(ns_window: id) {
    if ns_window == nil {
        return;
    }

    let content_view: id = msg_send![ns_window, contentView];
    if content_view == nil {
        return;
    }

    let bounds = NSView::bounds(content_view);

    let name: id = NSString::alloc(nil).init_str("NSGlassEffectView");
    let glass_cls: *const Class = NSClassFromString(name);

    eprintln!(
        "[tauri-liquid-glass] NSGlassEffectView available? {}",
        !glass_cls.is_null()
    );

    let glass_view: id = if !glass_cls.is_null() {
        let v: id = msg_send![glass_cls, alloc];
        let v: id = msg_send![v, initWithFrame: bounds];
        v
    } else {
        let v: id = NSVisualEffectView::alloc(nil);
        let v: id = msg_send![v, initWithFrame: bounds];

        let () = msg_send![v, setBlendingMode: NSVisualEffectBlendingMode::BehindWindow];
        let () = msg_send![v, setMaterial: NSVisualEffectMaterial::UnderWindowBackground];
        let () = msg_send![v, setState: NSVisualEffectState::Active];

        v
    };

    if glass_view == nil {
        return;
    }

    let () = msg_send![glass_view, setAutoresizingMask: (1 << 1) | (1 << 4)];
    let () = msg_send![glass_view, setFrame: bounds];

    // IMPORTANT: must be -1 or 1
    const NS_WINDOW_BELOW: i64 = -1;
    let () = msg_send![
      content_view,
      addSubview: glass_view
      positioned: NS_WINDOW_BELOW
      relativeTo: nil
    ];

    *glass_store().lock().unwrap() = Some(glass_view as usize);

    // default to README’s dock variant
    if !glass_cls.is_null() {
        let _ = set_int_property(glass_view, "variant", 2);
    }
}

/// Must be called on the main thread (use window.run_on_main_thread).
pub unsafe fn set_variant(variant: i64) -> Result<(), String> {
    if !(0..=23).contains(&variant) {
        return Err("variant must be between 0 and 23".into());
    }

    let addr = *glass_store().lock().unwrap();
    let Some(addr) = addr else {
        return Err("glass view not initialized yet".into());
    };

    let view: id = addr as id;
    if set_int_property(view, "variant", variant) {
        Ok(())
    } else {
        Err("variant setter not supported on this system".into())
    }
}

pub fn known_variants() -> Vec<(&'static str, i64)> {
    vec![
        ("regular", 0),
        ("clear", 1),
        ("dock", 2),
        ("appIcons", 3),
        ("widgets", 4),
        ("text", 5),
        ("avplayer", 6),
        ("facetime", 7),
        ("controlCenter", 8),
        ("notificationCenter", 9),
        ("monogram", 10),
        ("bubbles", 11),
        ("identity", 12),
        ("focusBorder", 13),
        ("focusPlatter", 14),
        ("keyboard", 15),
        ("sidebar", 16),
        ("abuttedSidebar", 17),
        ("inspector", 18),
        ("control", 19),
        ("loupe", 20),
        ("slider", 21),
        ("camera", 22),
        ("cartouchePopover", 23),
    ]
}
