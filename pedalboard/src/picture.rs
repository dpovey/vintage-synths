//! An effect's own panel as a picture. It is drawn and worked by an egui context of its own, into a texture that the window then shows anywhere, at any size
//! and under or over other things. A panel that hasn't changed draws nothing and keeps its picture.

use eframe::egui::{Context, CursorIcon, Event, PointerButton, Pos2, RawInput, Rect, TextureId, Vec2, ViewportId};
use eframe::egui_glow::Painter;
use eframe::glow::{self, HasContext};
use std::time::Duration;
use synth_plugin::outboard::Drawn;

/// What a picture is drawn on. The window can't give back a texture's number, so a plate is used again when its pedal has gone.
pub struct Plate {
    painter: Painter,
    buffer: glow::Framebuffer,
    texture: glow::Texture,
    id: TextureId,
    px: [u32; 2],
}

impl Plate {
    fn new(frame: &mut eframe::Frame) -> Option<Self> {
        let gl = frame.gl()?.clone();
        let painter = Painter::new(gl.clone(), "", None, false).ok()?;
        // Safety: a context is current while the window draws, and nothing else knows of what is made here
        let (buffer, texture) = unsafe {
            let t = gl.create_texture().ok()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(t));
            for (k, v) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32) }
            (gl.create_framebuffer().ok()?, t)
        };
        Some(Self { painter, buffer, texture, id: frame.register_native_glow_texture(texture), px: [0; 2] })
    }

    fn resize(&mut self, px: [u32; 2]) {
        if self.px == px { return }
        self.px = px;
        let gl = self.painter.gl();
        // Safety: as above. egui's colours are sRGB, and so is the texture, or they would come out pale
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            gl.tex_image_2d(
                glow::TEXTURE_2D, 0, glow::SRGB8_ALPHA8 as i32, px[0] as i32, px[1] as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None),
            );
            let was = gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.buffer));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(self.texture), 0);
            gl.bind_framebuffer(glow::FRAMEBUFFER, was);
        }
    }

    /// While a context is current.
    pub fn destroy(&mut self) {
        self.painter.destroy();
        // Safety: as above
        unsafe {
            self.painter.gl().delete_framebuffer(self.buffer);
            self.painter.gl().delete_texture(self.texture);
        }
    }
}

pub struct Picture {
    ctx: Context,
    plate: Option<Plate>,
    /// The size it is drawn at, in points, and the one it is shown at and since when. They differ while the window is being dragged.
    size: Vec2,
    shown: (Vec2, f64),
    events: Vec<Event>,
    /// The mouse was last over it.
    over: bool,
    cursor: CursorIcon,
}

impl Picture {
    pub fn new(drawn: &dyn Drawn) -> Self {
        let ctx = Context::default();
        drawn.dress(&ctx);
        Self { ctx, plate: None, size: Vec2::ZERO, shown: (Vec2::ZERO, 0.0), events: Vec::new(), over: false, cursor: CursorIcon::Default }
    }

    pub fn texture(&self) -> Option<TextureId> {
        self.plate.as_ref().map(|p| p.id)
    }
    pub fn take_plate(&mut self) -> Option<Plate> {
        self.plate.take()
    }

    fn at(&self, share: Vec2) -> Pos2 {
        (share * self.size).to_pos2()
    }
    /// The mouse is over it, or has hold of something in it: at this place, as shares of its width and height.
    pub fn point(&mut self, share: Vec2) {
        self.over = true;
        self.events.push(Event::PointerMoved(self.at(share)));
    }
    pub fn leave(&mut self) {
        if std::mem::take(&mut self.over) { self.events.push(Event::PointerGone) }
    }
    pub fn press(&mut self, share: Vec2, pressed: bool, modifiers: eframe::egui::Modifiers) {
        self.events.push(Event::PointerButton { pos: self.at(share), button: PointerButton::Primary, pressed, modifiers });
    }
    pub fn wheel(&mut self, e: Event) {
        self.events.push(e);
    }
    pub fn held(&self, drawn: &dyn Drawn) -> bool {
        drawn.held(&self.ctx)
    }
    pub fn cursor(&self) -> CursorIcon {
        self.cursor
    }

    /// Gives the panel what has happened since the last time, and draws it if that changed it. `size` is the whole panel's, as it is shown. Without a `frame`
    /// it only works. `plates` are some to use again.
    pub fn pass(&mut self, drawn: &dyn Drawn, size: Vec2, outer: &Context, frame: Option<&mut eframe::Frame>, plates: &mut Vec<Plate>) {
        let (time, modifiers, ppp) = outer.input(|i| (i.time, i.modifiers, i.pixels_per_point()));
        if self.shown.0 != size { self.shown = (size, time) }
        // drawing every panel at every size on the way to a new one would make that slow
        if self.size != size {
            if self.size == Vec2::ZERO || time - self.shown.1 > 0.1 { self.size = size } else { outer.request_repaint_after(Duration::from_millis(110)) }
        }
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), time: Some(time), events: std::mem::take(&mut self.events), modifiers, focused: true, ..Default::default()
        };
        input.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        let out = self.ctx.run(input, |c| drawn.show(c));
        self.cursor = out.platform_output.cursor_icon;
        // one that waits for nothing says so with a delay without end
        if let Some(v) = out.viewport_output.get(&ViewportId::ROOT) && v.repaint_delay < Duration::from_secs(60) { outer.request_repaint_after(v.repaint_delay) }
        if self.plate.is_none() && let Some(frame) = frame { self.plate = plates.pop().or_else(|| Plate::new(frame)) }
        let Some(p) = &mut self.plate else { return };
        for (id, d) in &out.textures_delta.set { p.painter.set_texture(*id, d) }
        if !out.shapes.is_empty() {
            p.resize([(self.size.x * ppp).ceil().max(1.0) as u32, (self.size.y * ppp).ceil().max(1.0) as u32]);
            let shapes = self.ctx.tessellate(out.shapes, ppp);
            let gl = p.painter.gl().clone();
            // Safety: as above; the window's own buffer is put back
            unsafe {
                let was = gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(p.buffer));
                p.painter.clear(p.px, [0.0; 4]);
                p.painter.paint_primitives(p.px, ppp, &shapes);
                gl.bind_framebuffer(glow::FRAMEBUFFER, was);
            }
        }
        for id in &out.textures_delta.free { p.painter.free_texture(*id) }
    }
}
