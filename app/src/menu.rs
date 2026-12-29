//! The menu of every synth, by kind. The system's own: egui's would be under the synth's panel, which is a view above the app's drawing.
//! It runs an event loop of its own while it is open, but sound and MIDI have threads of their own and go on.

use crate::synths::{self, Entry};
use std::cell::Cell;
use std::rc::Rc;

pub use system::Menu;

/// What the menu and the window share. Main thread.
struct State {
    open: Cell<bool>,
    picked: Cell<Option<&'static Entry>>,
    /// Called once it has closed.
    closed: Box<dyn Fn()>,
}

impl State {
    fn new(closed: impl Fn() + 'static) -> Rc<Self> {
        Rc::new(Self { open: Cell::new(false), picked: Cell::new(None), closed: Box::new(closed) })
    }

    fn close(&self) {
        self.open.set(false);
        (self.closed)();
    }
}

/// The original it is based on, without "the".
fn original(e: &Entry) -> Option<&'static str> {
    let (_, name) = e.synth.about.split_once("based on ").or_else(|| e.synth.about.split_once(", after "))?;
    Some(name.strip_prefix("the ").unwrap_or(name))
}

/// Over the originals' names, so that nobody takes them for what the synths are.
const BASED_ON: &str = "Based on";

/// One line of it, in two columns: ours and the originals'.
struct Line {
    ours: &'static str,
    original: Option<&'static str>,
    /// None for a heading, which can't be picked.
    synth: Option<Choice>,
}

struct Choice {
    id: &'static str,
    /// Its place in `synths::grouped`, counted from 1.
    tag: usize,
}

/// The first heading is also that of the originals' column.
fn lines() -> Vec<Line> {
    let (mut lines, mut last) = (Vec::new(), None);
    for (i, e) in synths::grouped().into_iter().enumerate() {
        if last.replace(e.kind) != Some(e.kind) {
            lines.push(Line { ours: e.kind.name(), original: lines.is_empty().then_some(BASED_ON), synth: None });
        }
        lines.push(Line { ours: e.synth.name, original: original(e), synth: Some(Choice { id: e.id, tag: i + 1 }) });
    }
    lines
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject};
    use objc2::{ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability, sel};
    use objc2_app_kit::*;
    use objc2_foundation::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::cell::RefCell;

    struct Inside {
        state: Rc<State>,
        menu: RefCell<Option<Retained<NSMenu>>>,
        /// The view it opens over, and where in it.
        place: RefCell<Option<(Retained<NSView>, NSPoint)>>,
    }

    declare_class!(
        struct Target;

        unsafe impl ClassType for Target {
            type Super = NSObject;
            type Mutability = mutability::MainThreadOnly;
            const NAME: &'static str = "VintageSynthsMenuTarget";
        }

        impl DeclaredClass for Target {
            type Ivars = Inside;
        }

        unsafe impl Target {
            #[method(pick:)]
            fn pick(&self, item: &NSMenuItem) {
                let i = unsafe { item.tag() } as usize;
                self.ivars().state.picked.set(synths::grouped().get(i.wrapping_sub(1)).copied());
            }

            /// Returns when the menu has closed.
            #[method(show)]
            fn show(&self) {
                let menu = self.ivars().menu.borrow().clone();
                let place = self.ivars().place.borrow_mut().take();
                if let (Some(menu), Some((view, at))) = (menu, place) {
                    unsafe { menu.popUpMenuPositioningItem_atLocation_inView(None, at, Some(&view)) };
                }
                self.ivars().state.close();
            }
        }
    );

    pub struct Menu {
        target: Retained<Target>,
    }

    impl Menu {
        /// Main thread. `closed` is called each time it has closed.
        pub fn new(closed: impl Fn() + 'static) -> Self {
            let mtm = MainThreadMarker::new().expect("the window's thread");
            let inside = Inside { state: State::new(closed), menu: RefCell::new(None), place: RefCell::new(None) };
            Self { target: unsafe { msg_send_id![super(mtm.alloc::<Target>().set_ivars(inside)), init] } }
        }

        fn state(&self) -> &State {
            &self.target.ivars().state
        }

        /// Its top left corner goes to `at`, in points from the window's own; if there is no room, the system moves it. It
        /// opens as soon as the window has done with the event it is handling, so that the window goes on drawing under it.
        pub fn open(&self, window: &impl HasWindowHandle, at: (f32, f32), on: Option<&str>) {
            let Ok(RawWindowHandle::AppKit(h)) = window.window_handle().map(|h| h.as_raw()) else { return };
            if self.is_open() { return }
            // Safety: the window is open, and this is its thread. Its view counts downwards from the top.
            let Some(view) = (unsafe { Retained::retain(h.ns_view.as_ptr().cast::<NSView>()) }) else { return };
            self.state().open.set(true);
            *self.target.ivars().menu.borrow_mut() = Some(self.make(on));
            *self.target.ivars().place.borrow_mut() = Some((view, NSPoint::new(at.0 as f64, at.1 as f64)));
            let nothing: Option<&AnyObject> = None;
            let _: () = unsafe { msg_send![&self.target, performSelector: sel!(show), withObject: nothing, afterDelay: 0.0f64] };
        }

        pub fn is_open(&self) -> bool {
            self.state().open.get()
        }

        /// What was picked, once.
        pub fn picked(&self) -> Option<&'static Entry> {
            if self.is_open() { None } else { self.state().picked.take() }
        }

        /// For checks: picks a synth by its line in the menu, without showing it.
        pub fn rehearse(&self, e: &Entry, on: Option<&str>) {
            let menu = self.make(on);
            unsafe {
                let tag = synths::grouped().iter().position(|g| g.id == e.id).map_or(-1, |i| i as isize + 1);
                let i = menu.indexOfItemWithTag(tag);
                if i >= 0 { menu.performActionForItemAtIndex(i) }
            }
        }

        fn make(&self, on: Option<&str>) -> Retained<NSMenu> {
            let mtm = MainThreadMarker::from(&*self.target);
            let menu = NSMenu::new(mtm);
            unsafe {
                menu.setAutoenablesItems(false);
                let font = menu.font().unwrap_or_else(|| NSFont::menuFontOfSize(0.0));
                // the originals' names in a column of their own, right of the longest of ours
                let columns = NSMutableParagraphStyle::new();
                let wide = |s: &str| NSString::from_str(s).sizeWithAttributes(Some(&with(&[(NSFontAttributeName, &font)]))).width;
                let left = synths::ALL.iter().map(|e| wide(e.synth.name)).fold(0.0, f64::max).ceil() + 16.0;
                let stop = NSTextTab::initWithTextAlignment_location_options(NSTextTab::alloc(), NSTextAlignment::Natural, left, &NSDictionary::new());
                columns.setTabStops(Some(&NSArray::from_vec(vec![stop])));
                let text = |line: &Line, font: &NSFont, ours: Option<&NSColor>| {
                    let part = |s: &str, color: Option<&NSColor>| {
                        let mut look: Vec<(&NSAttributedStringKey, &AnyObject)> = vec![(NSFontAttributeName, font), (NSParagraphStyleAttributeName, &columns)];
                        if let Some(c) = color { look.push((NSForegroundColorAttributeName, c)) }
                        let look = with(&look);
                        NSAttributedString::initWithString_attributes(NSAttributedString::alloc(), &NSString::from_str(s), Some(&look))
                    };
                    let mut text = NSMutableAttributedString::from_attributed_nsstring(&part(line.ours, ours));
                    if let Some(o) = line.original { text.appendAttributedString(&part(&format!("\t{o}"), Some(&NSColor::secondaryLabelColor()))) }
                    text
                };
                for line in lines() {
                    let item = match &line.synth {
                        None => {
                            // since macOS 14; it also says to VoiceOver what it is
                            let known = NSMenuItem::class().metaclass().responds_to(sel!(sectionHeaderWithTitle:));
                            let item = if known { NSMenuItem::sectionHeaderWithTitle(&NSString::from_str(line.ours), mtm) } else { NSMenuItem::new(mtm) };
                            item.setAttributedTitle(Some(&text(&line, &NSFont::boldSystemFontOfSize(11.0), Some(&NSColor::secondaryLabelColor()))));
                            item.setEnabled(false);
                            item
                        }
                        Some(synth) => {
                            let item = NSMenuItem::new(mtm);
                            item.setAttributedTitle(Some(&text(&line, &font, None)));
                            item.setTag(synth.tag as isize);
                            item.setTarget(Some(&self.target));
                            item.setAction(Some(sel!(pick:)));
                            if on == Some(synth.id) { item.setState(NSControlStateValueOn) }
                            item
                        }
                    };
                    menu.addItem(&item);
                }
            }
            menu
        }
    }

    impl Drop for Menu {
        /// The window is closing.
        fn drop(&mut self) {
            if let Some(m) = &*self.target.ivars().menu.borrow() && self.is_open() { unsafe { m.cancelTracking() } }
        }
    }

    fn with(attributes: &[(&NSAttributedStringKey, &AnyObject)]) -> Retained<NSDictionary<NSAttributedStringKey, AnyObject>> {
        let (keys, values): (Vec<_>, Vec<_>) = attributes.iter().map(|(k, v)| (*k, unsafe { Retained::retain((*v as *const AnyObject).cast_mut()) }.expect("not null"))).unzip();
        NSDictionary::from_vec(&keys, values)
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::cell::RefCell;
    use std::ptr::{null, null_mut};
    use winapi::shared::basetsd::UINT_PTR;
    use winapi::shared::minwindef::{DWORD, UINT};
    use winapi::shared::windef::{HWND, POINT};
    use winapi::um::winuser::*;

    /// Unlike any that winit gives a window.
    const TIMER: UINT_PTR = 0x5653;

    thread_local! {
        /// What the timer is to show: it is given no more than the window. The place is in pixels.
        static NEXT: RefCell<Option<(Rc<State>, POINT, Option<String>)>> = const { RefCell::new(None) };
    }

    pub struct Menu {
        state: Rc<State>,
    }

    impl Menu {
        /// Main thread. `closed` is called each time it has closed.
        pub fn new(closed: impl Fn() + 'static) -> Self {
            Self { state: State::new(closed) }
        }

        /// Its top left corner goes to `at`, in points from the window's own; if there is no room, the system moves it. It
        /// opens as soon as the window has done with the event it is handling. The app's own drawing stands still under it.
        pub fn open(&self, window: &impl HasWindowHandle, at: (f32, f32), on: Option<&str>) {
            let Ok(RawWindowHandle::Win32(h)) = window.window_handle().map(|h| h.as_raw()) else { return };
            if self.is_open() { return }
            let window = h.hwnd.get() as HWND;
            // Safety: the window is open, and this is its thread
            unsafe {
                let k = GetDpiForWindow(window).max(96) as f32 / 96.0;
                let at = POINT { x: (at.0 * k).round() as i32, y: (at.1 * k).round() as i32 };
                NEXT.set(Some((self.state.clone(), at, on.map(Into::into))));
                self.state.open.set(SetTimer(window, TIMER, 0, Some(show)) != 0);
            }
        }

        pub fn is_open(&self) -> bool {
            self.state.open.get()
        }

        /// What was picked, once.
        pub fn picked(&self) -> Option<&'static Entry> {
            if self.is_open() { None } else { self.state.picked.take() }
        }

        /// For checks: picks a synth without showing the menu.
        pub fn rehearse(&self, e: &Entry, _: Option<&str>) {
            self.state.picked.set(synths::find(e.id));
        }
    }

    unsafe extern "system" fn show(window: HWND, _: UINT, timer: UINT_PTR, _: DWORD) {
        unsafe { KillTimer(window, timer) };
        let Some((state, mut at, on)) = NEXT.take() else { return };
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
        unsafe {
            let menu = CreatePopupMenu();
            for line in lines() {
                // after a tab comes the column that other menus have their shortcuts in
                let text = wide(&line.original.map_or(line.ours.to_string(), |o| format!("{}\t{o}", line.ours)));
                match line.synth {
                    None => {
                        if GetMenuItemCount(menu) > 0 { AppendMenuW(menu, MF_SEPARATOR, 0, null()); }
                        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, text.as_ptr());
                    }
                    Some(synth) => {
                        let mark = if on.as_deref() == Some(synth.id) { MF_CHECKED } else { 0 };
                        AppendMenuW(menu, MF_STRING | mark, synth.tag, text.as_ptr());
                    }
                }
            }
            ClientToScreen(window, &mut at);
            // returns when it has closed; 0 if nothing was picked
            let tag = TrackPopupMenuEx(menu, TPM_RETURNCMD | TPM_NONOTIFY, at.x, at.y, window, null_mut());
            DestroyMenu(menu);
            state.picked.set(synths::grouped().get((tag as usize).wrapping_sub(1)).copied());
        }
        state.close();
    }
}

/// Elsewhere there are no panels yet, so nothing to change from.
#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use super::*;
    use raw_window_handle::HasWindowHandle;

    pub struct Menu {
        state: Rc<State>,
    }

    impl Menu {
        pub fn new(closed: impl Fn() + 'static) -> Self { Self { state: State::new(closed) } }
        pub fn open(&self, _: &impl HasWindowHandle, _: (f32, f32), _: Option<&str>) { let _ = lines(); }
        pub fn is_open(&self) -> bool { false }
        pub fn picked(&self) -> Option<&'static Entry> { self.state.picked.take() }
        pub fn rehearse(&self, e: &Entry, _: Option<&str>) { self.state.picked.set(synths::find(e.id)); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_synth_is_under_the_heading_of_its_kind_once() {
        let (mut heading, mut headings, mut seen) = ("", Vec::new(), Vec::new());
        for line in lines() {
            let Some(synth) = line.synth else {
                heading = line.ours;
                headings.push(heading);
                continue;
            };
            let e = synths::grouped()[synth.tag - 1];
            assert_eq!((e.id, e.synth.name, e.kind.name()), (synth.id, line.ours, heading));
            seen.push(e.id);
        }
        let once = headings.len();
        headings.sort();
        headings.dedup();
        assert_eq!(headings.len(), once, "a heading comes twice");
        seen.sort();
        let mut all: Vec<_> = synths::ALL.iter().map(|e| e.id).collect();
        all.sort();
        assert_eq!(seen, all);
    }

    /// The Mac's menu and Windows' are both made of these lines.
    #[test]
    fn the_originals_are_under_a_heading_that_says_based_on() {
        let lines = lines();
        assert!(lines.iter().any(|l| l.synth.is_some() && l.original.is_some()));
        assert!(lines[0].synth.is_none() && lines[0].original == Some("Based on"), "it isn't at the top, or can be picked");
        assert_eq!(lines.iter().filter(|l| l.synth.is_none() && l.original.is_some()).count(), 1, "once is enough");
    }

    #[test]
    fn what_each_is_based_on_is_read_from_its_description() {
        let of = |id| original(synths::find(id).unwrap());
        assert_eq!((of("monom70"), of("polys78"), of("drumob80"), of("druml82")), (Some("Minimoog Model D"), Some("Prophet-5"), Some("Oberheim DMX"), Some("LinnDrum")));
        // built from the others' parts
        assert_eq!(synths::ALL.iter().filter(|e| original(e).is_none()).map(|e| e.id).collect::<Vec<_>>(), ["frankensynth26"]);
    }
}
