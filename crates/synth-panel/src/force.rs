//! How hard a finger presses a trackpad that can tell.

/// 0..1, or none if the last thing the window heard was not about that: a mouse, an older trackpad, or a host that keeps it to itself. The
/// event is only looked at, where the window system already has it; nothing is hooked into the host. Main thread.
#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)] // objc's macros
pub fn now() -> Option<f32> {
    use objc::{class, msg_send, runtime::Object, sel, sel_impl};
    /// `NSEventTypePressure`, the only kind that may be asked for a stage.
    const PRESSURE: u64 = 34;
    let (stage, pressure): (i64, f32) = unsafe {
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let event: *mut Object = msg_send![app, currentEvent];
        if event.is_null() { return None }
        let kind: u64 = msg_send![event, type];
        if kind != PRESSURE { return None }
        (msg_send![event, stage], msg_send![event, pressure])
    };
    Some(through(stage, pressure))
}
#[cfg(not(target_os = "macos"))]
pub fn now() -> Option<f32> {
    None
}

/// A click is the first stage and a deep press the second, and each goes from 0 to 1: together they are one way down.
fn through(stage: i64, pressure: f32) -> f32 {
    let p = pressure.clamp(0.0, 1.0);
    match stage { ..=0 => 0.0, 1 => 0.6 * p, _ => 0.6 + 0.4 * p }
}

#[test]
fn both_stages_are_one_way_down() {
    let all = [through(0, 0.9), through(1, 0.0), through(1, 0.5), through(1, 1.0), through(2, 0.0), through(2, 1.0)];
    assert!(all.is_sorted() && all[0] == 0.0 && all[5] == 1.0, "{all:?}");
}
