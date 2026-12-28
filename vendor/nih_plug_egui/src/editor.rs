//! An [`Editor`] implementation for egui.

use crate::egui::Vec2;
use crate::egui::ViewportCommand;
use crate::fallback;
use crate::EguiState;
use baseview::gl::GlConfig;
use baseview::PhySize;
use baseview::{Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use crossbeam::atomic::AtomicCell;
use egui_baseview::egui::Context;
use egui_baseview::EguiWindow;
use nih_plug::prelude::{Editor, GuiContext, ParamSetter, ParentWindowHandle};
use parking_lot::RwLock;
use raw_window_handle::{HasRawWindowHandle, RawWindowHandle};
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// An [`Editor`] implementation that calls an egui draw loop.
pub(crate) struct EguiEditor<T> {
    pub(crate) egui_state: Arc<EguiState>,
    /// The plugin's state. This is kept in between editor openenings.
    pub(crate) user_state: Arc<RwLock<T>>,

    /// The user's build function. Applied once at the start of the application.
    pub(crate) build: Arc<dyn Fn(&Context, &mut T) + 'static + Send + Sync>,
    /// The user's update function.
    pub(crate) update: Arc<dyn Fn(&Context, &ParamSetter, &mut T) + 'static + Send + Sync>,

    /// The scaling factor reported by the host, if any. On macOS this will never be set and we
    /// should use the system scaling factor instead.
    pub(crate) scaling_factor: AtomicCell<Option<f32>>,
}

/// This version of `baseview` uses a different version of `raw_window_handle than NIH-plug, so we
/// need to adapt it ourselves.
struct ParentWindowHandleAdapter(nih_plug::editor::ParentWindowHandle);

unsafe impl HasRawWindowHandle for ParentWindowHandleAdapter {
    fn raw_window_handle(&self) -> RawWindowHandle {
        match self.0 {
            ParentWindowHandle::X11Window(window) => {
                let mut handle = raw_window_handle::XcbWindowHandle::empty();
                handle.window = window;
                RawWindowHandle::Xcb(handle)
            }
            ParentWindowHandle::AppKitNsView(ns_view) => {
                let mut handle = raw_window_handle::AppKitWindowHandle::empty();
                handle.ns_view = ns_view;
                RawWindowHandle::AppKit(handle)
            }
            ParentWindowHandle::Win32Hwnd(hwnd) => {
                let mut handle = raw_window_handle::Win32WindowHandle::empty();
                handle.hwnd = hwnd;
                RawWindowHandle::Win32(handle)
            }
        }
    }
}

impl<T> Editor for EguiEditor<T>
where
    T: 'static + Send + Sync,
{
    fn spawn(
        &self,
        parent: ParentWindowHandle,
        context: Arc<dyn GuiContext>,
    ) -> Box<dyn std::any::Any + Send> {
        let build = self.build.clone();
        let update = self.update.clone();
        let state = self.user_state.clone();
        let egui_state = self.egui_state.clone();

        let (unscaled_width, unscaled_height) = self.egui_state.size();
        // Patch (native-ui runplan): the parent view, to skip work while its window can't be seen. AUv2 hosts
        // (through clap-wrapper) never call CLAP hide, so this is the only way to know.
        let parent_view = match parent {
            ParentWindowHandle::AppKitNsView(v) => v as usize,
            _ => 0,
        };
        let visible_state = self.egui_state.clone();
        let scaling_factor = self.scaling_factor.load();
        // Patch (vintage-synths): without OpenGL 3.2 opening the window panics, which would end the host
        let open = || EguiWindow::open_parented(
            &ParentWindowHandleAdapter(parent),
            WindowOpenOptions {
                title: String::from("egui window"),
                // Baseview should be doing the DPI scaling for us
                size: Size::new(unscaled_width as f64, unscaled_height as f64),
                // NOTE: For some reason passing 1.0 here causes the UI to be scaled on macOS but
                //       not the mouse events.
                scale: scaling_factor
                    .map(|factor| WindowScalePolicy::ScaleFactor(factor as f64))
                    .unwrap_or(WindowScalePolicy::SystemScaleFactor),

                #[cfg(feature = "opengl")]
                gl_config: Some(GlConfig {
                    version: (3, 2),
                    red_bits: 8,
                    blue_bits: 8,
                    green_bits: 8,
                    alpha_bits: 8,
                    depth_bits: 24,
                    stencil_bits: 8,
                    samples: None,
                    srgb: true,
                    double_buffer: true,
                    vsync: true,
                    ..Default::default()
                }),
            },
            Default::default(),
            state,
            move |egui_ctx, _queue, state| build(egui_ctx, &mut state.write()),
            move |egui_ctx, queue, state| {
                let setter = ParamSetter::new(context.as_ref());

                // Patch (native-ui runplan): clear to the panel colour, so a frame drawn into a surface that has
                // just grown (egui laid it out for the old size) shows no black strip.
                queue.bg_color(egui_ctx.style().visuals.panel_fill.into());

                // If the window was requested to resize
                if let Some(mut new_size) = egui_state.requested_size.swap(None) {
                    // Ask the plugin host to resize to self.size(). Patch: store the size first; upstream cleared
                    // the request before asking, so self.size() told the host the old size (it worked only by
                    // re-asking every frame of a drag, a frame late).
                    let old_size = egui_state.size();
                    egui_state.size.store(new_size);
                    let ok = context.request_resize();
                    if !ok {
                        egui_state.size.store(old_size);
                    } else {
                        // Patch: the host may give the view another size than asked; follow what it gave.
                        if let Some(got) = view_size(parent_view) {
                            new_size = got;
                        }
                        // Resize the content of egui window. Patch (native-ui runplan): PhySize is physical
                        // pixels; upstream passed the logical size, which drew the content at half size on Retina.
                        let ppp = egui_ctx.pixels_per_point();
                        queue.resize(PhySize::new(
                            (new_size.0 as f32 * ppp).round() as u32,
                            (new_size.1 as f32 * ppp).round() as u32,
                        ));
                        resize_surface_now(parent_view, new_size);
                        egui_ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                            new_size.0 as f32,
                            new_size.1 as f32,
                        )));

                        // Update the state
                        egui_state.size.store(new_size);
                    }
                } else if let Some(got) = view_size(parent_view) {
                    // Patch: the host resized the view itself (or constrained an earlier request): follow it, so
                    // the drawing surface always matches the view.
                    if got != egui_state.size() && got.0 >= 16 && got.1 >= 16 {
                        let ppp = egui_ctx.pixels_per_point();
                        queue.resize(PhySize::new(
                            (got.0 as f32 * ppp).round() as u32,
                            (got.1 as f32 * ppp).round() as u32,
                        ));
                        resize_surface_now(parent_view, got);
                        egui_ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(got.0 as f32, got.1 as f32)));
                        egui_state.size.store(got);
                    }
                }

                // For now, just always redraw. Most plugin GUIs have meters, and those almost always
                // need a redraw. Later we can try to be a bit more sophisticated about this. Without
                // this we would also have a blank GUI when it gets first opened because most DAWs open
                // their GUI while the window is still unmapped.
                // Patch (native-ui runplan): nothing to draw while the window is hidden or fully covered.
                let visible = view_visible(parent_view);
                visible_state.visible.store(visible, Ordering::Release);
                if !visible {
                    return;
                }
                // Patch (native-ui runplan): the editor requests a repaint when it draws (Rsup's draws at most 30
                // times a second, when something visible changed); upstream requested one every frame.
                (update)(egui_ctx, &setter, &mut state.write());
            },
        );

        let window = fallback::or_message(parent, (unscaled_width, unscaled_height), scaling_factor, open);

        self.egui_state.open.store(true, Ordering::Release);
        Box::new(EguiEditorHandle {
            egui_state: self.egui_state.clone(),
            window,
        })
    }

    /// Size of the editor window
    fn size(&self) -> (u32, u32) {
        let new_size = self.egui_state.requested_size.load();
        // This method will be used to ask the host for new size.
        // If the editor is currently being resized and new size hasn't been consumed and set yet, return new requested size.
        if let Some(new_size) = new_size {
            new_size
        } else {
            self.egui_state.size()
        }
    }

    fn set_scale_factor(&self, factor: f32) -> bool {
        // If the editor is currently open then the host must not change the current HiDPI scale as
        // we don't have a way to handle that. Ableton Live does this.
        if self.egui_state.is_open() {
            return false;
        }

        self.scaling_factor.store(Some(factor));
        true
    }

    fn param_value_changed(&self, _id: &str, _normalized_value: f32) {
        // As mentioned above, for now we'll always force a redraw to allow meter widgets to work
        // correctly. In the future we can use an `Arc<AtomicBool>` and only force a redraw when
        // that boolean is set.
    }

    fn param_modulation_changed(&self, _id: &str, _modulation_offset: f32) {}

    fn param_values_changed(&self) {
        // Same
    }
}

/// The window handle used for [`EguiEditor`].
struct EguiEditorHandle {
    egui_state: Arc<EguiState>,
    window: Result<WindowHandle, fallback::Message>,
}

/// The window handle enum stored within 'WindowHandle' contains raw pointers. Is there a way around
/// having this requirement?
unsafe impl Send for EguiEditorHandle {}

impl Drop for EguiEditorHandle {
    fn drop(&mut self) {
        self.egui_state.open.store(false, Ordering::Release);
        self.egui_state.visible.store(false, Ordering::Release);
        // XXX: This should automatically happen when the handle gets dropped, but apparently not
        if let Ok(window) = &mut self.window {
            window.close();
        }
    }
}

/// Whether the view's window is on screen and not fully covered (macOS); always true elsewhere. Main thread.
#[cfg(target_os = "macos")]
fn view_visible(view: usize) -> bool {
    use objc::runtime::Object;
    use objc::{msg_send, sel, sel_impl};
    if view == 0 {
        return true;
    }
    unsafe {
        let view = view as *mut Object;
        let hidden: bool = msg_send![view, isHiddenOrHasHiddenAncestor];
        let window: *mut Object = msg_send![view, window];
        if hidden || window.is_null() {
            return false;
        }
        // NSWindowOcclusionStateVisible = 1 << 1
        let occlusion: usize = msg_send![window, occlusionState];
        occlusion & 2 != 0
    }
}

#[cfg(not(target_os = "macos"))]
fn view_visible(_view: usize) -> bool {
    true
}

/// Patch (native-ui runplan): resize baseview's view and its OpenGL view now and update the GL context, before
/// this frame renders. Otherwise baseview resizes them after the frame is laid out, the frame renders into the
/// stale drawable. baseview's own resize later in the frame then finds the size already set. (One black frame,
/// about 5-10 ms, can still show in the grown part of the window: the window server resizes an NSOpenGLView's
/// surface asynchronously. Clearing and presenting the new surface here did not remove it.)
#[cfg(target_os = "macos")]
fn resize_surface_now(view: usize, size: (u32, u32)) {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Size {
        w: f64,
        h: f64,
    }
    unsafe impl objc::Encode for Size {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGSize=dd}") }
        }
    }
    if view == 0 {
        return;
    }
    let sz = Size { w: size.0 as f64, h: size.1 as f64 };
    unsafe {
        let gl_class = class!(NSOpenGLView);
        let subs: *mut Object = msg_send![view as *mut Object, subviews];
        let n: usize = msg_send![subs, count];
        for i in 0..n {
            let bv: *mut Object = msg_send![subs, objectAtIndex: i];
            let () = msg_send![bv, setFrameSize: sz];
            let inner: *mut Object = msg_send![bv, subviews];
            let m: usize = msg_send![inner, count];
            for j in 0..m {
                let v: *mut Object = msg_send![inner, objectAtIndex: j];
                let is_gl: bool = msg_send![v, isKindOfClass: gl_class];
                if is_gl {
                    let () = msg_send![v, setFrameSize: sz];
                    let ctx: *mut Object = msg_send![v, openGLContext];
                    if !ctx.is_null() {
                        let () = msg_send![ctx, update];
                    }
                }
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn resize_surface_now(_view: usize, _size: (u32, u32)) {}


/// The parent view's size in points (macOS), rounded; `None` elsewhere or without a view. Main thread.
#[cfg(target_os = "macos")]
fn view_size(view: usize) -> Option<(u32, u32)> {
    use objc::runtime::Object;
    use objc::{msg_send, sel, sel_impl};
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    }
    unsafe impl objc::Encode for Rect {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGRect={CGPoint=dd}{CGSize=dd}}") }
        }
    }
    if view == 0 {
        return None;
    }
    let r: Rect = unsafe { msg_send![view as *mut Object, frame] };
    Some((r.w.round().max(0.0) as u32, r.h.round().max(0.0) as u32))
}

#[cfg(not(target_os = "macos"))]
fn view_size(_view: usize) -> Option<(u32, u32)> {
    None
}
