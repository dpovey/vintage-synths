//! A place in the app's window for a synth's own panel. The only part of the app that is different on each system.

pub use system::{Drawing, Panel, stay_behind};

type EventLoop = eframe::EventLoopBuilder<eframe::UserEvent>;

#[cfg(target_os = "macos")]
mod system {
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Sel};
    use objc2::{ClassType, class, ffi, msg_send, msg_send_id, sel};
    use objc2_app_kit::{NSView, NSWindow};
    use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::{CStr, c_void};

    /// Opens the app without making it the active one, and without an icon in the Dock. For checks: its windows also say
    /// they can be seen when they can't, behind a locked screen, where a panel would otherwise stop drawing.
    pub fn stay_behind(l: &mut super::EventLoop) {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        l.with_activation_policy(ActivationPolicy::Accessory).with_activate_ignoring_other_apps(false);
        extern "C" fn seen(_: *mut AnyObject, _: Sel) -> usize { 1 << 1 }
        let (class, name) = (NSWindow::class() as *const AnyClass as *mut ffi::objc_class, sel!(occlusionState).as_ptr());
        // Safety: `seen` has the method's own signature
        unsafe {
            let types = ffi::method_getTypeEncoding(ffi::class_getInstanceMethod(class, name));
            let imp = std::mem::transmute::<extern "C" fn(*mut AnyObject, Sel) -> usize, unsafe extern "C" fn()>(seen);
            ffi::class_replaceMethod(class, name, Some(imp), types);
        }
    }

    /// Our window's own drawing context. A panel makes its own the current one as it opens, draws and closes, and eframe
    /// doesn't notice (glutin asks our context which view it has, not whether it is current).
    pub struct Drawing(Option<Retained<AnyObject>>);

    impl Drawing {
        /// While it is current, as when eframe makes the app.
        pub fn current() -> Self {
            Self(unsafe { msg_send_id![class!(NSOpenGLContext), currentContext] })
        }
        /// Before eframe draws, and whenever a panel may have come in between.
        pub fn resume(&self) {
            if let Some(c) = &self.0 { unsafe { msg_send![c, makeCurrentContext] } }
        }
    }

    /// An empty view inside the window's own, which the synth fills with its panel. Main thread.
    pub struct Panel {
        view: Retained<NSView>,
        /// The largest panel the screen has room for.
        room: (u32, u32),
    }

    impl Panel {
        pub const API: &'static CStr = clap_sys::ext::gui::CLAP_WINDOW_API_COCOA;

        /// `top` is how far down the window it starts, in points.
        pub fn new(window: &impl HasWindowHandle, top: u32, room: (u32, u32)) -> Option<Self> {
            let RawWindowHandle::AppKit(h) = window.window_handle().ok()?.as_raw() else { return None };
            let view = unsafe { NSView::new(MainThreadMarker::new()?) };
            // Safety: the window is open, and this is its thread. Its view counts downwards from the top.
            unsafe {
                view.setFrameOrigin(NSPoint::new(0.0, top as f64));
                h.ns_view.cast::<NSView>().as_ref().addSubview(&view);
            }
            Some(Self { view, room })
        }

        pub fn view(&self) -> *mut c_void {
            Retained::as_ptr(&self.view) as *mut c_void
        }

        /// Gives the panel this size, or the largest of the same shape that fits; it follows the size it gets.
        pub fn resize(&self, w: u32, h: u32) {
            let k = (self.room.0 as f64 / w as f64).min(self.room.1 as f64 / h as f64).min(1.0);
            unsafe { self.view.setFrameSize(NSSize::new((w as f64 * k).round(), (h as f64 * k).round())) };
        }

        pub fn size(&self) -> (u32, u32) {
            let s = self.view.frame().size;
            (s.width as u32, s.height as u32)
        }

        /// Out of sight it stays "visible" to the synth, which goes on taking in hardware moves so that they are saved.
        pub fn show(&self, on: bool) {
            let f: NSRect = self.view.frame();
            let x = if on { 0.0 } else { -20000.0 };
            if f.origin.x != x { unsafe { self.view.setFrameOrigin(NSPoint::new(x, f.origin.y)) } }
        }
    }

    impl Drop for Panel {
        fn drop(&mut self) {
            unsafe { self.view.removeFromSuperview() };
        }
    }
}

/// Windows needs a child window here (`CreateWindowExW`, `SetWindowPos`) and `CLAP_WINDOW_API_WIN32`.
#[cfg(not(target_os = "macos"))]
mod system {
    use raw_window_handle::HasWindowHandle;
    use std::ffi::{CStr, c_void};

    pub struct Panel;

    pub fn stay_behind(_: &mut super::EventLoop) {}

    /// eframe makes its own context current every time on Windows.
    pub struct Drawing;

    impl Drawing {
        pub fn current() -> Self { Self }
        pub fn resume(&self) {}
    }

    impl Panel {
        pub const API: &'static CStr = clap_sys::ext::gui::CLAP_WINDOW_API_WIN32;
        pub fn new(_: &impl HasWindowHandle, _: u32, _: (u32, u32)) -> Option<Self> { None }
        pub fn view(&self) -> *mut c_void { std::ptr::null_mut() }
        pub fn resize(&self, _: u32, _: u32) {}
        pub fn size(&self) -> (u32, u32) { (0, 0) }
        pub fn show(&self, _: bool) {}
    }
}
