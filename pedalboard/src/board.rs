//! The board in the window: the pedals in their rows with the cables between them, and the hand that turns their knobs, moves them, and carries them to and
//! from the drawer.

use crate::pedals::{self, Kind};
use crate::picture::{Picture, Plate};
use crate::place::{self, Layout, Row};
use crate::rig::{Item, Rig};
use eframe::egui::epaint::{CubicBezierShape, QuadraticBezierShape};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, Event, FontId, Id, Key, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use std::collections::HashMap;

pub const INK: Color32 = Color32::from_rgb(0xe6, 0xe2, 0xd6);
pub const DIM: Color32 = Color32::from_rgb(0xa3, 0x9f, 0x94);
pub const AMBER: Color32 = Color32::from_rgb(0xf2, 0xa9, 0x3b);
pub const RED: Color32 = Color32::from_rgb(0xf0, 0x50, 0x3c);
pub const GREEN: Color32 = Color32::from_rgb(0x6c, 0xc4, 0x7a);
pub const GROUND: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1b);
pub const RAISED: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2c);
pub const EDGE: Color32 = Color32::from_rgb(0x3a, 0x3a, 0x3c);
const FLOOR: Color32 = Color32::from_rgb(0x14, 0x13, 0x12);

/// The height of the board's own switch under a unit that has none, in the units of `place`.
const STRIP: f32 = 46.0;
/// How far the mouse has to go before it picks a pedal up, in points.
const SLACK: f32 = 5.0;
/// A panel's corner for resizing its window, in its own units. There is no window here.
const CORNER: f32 = 18.0;
/// The largest that a panel is shown, against its own size, and the line over it with its name.
const LARGE: f32 = 1.6;
const HEAD: f32 = 46.0;
/// The second click of two isn't for the large view that the first one opened, in seconds.
const CALM: f64 = 0.3;
/// The same for a click beside it, which only costs another: some double-click slowly.
const BESIDE: f64 = 0.5;

/// A pedal as it lies there, or on its way.
struct Lying {
    picture: Picture,
    at: Pos2,
    speed: Vec2,
    /// The mouse button went down on its panel.
    pressed: bool,
    /// Where the mouse was on it last, as shares of the whole panel.
    last: Vec2,
}

/// A pedal in the hand.
struct Hand {
    id: u32,
    /// From its corner to the mouse.
    grip: Vec2,
    /// The board as it would be.
    order: Vec<u32>,
    /// Over the drawer.
    off: bool,
    /// How wide the rows were when it was picked up.
    reach: f32,
    /// It came from the drawer: a new one, or one that was hidden.
    from: From,
}
#[derive(Clone, Copy, PartialEq)]
enum From {
    Board,
    New,
    Hidden,
}

/// What the board tells the window.
#[derive(Default)]
pub struct Said {
    /// Something to say, with a way to undo it.
    pub hidden: Option<&'static str>,
}

#[derive(Default)]
pub struct Board {
    lying: HashMap<u32, Lying>,
    plates: Vec<Plate>,
    layout: Layout,
    order: Vec<u32>,
    /// The scale that was asked for; none to fit the window.
    pub asked: Option<f32>,
    pub selected: Option<u32>,
    /// The selection was made with the keys, so it is shown.
    pub by_keys: bool,
    hand: Option<Hand>,
    /// A press on bare metal: whose, and where.
    grab: Option<(u32, Pos2)>,
    /// A click there.
    tapped: Option<u32>,
    /// The one that is shown large, over the others.
    pub large: Option<u32>,
    /// When the mouse opened it, and how long after that its button went down last.
    opened: (f64, f64),
    /// A menu of the window was open just now, and one of the board's at the last look: a click then only closes it.
    pub menu: bool,
    own_menu: bool,
    /// Where that is on the window.
    #[cfg(test)]
    pub spread: Option<Rect>,
    /// Pictures for the drawer, made once.
    gallery: Vec<Picture>,
}

fn unit(i: &Item) -> Vec2 {
    i.kind.shape().0.size() * i.kind.size + vec2(0.0, if i.has_footswitch() { 0.0 } else { STRIP })
}

impl Board {
    pub fn scale(&self) -> f32 {
        self.layout.scale
    }
    pub fn resize(&mut self, by: Option<f32>) {
        self.asked = by.map(|k| (self.layout.scale * k).clamp(place::LEAST, place::BIG));
    }
    pub fn in_hand(&self) -> bool {
        self.hand.is_some()
    }
    /// The mouse has hold of a panel. Shown at another size meanwhile, its knob would jump.
    pub fn held(&self) -> bool {
        self.lying.values().any(|l| l.pressed)
    }

    /// Where a pedal's panel is now, if it lies on the board: its box, from the board's corner.
    #[cfg(test)]
    pub fn spot(&self, rig: &Rig, id: u32) -> Option<Rect> {
        let (i, l) = (rig.item(id)?, self.lying.get(&id)?);
        self.order.contains(&id).then(|| Rect::from_min_size(l.at, unit(i) * self.layout.scale))
    }

    /// How many of the pedals on the board have a picture.
    pub fn drawn(&self) -> usize {
        self.order.iter().filter(|i| self.lying.get(i).is_some_and(|l| l.picture.texture().is_some())).count()
    }

    /// While a context is current.
    pub fn destroy(&mut self) {
        let of = |l: &mut Lying| l.picture.take_plate();
        let gallery: Vec<Plate> = self.gallery.iter_mut().filter_map(Picture::take_plate).collect();
        for mut p in self.lying.values_mut().filter_map(of).chain(self.plates.drain(..)).chain(gallery) { p.destroy() }
    }

    /// Picks one up from the drawer, at the mouse.
    pub fn take_up(&mut self, rig: &mut Rig, what: Result<&'static Kind, u32>) {
        let (id, from) = match what { Ok(k) => (rig.take_up(k), From::New), Err(id) => (id, From::Hidden) };
        let Some(i) = rig.item(id) else { return };
        self.hand = Some(Hand { id, grip: unit(i) * self.layout.scale / 2.0, order: rig.order.on.clone(), off: true, reach: f32::INFINITY, from });
    }

    /// Puts the pedal in the hand down, or back where it was.
    fn put_down(&mut self, rig: &mut Rig, cancel: bool) -> Said {
        let mut said = Said::default();
        let Some(h) = self.hand.take() else { return said };
        match (cancel, h.off) {
            (true, _) => rig.let_go(),
            (_, false) => rig.put(h.order),
            (_, true) => {
                rig.let_go();
                if h.from == From::Board {
                    said.hidden = rig.item(h.id).map(|i| i.kind.name());
                    rig.hide(h.id);
                }
            }
        }
        said
    }

    /// All of it. `drawer` is where a pedal is hidden when it is dropped there.
    pub fn show(&mut self, ui: &mut Ui, rig: &mut Rig, mut frame: Option<&mut eframe::Frame>, drawer: Option<Rect>) -> Said {
        let view = ui.available_rect_before_wrap();
        ui.painter().rect_filled(view, 10.0, FLOOR);
        let mut said = Said::default();
        egui::ScrollArea::vertical().auto_shrink(false).drag_to_scroll(false).enable_scrolling(self.hand.is_none()).show(ui, |ui| {
            let window = (view.width(), view.height());
            self.let_loose(ui);
            self.forget(rig);
            self.lay(rig, window);
            let (area, _) = ui.allocate_exact_size(vec2(view.width(), self.layout.tall.max(view.height() - 1.0)), Sense::hover());
            said = self.hands(ui, rig, area, window, drawer);
            self.lay(rig, window);
            self.glide(ui, area);
            self.works(ui, rig, area, &mut frame);
            self.paint(ui, rig, area);
        });
        said
    }

    /// The button is up, and a panel wasn't told: the pedal had failed or left the board by then, or the mouse was gone from the window.
    fn let_loose(&mut self, ui: &Ui) {
        let (still, modifiers) = ui.input(|i| (i.pointer.primary_down() || i.pointer.primary_released(), i.modifiers));
        if still { return }
        for l in self.lying.values_mut().filter(|l| l.pressed) {
            l.picture.press(l.last, false, modifiers);
            l.picture.leave();
            l.pressed = false;
        }
    }

    /// Pictures of pedals that are no more give their plates back.
    fn forget(&mut self, rig: &mut Rig) {
        // one that was made anew is the same to the player
        for (old, new) in rig.renewed.drain(..) {
            for i in [&mut self.large, &mut self.selected] { if *i == Some(old) { *i = Some(new) } }
        }
        let plates = &mut self.plates;
        self.lying.retain(|id, l| {
            let there = rig.item(*id).is_some();
            if !there { plates.extend(l.picture.take_plate()) }
            there
        });
        if self.hand.as_ref().is_some_and(|h| rig.item(h.id).is_none()) { self.hand = None }
        if self.selected.is_some_and(|s| !rig.order.on.contains(&s)) { self.selected = None }
        if self.hand.is_some() || self.large.is_some_and(|s| !rig.order.on.contains(&s)) { self.large = None }
    }

    fn lay(&mut self, rig: &Rig, window: (f32, f32)) {
        let order = match &self.hand {
            Some(h) => { let mut o = h.order.clone(); if h.off { o.retain(|i| *i != h.id) } o }
            None => rig.order.on.clone(),
        };
        let sizes = units(rig, &order);
        self.layout = match &self.hand {
            Some(h) => place::at(&sizes, window, self.layout.scale, h.reach),
            None => place::fit(&sizes, window, self.asked, (self.order == order).then_some(&self.layout)),
        };
        self.order = order;
    }

    /// The pedal in the hand.
    fn hands(&mut self, ui: &Ui, rig: &mut Rig, area: Rect, window: (f32, f32), drawer: Option<Rect>) -> Said {
        let (mouse, up, escape) = ui.input(|i| (i.pointer.latest_pos(), !i.pointer.primary_down(), i.key_pressed(Key::Escape)));
        let scale = self.layout.scale;
        // let go outside the window, and the mouse is gone: when it is back, that is no click
        if up && mouse.is_none() { self.grab = None }
        if let (Some((id, from)), Some(m)) = (self.grab, mouse) {
            // a click starts one that failed again
            if up { (self.grab, self.tapped) = (None, Some(id).filter(|i| rig.item(*i).is_some_and(|i| !i.broken))) }
            else if (m - from).length() > SLACK && let Some(l) = self.lying.get(&id) {
                let at = area.min + l.at.to_vec2();
                self.grab = None;
                self.hand = Some(Hand { id, grip: from - at, order: rig.order.on.clone(), off: false, reach: self.layout.reach, from: From::Board });
            }
        }
        let Some(h) = &mut self.hand else { return Said::default() };
        let Some(item) = rig.item(h.id) else { return Said::default() };
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        if let Some(m) = mouse {
            let size = unit(item) * scale;
            h.off = drawer.is_some_and(|d| m.y > d.min.y + 8.0);
            let at = (m - h.grip - area.min).to_pos2();
            if !h.off && rig.order.on.len() + (h.from != From::Board) as usize <= crate::chain::MOST {
                let i = h.order.iter().position(|i| *i == h.id).unwrap_or_else(|| { h.order.push(h.id); h.order.len() - 1 });
                let middle = at + size / 2.0;
                let to = place::nearest(&units(rig, &h.order), i, window, scale, h.reach, (middle.x, middle.y));
                let id = h.order.remove(i);
                h.order.insert(to, id);
            }
            if let Some(l) = self.lying.get_mut(&h.id) { (l.at, l.speed) = (at, Vec2::ZERO) }
            else if let Some(i) = rig.item(h.id) { self.lying.insert(h.id, Lying { picture: Picture::new(&*i.drawn), at, speed: Vec2::ZERO, pressed: false, last: Vec2::ZERO }); }
        }
        if escape { return self.put_down(rig, true) }
        if up { return self.put_down(rig, false) }
        Said::default()
    }

    /// Every pedal goes to its place, as if on a spring.
    fn glide(&mut self, ui: &Ui, _: Rect) {
        let dt = ui.input(|i| i.stable_dt).min(0.032);
        let mut moving = self.hand.is_some();
        for (id, spot) in self.order.iter().zip(&self.layout.spots) {
            if self.hand.as_ref().is_some_and(|h| h.id == *id) { continue }
            let Some(l) = self.lying.get_mut(id) else { continue };
            let to = pos2(spot.x, spot.y);
            const PULL: f32 = 520.0;
            for _ in 0..2 {
                l.speed += ((to - l.at) * PULL - l.speed * 2.0 * PULL.sqrt() * 0.86) * dt / 2.0;
                l.at += l.speed * dt / 2.0;
            }
            if (to - l.at).length() < 0.2 && l.speed.length() < 4.0 { (l.at, l.speed) = (to, Vec2::ZERO) } else { moving = true }
        }
        if moving { ui.ctx().request_repaint() }
    }

    /// The mouse on the panels, the switches and the buttons, and every panel's own work.
    fn works(&mut self, ui: &mut Ui, rig: &mut Rig, area: Rect, frame: &mut Option<&mut eframe::Frame>) {
        let scale = self.layout.scale;
        let (mouse, pressed, released, modifiers, wheels) = ui.input(|i| (
            i.pointer.latest_pos(), i.pointer.primary_pressed(), i.pointer.primary_released(), i.modifiers,
            i.events.iter().filter(|e| matches!(e, Event::MouseWheel { .. })).cloned().collect::<Vec<_>>(),
        ));
        // a board that is higher than the window scrolls, and then a wheel doesn't turn knobs
        let scrolls = area.height() > ui.clip_rect().height() + 1.0;
        enum Do { Large(u32), Step(u32), Hide(u32), Shift(u32, isize), Learn(u32), Unlearn(u32) }
        let mut todo = self.tapped.take().map(Do::Large);
        let free = self.large.is_none();
        let own = ui.ctx().is_context_menu_open();
        let menu = std::mem::replace(&mut self.own_menu, own) || own || self.menu;
        for (id, spot) in self.order.iter().copied().zip(self.layout.spots.clone()) {
            let Some(item) = rig.item(id) else { continue };
            let size = vec2(spot.w, spot.h);
            let l = self.lying.entry(id).or_insert_with(|| {
                // it comes down from a little above its place
                Lying { picture: Picture::new(&*item.drawn), at: pos2(spot.x, spot.y - 30.0), speed: Vec2::ZERO, pressed: false, last: Vec2::ZERO }
            });
            // it is at work in `enlarged`
            if self.large == Some(id) { continue }
            let held = self.hand.as_ref().is_some_and(|h| h.id == id);
            let rect = Rect::from_min_size(area.min + l.at.to_vec2(), size);
            let k = item.kind.size * scale;
            let (body, whole) = item.kind.shape();
            let panel = Rect::from_min_size(rect.min, body.size() * k);
            // the mouse's place as shares of the whole panel
            let share = |p: Pos2| ((p - panel.min) / k + body.min.to_vec2()) / whole;

            let r = ui.interact(rect, Id::new(("pedal", id)), Sense::click_and_drag());
            let corner = body.size() == whole && mouse.is_some_and(|m| { let p = share(m) * whole; p.x > whole.x - CORNER && p.y > whole.y - CORNER });
            if let Some(m) = mouse && !held && !item.broken {
                if l.pressed {
                    l.last = share(m);
                    l.picture.point(l.last);
                    if released { l.picture.press(share(m), false, modifiers); l.pressed = false }
                } else if r.contains_pointer() && panel.contains(m) && self.hand.is_none() && self.grab.is_none() && free && !corner {
                    l.picture.point(share(m));
                    if pressed { l.picture.press(share(m), true, modifiers); (l.pressed, l.last) = (true, share(m)) }
                    if !scrolls { for w in &wheels { l.picture.wheel(w.clone()) } }
                } else {
                    l.picture.leave();
                }
            }
            l.picture.pass(&*item.drawn, whole * k, ui.ctx(), frame.as_deref_mut(), &mut self.plates);
            let turning = l.pressed && l.picture.held(&*item.drawn);
            if pressed && r.contains_pointer() && self.hand.is_none() && free {
                (self.selected, self.by_keys) = (Some(id), false);
                let on_strip = !item.has_footswitch() && mouse.is_some_and(|m| m.y > panel.max.y);
                if !turning && !on_strip && !menu && let Some(m) = mouse {
                    self.grab = Some((id, m));
                    if std::mem::take(&mut l.pressed) { l.picture.press(share(m), false, modifiers) }
                }
            }
            if r.contains_pointer() && self.hand.is_none() {
                ui.ctx().set_cursor_icon(match l.picture.cursor() { CursorIcon::Default if !turning => CursorIcon::Grab, c => c });
            }
            if item.broken && r.clicked() { todo = Some(Do::Step(id)) }
            let (learning, foot) = (rig.learning == Some(id), item.midi);
            r.context_menu(|ui| {
                if ui.button("Show it large").clicked() { todo = Some(Do::Large(id)); ui.close_menu() }
                if ui.button("On or off").clicked() { todo = Some(Do::Step(id)); ui.close_menu() }
                if ui.button("Hide").clicked() { todo = Some(Do::Hide(id)); ui.close_menu() }
                ui.separator();
                if ui.button(if learning { "Waiting for a MIDI switch: cancel" } else { "Learn a MIDI switch" }).clicked() { todo = Some(Do::Learn(id)); ui.close_menu() }
                if let Some(m) = foot && ui.button(format!("Forget {}", message(m))).clicked() { todo = Some(Do::Unlearn(id)); ui.close_menu() }
            });
            if !item.has_footswitch() {
                let s = ui.interact(Rect::from_min_max(panel.left_bottom(), rect.max), Id::new(("switch", id)), Sense::click());
                if s.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("On or off (Space)").clicked() { todo = Some(Do::Step(id)) }
            }
            // its buttons, over its edge
            let near = mouse.is_some_and(|m| rect.expand2(vec2(0.0, 14.0)).contains(m) && ui.clip_rect().contains(m));
            if self.hand.is_none() && self.grab.is_none() && free && !turning && (near || self.by_keys && self.selected == Some(id)) {
                let (i, n) = (self.order.iter().position(|o| *o == id).unwrap_or(0), self.order.len());
                for (b, r) in tools(rect).into_iter().enumerate() {
                    let can = [i + 1 < n, true, true, i > 0][b];
                    let r = ui.interact(r, Id::new(("tool", id, b)), if can { Sense::click() } else { Sense::hover() });
                    let r = r.on_hover_text(["Towards the amplifier (Shift and ←)", "Large, to set it. A click on its bare metal does the same (Enter)", "Off the board; its settings are kept (H)", "Towards the guitar (Shift and →)"][b]);
                    if can && r.clicked() { todo = Some([Do::Shift(id, 1), Do::Large(id), Do::Hide(id), Do::Shift(id, -1)].into_iter().nth(b).unwrap()) }
                }
            }
        }
        match todo {
            Some(Do::Large(id)) => {
                self.enlarge(id);
                self.opened = (ui.input(|i| i.time), f64::INFINITY);
            }
            Some(Do::Step(id)) => rig.step_on(id),
            Some(Do::Hide(id)) => rig.hide(id),
            Some(Do::Shift(id, by)) => rig.shift(id, by),
            Some(Do::Learn(id)) => rig.learning = if rig.learning == Some(id) { None } else { Some(id) },
            Some(Do::Unlearn(id)) => rig.unlearn(id),
            None => {}
        }
    }

    pub fn enlarge(&mut self, id: u32) {
        (self.large, self.selected, self.by_keys, self.opened) = (Some(id), Some(id), false, (f64::NEG_INFINITY, f64::INFINITY));
        // the mouse is no longer over any of them
        for l in self.lying.values_mut() { l.picture.leave() }
    }

    /// One pedal as large as `view` has room for, over the others, where its small print can be read and its knobs turned. Esc, a click beside it or its
    /// button puts it back.
    pub fn enlarged(&mut self, ctx: &egui::Context, rig: &mut Rig, mut frame: Option<&mut eframe::Frame>, view: Rect) {
        let Some(id) = self.large else { return };
        let (Some(item), Some(l)) = (rig.item(id), self.lying.get_mut(&id)) else { self.large = None; return };
        let (body, whole) = item.kind.shape();
        let strip = if item.has_footswitch() { 0.0 } else { 40.0 };
        // in a small window it does without the edges rather than be smaller than on the board
        let all = Rect::from_min_max(view.min + vec2(0.0, HEAD), view.max - vec2(0.0, strip));
        let fits = |r: Rect| (r.width() / body.width()).min(r.height() / body.height());
        let edged = Rect::from_min_max(all.min + vec2(16.0, 0.0), all.max - vec2(16.0, 14.0));
        let least = fits(all).min(self.layout.scale * item.kind.size);
        let (room, k) = if fits(edged) < least { (all, least) } else { (edged, fits(edged).min(LARGE)) };
        let panel = Rect::from_center_size(room.center(), body.size() * k);
        #[cfg(test)]
        { self.spread = Some(panel) }
        let (mouse, pressed, released, modifiers, wheels) = ctx.input(|i| (
            i.pointer.latest_pos(), i.pointer.primary_pressed(), i.pointer.primary_released(), i.modifiers,
            i.events.iter().filter(|e| matches!(e, Event::MouseWheel { .. })).cloned().collect::<Vec<_>>(),
        ));
        // a click that closes a menu does no more either
        if pressed { self.opened.1 = if self.menu { 0.0 } else { ctx.input(|i| i.time) - self.opened.0 } }
        let calm = self.opened.1 < CALM;
        let pressed = pressed && !calm;
        let share = |p: Pos2| ((p - panel.min) / k + body.min.to_vec2()) / whole;
        let (mut close, mut step) = (false, false);
        egui::Area::new(Id::new("large")).order(egui::Order::Middle).fixed_pos(view.min).constrain(false).show(ctx, |ui| {
            ui.set_clip_rect(view);
            let beside = ui.allocate_rect(view, Sense::click());
            // and what the board draws a little below its end
            ui.set_clip_rect(view.with_max_y(view.max.y + 8.0));
            ui.painter().rect_filled(ui.clip_rect(), 10.0, Color32::from_black_alpha(215));
            let r = ui.interact(panel, Id::new(("large", id)), Sense::click_and_drag());
            close = beside.clicked() && !(released && self.opened.1 < BESIDE);
            let corner = body.size() == whole && mouse.is_some_and(|m| { let p = share(m) * whole; p.x > whole.x - CORNER && p.y > whole.y - CORNER });
            if let Some(m) = mouse && !item.broken {
                if l.pressed {
                    l.last = share(m);
                    l.picture.point(l.last);
                    if released { l.picture.press(share(m), false, modifiers); l.pressed = false }
                } else if r.contains_pointer() && !corner {
                    l.picture.point(share(m));
                    if pressed { l.picture.press(share(m), true, modifiers); (l.pressed, l.last) = (true, share(m)) }
                    for w in &wheels { l.picture.wheel(w.clone()) }
                } else {
                    l.picture.leave();
                }
            }
            l.picture.pass(&*item.drawn, whole * k, ctx, frame.as_deref_mut(), &mut self.plates);
            if r.contains_pointer() { ctx.set_cursor_icon(l.picture.cursor()) }

            let p = &ui.painter().clone();
            let round = if strip == 0.0 { CornerRadius::same(7) } else { CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 } };
            picture(p, &l.picture, panel, body, whole, round);
            if strip > 0.0 {
                let strip = Rect::from_min_size(panel.left_bottom(), vec2(panel.width(), strip));
                let s = ui.interact(strip, Id::new(("large switch", id)), Sense::click());
                if s.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("On or off (Space)").clicked() { step = true }
                switch(p, strip, item.is_on());
            }
            if item.broken {
                failed(p, panel, round);
                if r.clicked() { step = true }
            }
            if rig.learning == Some(id) { learning(p, panel) }
            let head = Rect::from_min_max(view.min + vec2(16.0, 8.0), pos2(view.max.x - 16.0, view.min.y + HEAD - 8.0));
            let b = ui.put(Rect::from_min_max(pos2(head.max.x - 70.0, head.min.y), head.max), egui::Button::new("Close"));
            if b.on_hover_text("Back to the board (Esc)").clicked() { close = true }
            let name = p.text(head.left_center(), Align2::LEFT_CENTER, item.kind.name(), FontId::new(19.0, egui::FontFamily::Name("medium".into())), INK);
            let text = p.with_clip_rect(Rect::from_min_max(head.min, pos2(head.max.x - 82.0, head.max.y)));
            text.text(pos2(name.max.x + 12.0, head.center().y + 1.0), Align2::LEFT_CENTER, item.kind.based_on(), FontId::proportional(14.0), DIM);
        });
        // the keys press its buttons at any time
        let calm = calm && released;
        if step && !calm { rig.step_on(id) }
        if close && !calm {
            if let Some(l) = self.lying.get_mut(&id) { l.picture.leave() }
            self.large = None;
        }
    }

    fn paint(&self, ui: &Ui, rig: &Rig, area: Rect) {
        let p = ui.painter();
        for r in &self.layout.rows { rails(p, area, *r) }
        self.cables(p, rig, area);
        let hand = self.hand.as_ref().map(|h| h.id);
        for id in self.order.iter().filter(|i| Some(**i) != hand) { self.pedal(p, ui, rig, area, *id, false) }
        if let Some(h) = hand {
            // over everything, the drawer too
            let over = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("hand")));
            self.pedal(&over, ui, rig, area, h, true);
        }
    }

    fn pedal(&self, p: &Painter, ui: &Ui, rig: &Rig, area: Rect, id: u32, lifted: bool) {
        let (Some(item), Some(l)) = (rig.item(id), self.lying.get(&id)) else { return };
        let s = self.layout.scale;
        let mut rect = Rect::from_min_size(area.min + l.at.to_vec2(), unit(item) * s);
        if lifted { rect = Rect::from_center_size(rect.center(), rect.size() * 1.045) }
        let (dy, blur, dark) = if lifted { (18, 40, 200) } else { (6, 16, 190) };
        p.add(egui::Shadow { offset: [0, dy], blur, spread: 0, color: Color32::from_black_alpha(dark) }.as_shape(rect.shrink(3.0), CornerRadius::same(8)));
        let (body, whole) = item.kind.shape();
        let high = if item.has_footswitch() { rect.height() } else { rect.height() * (1.0 - STRIP / unit(item).y) };
        let panel = Rect::from_min_size(rect.min, vec2(rect.width(), high));
        let round = if item.has_footswitch() { CornerRadius::same(7) } else { CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 } };
        picture(p, &l.picture, panel, body, whole, round);
        let on = item.is_on();
        if !item.has_footswitch() {
            if !on { p.rect_filled(panel, round, Color32::from_black_alpha(100)); }
            switch(p, Rect::from_min_max(panel.left_bottom(), rect.max), on);
        }
        if item.broken { failed(p, rect, CornerRadius::same(7)) }
        if rig.learning == Some(id) { learning(p, rect) }
        if lifted { return }
        let chosen = self.by_keys && self.selected == Some(id);
        if chosen { p.rect_stroke(rect.expand(3.0), 9.0, Stroke::new(2.0_f32, AMBER), StrokeKind::Outside); }
        let over = |r: Rect| ui.ctx().pointer_latest_pos().is_some_and(|m| r.contains(m) && ui.clip_rect().contains(m));
        if self.hand.is_none() && self.grab.is_none() && self.large.is_none() && !l.pressed && (over(rect.expand2(vec2(0.0, 14.0))) || chosen) {
            let t = tools(rect);
            p.rect(t[0].union(t[3]).expand(2.0), 8.0, Color32::from_rgba_unmultiplied(0x0d, 0x0d, 0x0e, 0xf2), Stroke::new(1.0_f32, EDGE), StrokeKind::Inside);
            let (i, n) = (self.order.iter().position(|o| *o == id).unwrap_or(0), self.order.len());
            for (b, (r, text)) in t.into_iter().zip(["‹", "Zoom", "Hide", "›"]).enumerate() {
                let can = [i + 1 < n, true, true, i > 0][b];
                if can && over(r) { p.rect_filled(r, 6.0, EDGE); }
                p.text(r.center(), Align2::CENTER_CENTER, text, FontId::proportional(if b == 1 || b == 2 { 13.5 } else { 17.0 }), if can { INK } else { Color32::from_gray(0x55) });
            }
        }
    }

    /// From the guitar at the right, through the pedals, to the amplifier at the left.
    fn cables(&self, p: &Painter, rig: &Rig, area: Rect) {
        let s = self.layout.scale;
        struct End { rect: Rect, y: f32, row: Row, n: usize, held: bool }
        let hand = self.hand.as_ref().map(|h| h.id);
        let all: Vec<End> = self.order.iter().zip(&self.layout.spots).filter_map(|(id, spot)| {
            let (i, l) = (rig.item(*id)?, self.lying.get(id)?);
            let rect = Rect::from_min_size(area.min + l.at.to_vec2(), unit(i) * s);
            let row = self.layout.rows[spot.row];
            Some(End { rect, y: rect.min.y + i.kind.shape().0.height() * i.kind.size * s * 0.5, row: Row { base: area.min.y + row.base, ..row }, n: spot.row, held: Some(*id) == hand })
        }).collect();
        let thick = (7.0 * s).max(3.0);
        let cable = |points: Vec<Pos2>| for (w, c) in [(thick + 2.5, 0x05), (thick, 0x2a), (thick * 0.28, 0x55)] { p.add(Shape::line(points.clone(), Stroke::new(w, Color32::from_gray(c)))); };
        let bend = |a: Pos2, b: Pos2, c: Pos2, d: Pos2| CubicBezierShape::from_points_stroke([a, b, c, d], false, Color32::TRANSPARENT, Stroke::NONE).flatten(Some(0.3));
        let turn = |a: Pos2, b: Pos2, c: Pos2| QuadraticBezierShape::from_points_stroke([a, b, c], false, Color32::TRANSPARENT, Stroke::NONE).flatten(Some(0.3));
        // to the left it hangs a little; to the right it makes a loop
        let run = |a: Pos2, b: Pos2| {
            let (f, sag) = (a.x - b.x, 16.0 * s);
            cable(if f > 4.0 { bend(a, a + vec2(-f * 0.4, sag), b + vec2(f * 0.4, sag), b) } else {
                let out = 60.0 * s + f.abs() * 0.3;
                bend(a, a + vec2(-out, out * 0.7), b + vec2(out, out * 0.7), b)
            });
        };
        let (right, left) = (area.max.x + 10.0, area.min.x - 10.0);
        let (Some(first), Some(last)) = (all.first(), all.last()) else {
            return run(pos2(right, area.center().y), pos2(left, area.center().y));
        };
        run(pos2(right, first.y + 40.0 * s), pos2(first.rect.max.x, first.y));
        for w in all.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            let (from, to) = (pos2(a.rect.min.x, a.y), pos2(b.rect.max.x, b.y));
            if a.n == b.n || a.held || b.held { run(from, to); continue }
            // round the end of the row, along behind it, and round the other end
            let (m, r) = (a.row.base - a.row.depth - 20.0 * s, 12.0 * s);
            let (x1, x2) = ((from.x - 20.0 * s).max(area.min.x + 5.0), (to.x + 20.0 * s).min(area.max.x - 5.0));
            let mut line = bend(from, pos2(x1 - 6.0, a.y), pos2(x1, a.y - r), pos2(x1, a.y - 2.0 * r));
            line.extend(turn(pos2(x1, m + r), pos2(x1, m), pos2(x1 + r, m)));
            line.extend(turn(pos2(x2 - r, m), pos2(x2, m), pos2(x2, m - r)));
            line.extend(bend(pos2(x2, b.y + 2.0 * r), pos2(x2, b.y + r), pos2(x2 + 6.0, b.y), to));
            cable(line);
        }
        run(pos2(last.rect.min.x, last.y), pos2(left, last.y + 40.0 * s));
        for e in &all {
            for x in [e.rect.max.x + 4.5 * s, e.rect.min.x - 4.5 * s] {
                let r = Rect::from_center_size(pos2(x, e.y), vec2(15.0, 14.0) * s);
                p.rect(r, 2.0, Color32::from_gray(0x9a), Stroke::new(1.0_f32, Color32::from_gray(0x33)), StrokeKind::Inside);
                p.rect_filled(Rect::from_min_size(r.min + vec2(1.0, r.height() * 0.2), vec2(r.width() - 2.0, r.height() * 0.25)), 0.0, Color32::from_gray(0xe0));
            }
        }
    }

    /// The pedal that the arrow keys go to.
    pub fn select(&mut self, by: isize) {
        let n = self.order.len() as isize;
        if n == 0 { return }
        let to = match self.selected.and_then(|s| self.order.iter().position(|i| *i == s)) { Some(i) if self.by_keys => (i as isize + by).clamp(0, n - 1), Some(i) => i as isize, None => 0 };
        (self.selected, self.by_keys) = (Some(self.order[to as usize]), true);
    }

    /// A picture of every kind for the drawer, one more at each call, and whether that is all.
    pub fn gallery(&mut self, ctx: &egui::Context, frame: Option<&mut eframe::Frame>) -> bool {
        let Some(kind) = pedals::ALL.get(self.gallery.len()) else { return true };
        // it lives only for its picture
        let synth = synth_host::clap::Synth::new(&kind.effect.linked);
        // Safety: that made it
        let drawn = unsafe { (kind.effect.face)(synth.plugin()) };
        let mut p = Picture::new(&*drawn);
        let (body, whole) = kind.shape();
        let size = whole * card_scale(body.size());
        // the second pass has the letters that the first one asked for
        let mut frame = frame;
        for _ in 0..2 { p.pass(&*drawn, size, ctx, frame.as_deref_mut(), &mut self.plates) }
        self.gallery.push(p);
        false
    }

    /// In the drawer: `i` counts as in `pedals::ALL`.
    pub fn card(&self, p: &Painter, room: Rect, i: usize) {
        let (body, whole) = pedals::ALL[i].shape();
        let size = body.size() * card_scale(body.size());
        if let Some(pic) = self.gallery.get(i) { picture(p, pic, Rect::from_center_size(room.center(), size), body, whole, CornerRadius::same(4)) }
    }
}

/// So that a panel fits a card.
pub const CARD: Vec2 = vec2(144.0, 86.0);
fn card_scale(body: Vec2) -> f32 {
    (CARD.x / body.x).min(CARD.y / body.y)
}

fn units(rig: &Rig, order: &[u32]) -> Vec<(f32, f32)> {
    order.iter().filter_map(|i| rig.item(*i)).map(|i| unit(i).into()).collect()
}

fn picture(p: &Painter, pic: &Picture, to: Rect, body: Rect, whole: Vec2, round: CornerRadius) {
    let Some(t) = pic.texture() else { p.rect_filled(to, round, RAISED); return };
    // a texture's first line is the lowest
    let uv = Rect::from_min_max(pos2(body.min.x / whole.x, 1.0 - body.min.y / whole.y), pos2(body.max.x / whole.x, 1.0 - body.max.y / whole.y));
    p.add(egui::epaint::RectShape::filled(to, round, Color32::WHITE).with_texture(t, uv));
}

fn rails(p: &Painter, area: Rect, r: Row) {
    for f in [0.22, 0.74] {
        let y = area.min.y + r.base - r.depth * (1.0 - f);
        let rail = Rect::from_min_max(pos2(area.min.x, y - 13.0), pos2(area.max.x, y + 13.0));
        p.rect_filled(rail.translate(vec2(0.0, 5.0)), 0.0, Color32::from_black_alpha(120));
        p.rect_filled(rail, 0.0, Color32::from_gray(0x1e));
        p.rect_filled(Rect::from_min_size(rail.min, vec2(rail.width(), 8.0)), 0.0, Color32::from_gray(0x2c));
        p.hline(rail.x_range(), rail.min.y, Stroke::new(1.0_f32, Color32::from_gray(0x56)));
    }
}

/// The board's own switch under a unit that has none.
fn switch(p: &Painter, strip: Rect, on: bool) {
    p.rect(strip, CornerRadius { nw: 0, ne: 0, sw: 7, se: 7 }, Color32::from_rgb(0x24, 0x24, 0x27), Stroke::new(1.0_f32, Color32::BLACK), StrokeKind::Inside);
    let c = strip.center() - vec2(14.0, 0.0);
    if on { p.circle_filled(c, 8.0, Color32::from_rgba_unmultiplied(0xf0, 0x2c, 0x34, 50)); }
    p.circle(c, 4.5, if on { Color32::from_rgb(0xf0, 0x2c, 0x34) } else { Color32::from_rgb(0x46, 0x0c, 0x10) }, Stroke::new(1.0_f32, Color32::from_gray(0x88)));
    p.text(c + vec2(11.0, 0.0), Align2::LEFT_CENTER, if on { "On" } else { "Off" }, FontId::proportional(13.0), DIM);
}

fn learning(p: &Painter, rect: Rect) {
    p.rect_filled(rect, 7.0, Color32::from_black_alpha(170));
    let text = p.layout("Press a switch on the MIDI pedal.\nEsc cancels.".into(), FontId::proportional(14.0), AMBER, rect.width() - 16.0);
    p.galley(rect.center() - text.size() / 2.0, text, AMBER);
}

fn failed(p: &Painter, rect: Rect, round: CornerRadius) {
    p.rect_filled(rect, round, Color32::from_black_alpha(190));
    let text = p.layout("It failed and is out of the sound.\nClick to start it again.".into(), FontId::proportional(14.0), INK, rect.width() - 16.0);
    p.galley(rect.center() - text.size() / 2.0, text, INK);
}

/// The four buttons over a pedal's far edge.
fn tools(pedal: Rect) -> [Rect; 4] {
    let (y, c) = (pedal.min.y - 12.0, pedal.center().x);
    [(-72.0, 28.0), (-42.0, 50.0), (10.0, 44.0), (56.0, 28.0)].map(|(x, w)| (x - 6.0, w)).map(|(x, w)| Rect::from_min_size(pos2(c + x - 1.0, y), vec2(w - 2.0, 22.0)))
}

fn message(m: [u8; 2]) -> String {
    match m[0] { 0x90 => format!("note {}", m[1]), 0xC0 => format!("program {}", m[1] as u32 + 1), _ => format!("controller {}", m[1]) }
}

