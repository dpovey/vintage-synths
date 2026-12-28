//! Patch (vintage-synths): what stands in for the editor on a computer whose graphics can't show it. baseview and egui-baseview
//! panic there, which would end the host.

use nih_plug::prelude::ParentWindowHandle;

pub use system::{or_message, Message};

#[cfg(target_os = "windows")]
mod system {
    use super::ParentWindowHandle;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::ptr::null_mut;
    use winapi::shared::windef::{HFONT, HWND};
    use winapi::um::wingdi::{CreateFontW, DeleteObject, wglDeleteContext, wglGetCurrentContext, wglGetCurrentDC, wglMakeCurrent};
    use winapi::um::winuser::*;

    const TEXT: &str = "\n\n\nThis panel can't be shown. The usual cause is graphics without OpenGL 3.2, which it needs.\n\n\
        The sound still works, and the host's own list of controls still changes it.";

    /// Runs `open`, which puts the editor's window in `parent`. If it panics, takes away what it left there and puts up a message.
    pub fn or_message<T>(
        parent: ParentWindowHandle,
        size: (u32, u32),
        scale: Option<f32>,
        open: impl FnOnce() -> T,
    ) -> Result<T, Message> {
        let before = children(parent);
        let (dc, context) = unsafe { (wglGetCurrentDC(), wglGetCurrentContext()) };
        // Unwind safety: the closure owns what it uses, apart from locks that aren't held while it opens the window
        catch_unwind(AssertUnwindSafe(open)).map_err(|_| {
            nih_plug::nih_error!("The editor could not open; this computer may not have OpenGL 3.2");
            unsafe {
                // baseview can panic with its new context still current
                let left = wglGetCurrentContext();
                if left != context {
                    wglMakeCurrent(dc, context);
                    wglDeleteContext(left);
                }
            }
            remove_new_children(parent, &before);
            Message::new(parent, size, scale)
        })
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    fn hwnd(parent: ParentWindowHandle) -> HWND {
        match parent {
            ParentWindowHandle::Win32Hwnd(h) => h as HWND,
            _ => null_mut(),
        }
    }

    fn children(parent: ParentWindowHandle) -> Vec<HWND> {
        let mut all = Vec::new();
        let mut next = match hwnd(parent) {
            p if p.is_null() => p,
            p => unsafe { GetWindow(p, GW_CHILD) },
        };
        while !next.is_null() && !all.contains(&next) {
            all.push(next);
            next = unsafe { GetWindow(next, GW_HWNDNEXT) };
        }
        all
    }

    fn remove_new_children(parent: ParentWindowHandle, before: &[HWND]) {
        for child in children(parent) {
            if !before.contains(&child) {
                unsafe { DestroyWindow(child) };
            }
        }
    }

    /// A plain window with a text, in the editor's place until it is dropped.
    pub struct Message {
        window: HWND,
        font: HFONT,
    }

    impl Message {
        fn new(parent: ParentWindowHandle, size: (u32, u32), scale: Option<f32>) -> Self {
            let parent = hwnd(parent);
            unsafe {
                let scale = scale.unwrap_or_else(|| GetDpiForWindow(parent).max(96) as f32 / 96.0);
                let px = |points: u32| (points as f32 * scale).round() as i32;
                let window = CreateWindowExW(
                    0,
                    wide("STATIC").as_ptr(),
                    wide(TEXT).as_ptr(),
                    WS_CHILD | WS_VISIBLE | SS_CENTER | SS_NOPREFIX,
                    0,
                    0,
                    px(size.0),
                    px(size.1),
                    parent,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                );
                let font = CreateFontW(-px(16), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr());
                SendMessageW(window, WM_SETFONT, font as usize, 1);
                Self { window, font }
            }
        }
    }

    impl Drop for Message {
        fn drop(&mut self) {
            unsafe {
                DestroyWindow(self.window);
                DeleteObject(self.font as _);
            }
        }
    }
}

/// Elsewhere a panic goes on as before: on a Mac baseview leaves a view behind that would crash the host later.
#[cfg(not(target_os = "windows"))]
mod system {
    use super::ParentWindowHandle;

    pub enum Message {}

    pub fn or_message<T>(
        _: ParentWindowHandle,
        _: (u32, u32),
        _: Option<f32>,
        open: impl FnOnce() -> T,
    ) -> Result<T, Message> {
        Ok(open())
    }
}
