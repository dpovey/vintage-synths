//! How much room the screen has for a panel.

use super::MIN_SCALE;

/// What a host puts around a plug-in's panel: the window's title bar and a row or two of its own controls.
const HOST: f32 = 80.0;

/// The scale for a panel this tall in design points: `scale`, or what fits a screen with this many points of height.
pub fn fit(scale: f32, tall: f32, screen: Option<f32>) -> f32 {
    screen.map_or(scale, |s| scale.min(((s - HOST) / tall).max(MIN_SCALE)))
}

/// Points between the menu bar and the Dock on the screen with the window that has the keyboard; `None` where that isn't known.
/// Main thread.
#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)] // objc's macros
pub fn height() -> Option<f32> {
    use objc::{class, msg_send, runtime::Object, sel, sel_impl};
    #[repr(C)]
    struct Frame([f64; 4]);
    unsafe impl objc::Encode for Frame {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGRect={CGPoint=dd}{CGSize=dd}}") }
        }
    }
    let frame: Frame = unsafe {
        let screen: *mut Object = msg_send![class!(NSScreen), mainScreen];
        if screen.is_null() {
            return None;
        }
        msg_send![screen, visibleFrame]
    };
    Some(frame.0[3] as f32)
}

#[cfg(not(target_os = "macos"))]
pub fn height() -> Option<f32> {
    None
}

#[test]
fn a_drawer_is_no_taller_than_the_screen_has_room_for() {
    assert_eq!(fit(1.0, 862.0, Some(1300.0)), 1.0);
    assert_eq!(fit(1.0, 862.0, None), 1.0);
    let small = fit(1.0, 862.0, Some(840.0));
    assert!((small * 862.0 + HOST - 840.0).abs() < 0.01 && small < 1.0);
    assert_eq!(fit(1.5, 862.0, Some(300.0)), MIN_SCALE);
}
