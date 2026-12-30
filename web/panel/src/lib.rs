//! A synth's panel on a canvas: the page hands on the mouse, the keys and the engine's reports, and asks for a picture.
#![cfg(target_arch = "wasm32")]

use egui_glow::Painter;
use nih_plug_egui::egui::{self, Event, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, pos2, vec2};
use std::sync::Arc;
use synth_plugin::apart::{REPORT, Shows};
use wasm_bindgen::prelude::*;

#[path = "../../engine/src/which.rs"]
mod which;

#[wasm_bindgen]
pub struct Panel {
    face: Box<dyn Shows>,
    ctx: egui::Context,
    painter: Painter,
    events: Vec<Event>,
    modifiers: Modifiers,
}

fn button(n: u8) -> PointerButton {
    match n { 1 => PointerButton::Middle, 2 => PointerButton::Secondary, _ => PointerButton::Primary }
}

#[wasm_bindgen]
impl Panel {
    /// On a canvas's WebGL 2 context. An error is text for a person.
    #[wasm_bindgen(constructor)]
    pub fn new(gl: web_sys::WebGl2RenderingContext) -> Result<Panel, JsValue> {
        std::panic::set_hook(Box::new(|p| web_sys::console::error_1(&p.to_string().into())));
        let gl = Arc::new(glow::Context::from_webgl2_context(gl));
        let painter = Painter::new(gl, "", None, false).map_err(|e| JsValue::from(e.to_string()))?;
        let face = (which::halves().face)();
        let ctx = egui::Context::default();
        face.dress(&ctx);
        Ok(Self { face, ctx, painter, events: Vec::new(), modifiers: Modifiers::NONE })
    }
    pub fn width(&self) -> u32 { self.face.size().0 }
    pub fn height(&self) -> u32 { self.face.size().1 }

    pub fn modifiers(&mut self, shift: bool, ctrl: bool, alt: bool, command: bool) {
        self.modifiers = Modifiers { alt, ctrl, shift, mac_cmd: command, command: ctrl || command };
    }
    pub fn moved(&mut self, x: f32, y: f32) { self.events.push(Event::PointerMoved(pos2(x, y))) }
    pub fn pressed(&mut self, x: f32, y: f32, which: u8, down: bool) {
        self.events.push(Event::PointerButton { pos: pos2(x, y), button: button(which), pressed: down, modifiers: self.modifiers });
    }
    pub fn left(&mut self) { self.events.push(Event::PointerGone) }
    /// `lines`: it is a wheel with steps, and not a trackpad.
    pub fn wheel(&mut self, x: f32, y: f32, lines: bool) {
        let unit = if lines { MouseWheelUnit::Line } else { MouseWheelUnit::Point };
        self.events.push(Event::MouseWheel { unit, delta: vec2(-x, -y), modifiers: self.modifiers });
    }
    /// `name` as the browser calls the key.
    pub fn key(&mut self, name: &str, down: bool) {
        let Some(key) = egui::Key::from_name(name) else { return };
        self.events.push(Event::Key { key, physical_key: None, pressed: down, repeat: false, modifiers: self.modifiers });
    }
    pub fn typed(&mut self, text: String) { self.events.push(Event::Text(text)) }
    /// The panel has a field open that wants the letters.
    pub fn typing(&self) -> bool { self.ctx.wants_keyboard_input() }

    pub fn midi(&mut self, a: u8, b: u8, c: u8) { self.face.midi([a, b, c]) }
    /// What the engine shows.
    pub fn follow(&mut self, report: &[u32]) {
        if let Ok(r) = <&[u32; REPORT]>::try_from(report) { self.face.follow(r) }
    }
    /// What the engine says: fours of numbers.
    pub fn hear(&mut self, messages: &[u32]) {
        for m in messages.as_chunks::<4>().0 { self.face.hear(*m) }
    }

    /// Looks at what has happened, and draws if the picture changes: true if it did. The canvas has this many pixels, `scale` for each point of the page.
    pub fn show(&mut self, width: u32, height: u32, scale: f32, seconds: f64) -> bool {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(width as f32, height as f32) / scale);
        let mut events = std::mem::take(&mut self.events);
        let (mut shapes, mut textures) = (Vec::new(), egui::TexturesDelta::default());
        // The panel asks where the mouse is, not where it was when its button went down: so each press and release ends a pass.
        loop {
            let one = events.iter().position(|e| matches!(e, Event::PointerButton { .. })).map_or(events.len(), |i| i + 1);
            let rest = events.split_off(one);
            let mut input = RawInput {
                screen_rect: Some(screen), time: Some(seconds), modifiers: self.modifiers, focused: true,
                max_texture_side: Some(self.painter.max_texture_side()), events, ..Default::default()
            };
            input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(scale);
            let face = &mut self.face;
            let out = self.ctx.run(input, |ctx| face.show(ctx));
            // one without shapes would show what is there already
            if !out.shapes.is_empty() { shapes = out.shapes }
            textures.append(out.textures_delta);
            events = rest;
            if events.is_empty() { break }
        }
        if shapes.is_empty() {
            for (id, d) in &textures.set { self.painter.set_texture(*id, d) }
            for id in &textures.free { self.painter.free_texture(*id) }
            return false;
        }
        let size = [width, height];
        let shapes = self.ctx.tessellate(shapes, scale);
        self.painter.clear(size, egui::Rgba::from(self.ctx.style().visuals.panel_fill).to_array());
        self.painter.paint_and_update_textures(size, scale, &shapes, &textures);
        true
    }

    /// What the engine is to hear since this was last asked: fours of numbers.
    pub fn messages(&mut self) -> Vec<u32> { self.face.messages().into_iter().flatten().collect() }
    /// A new engine is there, which has heard nothing.
    pub fn afresh(&mut self) { self.face.afresh() }
    /// No engine runs, and what there is for it is not to pile up.
    pub fn wait(&mut self) { self.face.wait() }
}
