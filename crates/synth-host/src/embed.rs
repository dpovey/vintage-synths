//! A place in the app's window for a synth's own panel. The only part of the app that is different on each system.

pub use system::{Drawing, Panel, complain, desk, stay_behind};

type EventLoop = eframe::EventLoopBuilder<eframe::UserEvent>;

#[cfg(target_os = "macos")]
mod system {
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool, Sel};
    use objc2::{ClassType, class, ffi, msg_send, msg_send_id, sel};
    use objc2_app_kit::{NSView, NSWindow};
    use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize, ns_string};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::cell::RefCell;
    use std::collections::HashSet;
    use std::ffi::{CStr, c_char, c_void};

    /// Opens the app behind the desktop picture, without making it the active one and without an icon in the Dock. For
    /// checks: its windows also say they can be seen, as a panel would otherwise stop drawing there.
    pub fn stay_behind(l: &mut super::EventLoop) {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        l.with_activation_policy(ActivationPolicy::Accessory).with_activate_ignoring_other_apps(false);
        // That comes too late for an app in a bundle: the system has made it the active one by then, if the app that was
        // started it. So it also says so where the system looks first, in its own copy of Info.plist.
        // Safety: the dictionary is one that can be changed, and nothing else reads it yet
        unsafe {
            let bundle: *mut AnyObject = msg_send![class!(NSBundle), mainBundle];
            let info: *mut AnyObject = msg_send![bundle, infoDictionary];
            let _: () = msg_send![info, setObject: ns_string!("1"), forKey: ns_string!("LSUIElement")];
        }
        extern "C" fn seen(_: *mut AnyObject, _: Sel) -> usize { 1 << 1 }
        // just above the lowest level there is (CGWindowLevel.h)
        extern "C" fn open(window: *mut AnyObject, _: Sel, _: *mut AnyObject) {
            unsafe {
                let _: () = msg_send![window, setLevel: (i32::MIN + 2) as isize];
                let _: () = msg_send![window, orderFrontRegardless];
            }
        }
        // winit calls this even when asked not to
        extern "C" fn activate(_: *mut AnyObject, _: Sel, _: Bool) {}
        // Safety: the functions have the signatures of the methods they replace
        unsafe {
            let replace = |class: &AnyClass, name: Sel, imp| {
                let class = class as *const AnyClass as *mut ffi::objc_class;
                let types = ffi::method_getTypeEncoding(ffi::class_getInstanceMethod(class, name.as_ptr()));
                ffi::class_replaceMethod(class, name.as_ptr(), Some(imp), types);
            };
            type Method = unsafe extern "C" fn();
            replace(NSWindow::class(), sel!(occlusionState), std::mem::transmute::<extern "C" fn(*mut AnyObject, Sel) -> usize, Method>(seen));
            replace(NSWindow::class(), sel!(makeKeyAndOrderFront:), std::mem::transmute::<extern "C" fn(*mut AnyObject, Sel, *mut AnyObject), Method>(open));
            replace(class!(NSApplication), sel!(activateIgnoringOtherApps:), std::mem::transmute::<extern "C" fn(*mut AnyObject, Sel, Bool), Method>(activate));
        }
    }

    pub fn complain(_: &str) {}

    /// Not needed: the system opens a window in the middle.
    pub fn desk(_: &impl HasWindowHandle) -> Option<eframe::egui::Rect> { None }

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
        marks: RefCell<Option<Marks>>,
    }

    /// For checks: what goes into the window together with a place.
    struct Marks {
        /// Under it, so that an empty place shows one colour and not what the app drew there before.
        ground: Retained<NSView>,
        /// Just above its left corner.
        sign: Retained<NSView>,
        green: bool,
    }

    impl Panel {
        pub const API: &'static CStr = clap_sys::ext::gui::CLAP_WINDOW_API_COCOA;
        /// The synth counts in the screen's pixels, and has to be told its scale.
        pub const IN_PIXELS: bool = false;

        /// `top` is how far down the window it starts, in points.
        pub fn new(window: &impl HasWindowHandle, top: u32, room: (u32, u32)) -> Option<Self> {
            let RawWindowHandle::AppKit(h) = window.window_handle().ok()?.as_raw() else { return None };
            let view = unsafe { NSView::new(MainThreadMarker::new()?) };
            // Safety: the window is open, and this is its thread. Its view counts downwards from the top.
            unsafe {
                view.setFrameOrigin(NSPoint::new(0.0, top as f64));
                h.ns_view.cast::<NSView>().as_ref().addSubview(&view);
            }
            Some(Self { view, room, marks: RefCell::new(None) })
        }

        pub fn view(&self) -> *mut c_void {
            Retained::as_ptr(&self.view) as *mut c_void
        }

        /// Gives the panel this size, or the largest of the same shape that fits; it follows the size it gets.
        pub fn resize(&self, w: u32, h: u32) -> bool {
            let k = (self.room.0 as f64 / w as f64).min(self.room.1 as f64 / h as f64).min(1.0);
            unsafe { self.view.setFrameSize(NSSize::new((w as f64 * k).round(), (h as f64 * k).round())) };
            true
        }

        /// The system does the scaling.
        pub fn scale(&self, _: (u32, u32)) -> f64 { 1.0 }
        pub fn outdated(&self) -> bool { false }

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

        /// For `seen`, once, in the same turn of the event loop as `new`. Another colour than the panel before: then a picture with this sign is from after that
        /// one was taken out of the window.
        pub fn mark(&self, green: bool) {
            // Safety: a view's methods with their own types, on its thread
            unsafe {
                let Some(around) = self.view.superview() else { return };
                let colored = |at: NSRect, color: &AnyObject, order: isize| -> Retained<NSView> {
                    let b: Retained<NSView> = msg_send_id![msg_send_id![class!(NSBox), alloc], initWithFrame: at];
                    let _: () = msg_send![&b, setBoxType: 4usize]; // NSBoxCustom
                    let _: () = msg_send![&b, setBorderWidth: 0.0f64];
                    let _: () = msg_send![&b, setFillColor: color];
                    let _: () = msg_send![&around, addSubview: &*b, positioned: order, relativeTo: &*self.view];
                    b
                };
                let f = self.view.frame();
                let black: Retained<AnyObject> = msg_send_id![class!(NSColor), blackColor];
                let color: Retained<AnyObject> = if green { msg_send_id![class!(NSColor), greenColor] } else { msg_send_id![class!(NSColor), magentaColor] };
                let sign = NSRect { origin: NSPoint::new(0.0, f.origin.y - SIGN), size: NSSize::new(2.0 * SIGN, SIGN) };
                *self.marks.borrow_mut() = Some(Marks { ground: colored(f, &black, -1), sign: colored(sign, &color, 1), green });
            }
        }

        /// For checks: whether this panel, which has been marked, can be seen in the window, from the picture that the system has of it. None if there is no such picture.
        pub fn seen(&self) -> Option<bool> {
            let window = self.view.window()?;
            let pixels = photograph(unsafe { window.windowNumber() } as u32)?;
            // a view's rows and columns in the picture, which counts from the top
            let part = |v: &NSView| {
                let r = v.convertRect_toView(v.bounds(), None);
                let top = window.frame().size.height - r.origin.y - r.size.height;
                (top as usize..(top + r.size.height) as usize, r.size.width as usize)
            };
            let marks = self.marks.borrow();
            let Some(m) = marks.as_ref() else { return Some(false) };
            let (rows, wide) = part(&m.sign);
            let Some(p) = pixels.get((rows.start + rows.end) / 2).and_then(|r| r.chunks_exact(4).nth(wide / 2)) else { return Some(false) };
            // green is the second of the four, whichever way round the others are
            let (g, others) = (p[1] as i32, (p[0] as i32, p[2] as i32));
            let ours = if m.green { g > others.0.max(others.1) + 80 } else { g + 80 < others.0.min(others.1) };
            let (rows, wide) = part(&self.view);
            let Some(rows) = pixels.get(rows).filter(|_| ours) else { return Some(false) };
            // a panel has hundreds of colours, and an empty place one or two
            let colours: HashSet<&[u8]> = rows.iter().step_by(5).flat_map(|r| r.chunks_exact(4).take(wide).step_by(5)).collect();
            Some(colours.len() > 100)
        }
    }

    impl Drop for Panel {
        fn drop(&mut self) {
            unsafe {
                self.view.removeFromSuperview();
                if let Some(m) = self.marks.take() { m.ground.removeFromSuperview(); m.sign.removeFromSuperview() }
            }
        }
    }

    /// How high the sign of a marked place is.
    const SIGN: f64 = 4.0;

    /// The rows of a window of ours as the system shows it, at one pixel to a point, four bytes each.
    fn photograph(window: u32) -> Option<Vec<Vec<u8>>> {
        type Ref = *const c_void;
        #[link(name = "CoreGraphics", kind = "framework")]
        #[link(name = "CoreFoundation", kind = "framework")]
        unsafe extern "C" {
            fn dlsym(handle: *mut c_void, name: *const c_char) -> Ref;
            fn CGImageGetHeight(image: Ref) -> usize;
            fn CGImageGetWidth(image: Ref) -> usize;
            fn CGImageGetBytesPerRow(image: Ref) -> usize;
            fn CGImageGetBitsPerPixel(image: Ref) -> usize;
            fn CGImageGetDataProvider(image: Ref) -> Ref;
            fn CGDataProviderCopyData(provider: Ref) -> Ref;
            fn CFDataGetBytePtr(data: Ref) -> *const u8;
            fn CFDataGetLength(data: Ref) -> isize;
            fn CFRelease(what: Ref);
        }
        // Safety: the signatures are those of CGImage.h, CGDataProvider.h, CFData.h and CGWindow.h, and what is copied or created is let go of once
        unsafe {
            // looked up, because a system may come that no longer has it, and the app is to start there too. RTLD_DEFAULT is -2
            let take = dlsym(-2_isize as *mut c_void, c"CGWindowListCreateImage".as_ptr());
            if take.is_null() { return None }
            let take: unsafe extern "C" fn(NSRect, u32, u32, u32) -> Ref = std::mem::transmute(take);
            // CGRectNull, this window alone, without its shadow, at one pixel to a point
            let whole = NSRect { origin: NSPoint { x: f64::INFINITY, y: f64::INFINITY }, size: NSSize { width: 0.0, height: 0.0 } };
            let image = take(whole, 1 << 3, window, 1 | 1 << 4);
            if image.is_null() { return None }
            let (wide, tall, row, bits) = (CGImageGetWidth(image), CGImageGetHeight(image), CGImageGetBytesPerRow(image), CGImageGetBitsPerPixel(image));
            let data = CGDataProviderCopyData(CGImageGetDataProvider(image));
            CFRelease(image);
            if data.is_null() { return None }
            let all = std::slice::from_raw_parts(CFDataGetBytePtr(data), CFDataGetLength(data) as usize);
            let rows = (bits == 32 && all.len() >= row * tall).then(|| all.chunks(row).take(tall).map(|r| r[..wide * 4].to_vec()).collect());
            CFRelease(data);
            rows
        }
    }
}

#[cfg(windows)]
mod system {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::cell::Cell;
    use std::ffi::{CStr, c_void};
    use std::ptr::null_mut;
    use winapi::shared::windef::{HWND, RECT};
    use winapi::um::winuser::*;

    pub fn stay_behind(_: &mut super::EventLoop) {}

    /// The app can't start. It has no console here to say why.
    pub fn complain(why: &str) {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
        unsafe { MessageBoxW(null_mut(), wide(why).as_ptr(), wide("It can't start").as_ptr(), MB_ICONERROR) };
    }

    /// The window's screen without the taskbar, in points.
    pub fn desk(window: &impl HasWindowHandle) -> Option<eframe::egui::Rect> {
        use eframe::egui::{Rect, pos2};
        let RawWindowHandle::Win32(h) = window.window_handle().ok()?.as_raw() else { return None };
        let window = h.hwnd.get() as HWND;
        // Safety: the window is open, and the system fills in what has the size it is told
        let r = unsafe {
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
            if GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut i) == 0 { return None }
            i.rcWork
        };
        let k = pixels_to_a_point(window);
        let at = |x: i32, y: i32| pos2((x as f64 / k) as f32, (y as f64 / k) as f32);
        Some(Rect::from_min_max(at(r.left, r.top), at(r.right, r.bottom)))
    }

    /// eframe makes its own context current every time on Windows.
    pub struct Drawing;

    impl Drawing {
        pub fn current() -> Self { Self }
        pub fn resume(&self) {}
    }

    /// An empty child window, black until the synth fills it with its panel. Main thread.
    pub struct Panel {
        place: HWND,
        /// The app's window.
        window: HWND,
        /// Pixels to a point. Windows counts in pixels.
        k: f64,
        /// In points.
        top: u32,
        room: (u32, u32),
        /// What its panel was last told to scale by.
        scaled: Cell<f64>,
        /// The size the panel asked for needs another scale.
        refit: Cell<bool>,
    }

    fn pixels_to_a_point(window: HWND) -> f64 {
        unsafe { GetDpiForWindow(window).max(96) as f64 / 96.0 }
    }

    impl Panel {
        pub const API: &'static CStr = clap_sys::ext::gui::CLAP_WINDOW_API_WIN32;
        /// The synth counts in the screen's pixels, and has to be told its scale.
        pub const IN_PIXELS: bool = true;

        pub fn new(window: &impl HasWindowHandle, top: u32, room: (u32, u32)) -> Option<Self> {
            let RawWindowHandle::Win32(h) = window.window_handle().ok()?.as_raw() else { return None };
            let (window, class) = (h.hwnd.get() as HWND, "STATIC\0".encode_utf16().collect::<Vec<_>>());
            let style = WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | SS_BLACKRECT;
            let k = pixels_to_a_point(window);
            // Safety: the window is open, and this is its thread
            let place = unsafe {
                CreateWindowExW(0, class.as_ptr(), null_mut(), style, 0, (top as f64 * k).round() as i32, 0, 0, window, null_mut(), null_mut(), null_mut())
            };
            (!place.is_null()).then_some(Self { place, window, k, top, room, scaled: Cell::new(k), refit: Cell::new(false) })
        }

        pub fn view(&self) -> *mut c_void {
            self.place as *mut c_void
        }

        /// What to scale a panel of this size by: the screen's own scale, or less if it wouldn't fit.
        pub fn scale(&self, (w, h): (u32, u32)) -> f64 {
            self.scaled.set(self.fit(w as f64, h as f64));
            self.scaled.get()
        }

        fn fit(&self, w: f64, h: f64) -> f64 {
            self.k * (self.room.0 as f64 / w).min(self.room.1 as f64 / h).min(1.0)
        }

        /// In pixels. A new size of the same shape is refused if there isn't room. For another shape, as when a drawer opens, the
        /// panel is opened again if that needs another scale: to fit, or to be as large as it can.
        pub fn resize(&self, w: u32, h: u32) -> bool {
            let (now, scaled, asked) = (self.size(), self.scaled.get(), (w as f64, h as f64));
            let reshaped = now.1 > 0 && (asked.0 / asked.1 * now.1 as f64 / now.0 as f64 - 1.0).abs() > 0.02;
            // a pixel of rounding is not another scale
            self.refit.set(reshaped && (self.fit(asked.0 / scaled, asked.1 / scaled) / scaled - 1.0).abs() * asked.0.max(asked.1) > 2.0);
            if self.refit.get() { return true }
            let fits = |size: f64, room: u32| size <= (room as f64 * self.k).ceil();
            let ok = fits(asked.0, self.room.0) && fits(asked.1, self.room.1);
            if ok { unsafe { SetWindowPos(self.place, null_mut(), 0, 0, w as i32, h as i32, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE) }; }
            ok
        }

        pub fn size(&self) -> (u32, u32) {
            let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            unsafe { GetClientRect(self.place, &mut r) };
            ((r.right as f64 / self.k).round() as u32, (r.bottom as f64 / self.k).round() as u32)
        }

        pub fn show(&self, on: bool) {
            let (x, y) = (if on { 0 } else { -20000 }, (self.top as f64 * self.k).round() as i32);
            unsafe { SetWindowPos(self.place, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
        }

        pub fn mark(&self, _: bool) {}
        pub fn seen(&self) -> Option<bool> { None }

        /// The panel must be opened again: it needs another scale, or the window is on a screen that has one.
        pub fn outdated(&self) -> bool {
            self.refit.get() || pixels_to_a_point(self.window) != self.k
        }
    }

    impl Drop for Panel {
        fn drop(&mut self) {
            unsafe { DestroyWindow(self.place) };
        }
    }
}

/// Elsewhere there are no panels yet.
#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use raw_window_handle::HasWindowHandle;
    use std::ffi::{CStr, c_void};

    pub fn stay_behind(_: &mut super::EventLoop) {}
    pub fn complain(_: &str) {}
    pub fn desk(_: &impl HasWindowHandle) -> Option<eframe::egui::Rect> { None }

    pub struct Drawing;

    impl Drawing {
        pub fn current() -> Self { Self }
        pub fn resume(&self) {}
    }

    pub enum Panel {}

    impl Panel {
        pub const API: &'static CStr = clap_sys::ext::gui::CLAP_WINDOW_API_X11;
        pub const IN_PIXELS: bool = false;
        pub fn new(_: &impl HasWindowHandle, _: u32, _: (u32, u32)) -> Option<Self> { None }
        pub fn view(&self) -> *mut c_void { match *self {} }
        pub fn scale(&self, _: (u32, u32)) -> f64 { match *self {} }
        pub fn resize(&self, _: u32, _: u32) -> bool { match *self {} }
        pub fn size(&self) -> (u32, u32) { match *self {} }
        pub fn show(&self, _: bool) { match *self {} }
        pub fn outdated(&self) -> bool { match *self {} }
        pub fn mark(&self, _: bool) { match *self {} }
        pub fn seen(&self) -> Option<bool> { match *self {} }
    }
}
