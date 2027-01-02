//! The window: the bar above the board, the amplifier and the guitar at its ends with their meters, the drawer, and the pages for the sound and for files.
//! `board` draws and works the board itself, and `Rig` does everything that is not a matter of drawing.

use crate::board::{AMBER, Board, CARD, DIM, EDGE, GREEN, GROUND, INK, RAISED, RED};
use crate::io::Allowed;
use crate::levels::{self, Found, KNOWN, Level};
use crate::pedals::{self, Kind};
use crate::rig::{BLOCKS, QUIET, Rig, Silence};
use eframe::egui::{
    self, Align, Align2, Button, Color32, ComboBox, Context, FontData, FontDefinitions, FontFamily, FontId, Id, Key, Layout, Modifiers, Rect, RichText, Sense, Slider, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const LEAST: Vec2 = vec2(760.0, 480.0);
pub const SIZE: Vec2 = vec2(1400.0, 820.0);
/// Save, save as, undo, redo.
const KEYS: [&str; 4] = if cfg!(target_os = "macos") { ["⌘S", "⇧⌘S", "⌘Z", "⇧⌘Z"] } else { ["Ctrl+S", "Ctrl+Shift+S", "Ctrl+Z", "Ctrl+Shift+Z"] };
/// The ends of the board.
const END: f32 = 96.0;
const DRAWER: f32 = 250.0;
const SAY: Duration = Duration::from_secs(5);
/// How long the clip lamp stays on.
const CLIP: Duration = Duration::from_secs(3);
/// And how long the limit at the output is shown after it has acted.
const HELD: Duration = Duration::from_secs(1);
/// The bottom of the meters, in dB.
const FLOOR: f32 = -60.0;

#[derive(Clone, PartialEq, Debug)]
pub enum Page {
    /// The first start, and the same without the greeting.
    First,
    Sound,
    Refused,
    /// A name for the board, as it is being typed.
    Name(String),
    /// Something else is to be opened, and the board has changes: this one, or a new one.
    Leave(Option<String>),
    /// Delete this board?
    Delete(String),
}

/// A meter falls slowly and marks the highest.
#[derive(Clone, Copy)]
struct Meter {
    db: f32,
    top: f32,
}
impl Default for Meter {
    fn default() -> Self {
        Self { db: -90.0, top: -90.0 }
    }
}
impl Meter {
    fn hear(&mut self, peak: f32, dt: f32) {
        let db = 20.0 * peak.max(3e-5).log10();
        self.db = db.max(self.db - 40.0 * dt);
        self.top = db.max(self.top - 12.0 * dt);
    }
}

pub struct Window {
    pub rig: Rig,
    pub board: Board,
    pub page: Option<Page>,
    pub drawer: bool,
    /// It was, at the last look.
    drawn: bool,
    /// The menu of boards is open.
    menu: bool,
    said: Option<(String, Instant, bool)>,
    input: Vec<Meter>,
    output: Meter,
    clipped: Option<Instant>,
    /// By how many dB the limit at the output held the pedals back, and when.
    held: Option<(f32, Instant)>,
    /// The slowest block of this second and the last.
    load: (f32, f32, Instant),
    /// Blocks that came too late, when that was last seen to grow.
    late: (u32, Option<Instant>),
    /// The sound is to go on as soon as the system allows the input.
    wanted: bool,
    /// A card is being dragged out of the drawer.
    card: Option<(Result<&'static Kind, u32>, egui::Pos2)>,
    looked: Instant,
}

pub fn dress(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (name, data) in [
        ("book", &include_bytes!("../../crates/synth-panel/fonts/Jost-Book.ttf")[..]),
        ("medium", &include_bytes!("../../crates/synth-panel/fonts/Jost-Medium.ttf")[..]),
    ] {
        f.font_data.insert(name.into(), Arc::new(FontData::from_static(data)));
        // the default fonts after it, for signs it lacks
        let mut family = vec![name.to_string()];
        family.extend(f.families[&FontFamily::Proportional].iter().cloned());
        f.families.insert(FontFamily::Name(name.into()), family);
    }
    let book = f.families[&FontFamily::Name("book".into())].clone();
    f.families.insert(FontFamily::Proportional, book);
    ctx.set_fonts(f);
    ctx.options_mut(|o| o.zoom_with_keyboard = false); // those keys are for the pedals
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.visuals.panel_fill = GROUND;
        s.visuals.window_fill = Color32::from_rgb(0x23, 0x23, 0x25);
        s.visuals.override_text_color = Some(INK);
        s.visuals.selection.bg_fill = Color32::from_rgb(0x7a, 0x5a, 0x1e);
        s.interaction.selectable_labels = false;
        s.spacing.button_padding = vec2(10.0, 4.0);
        s.spacing.item_spacing = vec2(8.0, 6.0);
        for (t, z) in [(egui::TextStyle::Body, 15.0), (egui::TextStyle::Button, 15.0), (egui::TextStyle::Small, 13.0)] { s.text_styles.insert(t, FontId::proportional(z)); }
    });
}

fn medium(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, FontFamily::Name("medium".into())))
}
fn dim(text: impl Into<String>) -> RichText {
    RichText::new(text).color(DIM).size(13.5)
}
fn go(text: &str) -> Button<'_> {
    Button::new(medium(text, 15.0).color(Color32::from_rgb(0x1a, 0x14, 0x08))).fill(AMBER)
}
fn ms(samples: u32, rate: f64) -> f64 {
    samples as f64 / rate * 1e3
}
fn db(x: f32) -> String {
    if x <= FLOOR { "silent".into() } else { format!("{x:.0} dB") }
}

impl Window {
    pub fn new(rig: Rig) -> Self {
        let page = match rig.silence { Some(Silence::First | Silence::Unasked) => Some(Page::First), Some(Silence::Refused) => Some(Page::Refused), _ => None };
        let mut w = Self {
            rig, board: Board::default(), page, drawer: false, drawn: false, menu: false, said: None, input: Vec::new(), output: Meter::default(), clipped: None, held: None, load: (0.0, 0.0, Instant::now()), late: (0, None),
            wanted: false, card: None, looked: Instant::now(),
        };
        if w.rig.settings.input.is_none() { w.propose() }
        w
    }

    /// Fills in an interface that the program knows, and its outputs if it has any. Among others nobody but the player can tell the guitar's from a keyboard's.
    fn propose(&mut self) {
        let all = &self.rig.devices;
        let Some(i) = all.iter().find(|d| !d.inputs.is_empty() && !d.whole && Level::of(d).is_some()) else { return };
        let o = (!i.outputs.is_empty()).then(|| i.id.clone());
        self.rig.choose(Some(i.id.clone()), o);
    }

    fn say(&mut self, text: impl Into<String>, undo: bool) {
        self.said = Some((text.into(), Instant::now(), undo));
    }

    /// The slowest block of the last second, against the time it has.
    pub fn load(&self) -> f32 {
        self.load.0.max(self.load.1)
    }

    /// One look at everything. `frame` is missing in tests: the panels then work, but have no pictures.
    pub fn show(&mut self, ctx: &Context, frame: Option<&mut eframe::Frame>) {
        self.rig.tick();
        self.listen(ctx);
        // one after the other, so that each is read
        if self.said.is_none() && !self.rig.news.is_empty() { let n = self.rig.news.remove(0); self.say(n, false) }
        self.keys(ctx);

        let edge = egui::Frame::new().fill(GROUND).inner_margin(egui::Margin::symmetric(12, 8));
        egui::TopBottomPanel::top("bar").frame(edge).show_separator_line(false).show(ctx, |ui| self.bar(ui));
        self.note(ctx);
        // the drawer and a pedal shown large take each other's room, so the later one has it
        if self.drawer && self.board.large.is_some() { if self.drawn { self.drawer = false } else { self.board.large = None } }
        self.drawn = self.drawer;
        let mut drawer = None;
        let mut frame = frame;
        if self.drawer {
            let over = self.board.in_hand() && ctx.pointer_latest_pos().is_some_and(|m| m.y > ctx.screen_rect().max.y - DRAWER + 16.0);
            let fill = if over { Color32::from_rgb(0x3a, 0x2c, 0x12) } else { Color32::from_rgb(0x1f, 0x1f, 0x21) };
            let r = egui::TopBottomPanel::bottom("drawer").exact_height(DRAWER).frame(egui::Frame::new().fill(fill).inner_margin(egui::Margin::symmetric(14, 8)))
                .show_separator_line(false).show(ctx, |ui| self.cards(ui, frame.as_deref_mut()));
            drawer = Some(r.response.rect);
        }
        let end = egui::Frame::new().fill(GROUND).inner_margin(egui::Margin::symmetric(8, 8));
        egui::SidePanel::left("amplifier").exact_width(END).resizable(false).frame(end).show_separator_line(false).show(ctx, |ui| self.amplifier(ui));
        egui::SidePanel::right("guitar").exact_width(END).resizable(false).frame(end).show_separator_line(false).show(ctx, |ui| self.guitar(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(GROUND).inner_margin(egui::Margin { bottom: 8, ..Default::default() })).show(ctx, |ui| {
            let view = ui.available_rect_before_wrap();
            let said = self.board.show(ui, &mut self.rig, frame.as_deref_mut(), drawer);
            // with the drawer still open, at the next look
            if self.drawer { if self.board.large.is_some() { ctx.request_repaint() } } else { self.board.enlarged(ui.ctx(), &mut self.rig, frame, view) }
            if let Some(n) = said.hidden { self.say(format!("{n} is off the board. Its settings are kept."), true) }
            if self.rig.order.on.is_empty() && !self.board.in_hand() {
                let at = Rect::from_center_size(view.center() + vec2(0.0, 40.0), vec2(480.0, 90.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(Layout::top_down(Align::Center)), |ui| {
                    ui.label("Nothing is on the board: the guitar goes straight to the amplifier.");
                    ui.add_space(6.0);
                    if ui.add(go("Add a pedal")).clicked() { self.drawer = true }
                });
            }
        });
        self.toast(ctx);
        self.pages(ctx);
        // the sound is off while it listens, and comes back with the page it was asked for on
        if !matches!(self.page, Some(Page::First | Page::Sound)) && (self.rig.measuring.is_some() || self.rig.found.is_some()) { self.rig.stop_measuring() }
        // for the meters and lamps
        ctx.request_repaint_after(Duration::from_millis(if ctx.input(|i| i.focused) { 33 } else { 100 }));
    }

    /// Reads the meters, and waits for the system's answer about the input.
    fn listen(&mut self, ctx: &Context) {
        let dt = ctx.input(|i| i.stable_dt).min(0.2);
        let (n, chosen) = (self.rig.device(&self.rig.settings.input).map_or(0, |d| d.inputs.len()).min(crate::chain::INPUTS), self.rig.channel() as usize);
        self.input.resize(n, Meter::default());
        let guitar = self.rig.guitar();
        for (i, m) in self.input.iter_mut().enumerate() { m.hear(if i == chosen { guitar } else { self.rig.link.inputs[i].take() }, dt) }
        self.output.hear(self.rig.link.output.take(), dt);
        let over = 20.0 * self.rig.link.over.take().max(1.0).log10();
        if over > 0.5 && self.held.is_none_or(|(h, t)| over > h || t.elapsed() > HELD) { self.held = Some((over, Instant::now())) }
        if self.held.is_some_and(|h| h.1.elapsed() > HELD) { self.held = None }
        if guitar >= 0.99 { self.clipped = Some(Instant::now()) }
        if self.clipped.is_some_and(|t| t.elapsed() > CLIP) { self.clipped = None }

        self.load.0 = self.load.0.max(self.rig.link.load.take());
        if self.load.2.elapsed() > Duration::from_secs(1) { self.load = (0.0, self.load.0, Instant::now()) }
        let late = self.rig.late();
        if late > self.late.0 { self.late.1 = Some(Instant::now()) }
        self.late.0 = late;

        let silence = self.rig.silence.clone();
        if self.looked.elapsed() > Duration::from_millis(300) {
            self.looked = Instant::now();
            if self.page == Some(Page::Refused) && self.rig.allowed() == Allowed::Yes { self.page = None }
            if self.wanted && self.rig.allowed() == Allowed::No { (self.wanted, self.page) = (false, Some(Page::Refused)) }
            if matches!(silence, Some(Silence::Unasked)) && self.rig.allowed() == Allowed::Yes { self.rig.open() }
        }
        if self.wanted && self.rig.can_sound() { self.wanted = false }
    }

    fn keys(&mut self, ctx: &Context) {
        let command = |k: Key, shift: bool| ctx.input_mut(|i| i.consume_key(if shift { Modifiers::COMMAND | Modifiers::SHIFT } else { Modifiers::COMMAND }, k));
        if let Some(p) = &self.page {
            if ctx.input(|i| i.key_pressed(Key::Escape)) && *p != Page::Refused { self.page = None }
            return;
        }
        // that may move and size the pedals, and a knob in the hand would jump
        let held = self.board.held();
        if command(Key::Z, true) && !held { self.rig.redo() }
        if command(Key::Z, false) && !held { self.rig.undo() }
        if command(Key::S, true) { self.name_it() }
        if command(Key::S, false) { self.save() }
        if self.board.in_hand() || ctx.wants_keyboard_input() { return }
        // a key that is held down goes on selecting and sizing, and does everything else once
        let goes_on = |k: Key, shift: bool| match k { Key::ArrowLeft | Key::ArrowRight => !shift, Key::Minus | Key::Plus | Key::Equals => true, _ => false };
        let pressed: Vec<(Key, bool)> = ctx.input(|i| i.events.iter().filter_map(|e| match e {
            egui::Event::Key { key, pressed: true, modifiers: m, repeat, .. } if !m.command && !m.alt && (!repeat || goes_on(*key, m.shift)) => Some((*key, m.shift)),
            _ => None,
        }).collect());
        let chosen = self.board.large.or(self.board.selected);
        for (key, shift) in pressed {
            match key {
                // with a knob in the hand only the sound and the switches
                Key::Space | Key::M | Key::Num1 | Key::Num2 | Key::Num3 | Key::Num4 | Key::Num5 | Key::Num6 | Key::Num7 | Key::Num8 | Key::Num9 if held => {}
                _ if held => continue,
                _ => {}
            }
            match key {
                Key::ArrowLeft | Key::ArrowRight => {
                    let by = if key == Key::ArrowLeft { 1 } else { -1 };
                    match chosen {
                        Some(id) if shift => { self.rig.shift(id, by); self.board.by_keys = true }
                        _ => {
                            let large = self.board.large.is_some();
                            self.board.by_keys |= large;
                            self.board.select(by);
                            if large && let Some(id) = self.board.selected { self.board.enlarge(id) }
                        }
                    }
                }
                Key::Space => if let Some(id) = chosen { self.rig.step_on(id) },
                // a pedal's own menu would come back after the large view
                Key::Enter if ctx.is_context_menu_open() => {}
                Key::Enter => if self.board.large.take().is_none() && let Some(id) = chosen { self.board.enlarge(id) },
                Key::H | Key::Backspace | Key::Delete => if let Some(id) = chosen { self.hide(id) },
                Key::A => self.drawer = !self.drawer,
                Key::M => self.rig.sound(self.rig.silence.is_some()),
                Key::Minus => self.board.resize(Some(1.0 / 1.15)),
                Key::Plus | Key::Equals => self.board.resize(Some(1.15)),
                Key::Num0 => self.board.resize(None),
                Key::Escape => if self.rig.learning.take().is_none() && self.board.large.take().is_none() { self.drawer = false },
                k => if let Some(id) = k.name().parse::<usize>().ok().filter(|n| (1..=9).contains(n)).and_then(|n| self.rig.order.on.get(n - 1)) { self.rig.step_on(*id) },
            }
        }
    }

    fn hide(&mut self, id: u32) {
        let name = self.rig.item(id).map(|i| i.kind.name());
        // the next one is then the one the keys are for
        let next = self.rig.order.on.iter().position(|i| *i == id).and_then(|i| self.rig.order.on.get(i + 1).or(self.rig.order.on.get(i.wrapping_sub(1)))).copied();
        self.rig.hide(id);
        self.board.selected = next;
        if let Some(n) = name { self.say(format!("{n} is off the board. Its settings are kept."), true) }
    }

    // --- files

    fn save(&mut self) {
        match self.rig.settings.board.clone() {
            Some(n) => { self.rig.save_board(&n); self.say("Saved", false) }
            None => self.name_it(),
        }
    }
    fn name_it(&mut self) {
        let free = (1..).map(|n| format!("Board {n}")).find(|n| self.rig.same_board(n).is_none()).unwrap();
        self.page = Some(Page::Name(free));
    }
    /// Whether opening another board would lose something.
    fn unsaved(&self) -> bool {
        self.rig.changed() || self.rig.settings.board.is_none() && !self.rig.order.on.is_empty()
    }
    fn leave_for(&mut self, board: Option<String>) {
        self.page = None;
        match board { Some(n) => self.rig.open_board(&n), None => self.rig.new_board() }
        self.board.asked = None;
    }

    // --- around the board

    fn bar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let name = self.rig.settings.board.clone().unwrap_or("Board without a name".into());
            let title = format!("{name}{}  ⏷", if self.rig.changed() { " (changed)" } else { "" });
            // egui itself tells it only when the menu closes
            let mut seen = false;
            ui.menu_button(title, |ui| {
                seen = true;
                ui.set_min_width(220.0);
                let all = self.rig.boards();
                let mut open = None;
                egui::ScrollArea::vertical().min_scrolled_height(340.0).max_height(340.0).show(ui, |ui| for n in &all {
                    let here = self.rig.settings.board.as_ref() == Some(n);
                    if ui.selectable_label(here, n).clicked() { open = Some(Some(n.clone())) }
                });
                if !all.is_empty() { ui.separator(); }
                if ui.add(Button::new("Save").shortcut_text(KEYS[0])).clicked() { self.save(); ui.close_menu() }
                if ui.add(Button::new("Save as a new board").shortcut_text(KEYS[1])).clicked() { self.name_it(); ui.close_menu() }
                if ui.button("New, empty board").clicked() { open = Some(None) }
                if let Some(n) = &self.rig.settings.board && ui.button(format!("Delete \"{n}\"")).clicked() { self.page = Some(Page::Delete(n.clone())); ui.close_menu() }
                if let Some(to) = open {
                    if self.unsaved() { self.page = Some(Page::Leave(to)) } else { self.leave_for(to) }
                    ui.close_menu();
                }
            });
            self.board.menu = std::mem::replace(&mut self.menu, seen) || seen;
            let (undo, redo) = self.rig.can_undo();
            if ui.add_enabled(undo, Button::new("Undo")).on_hover_text(format!("Undo ({})", KEYS[2])).clicked() { self.rig.undo() }
            if ui.add_enabled(redo, Button::new("Redo")).on_hover_text(format!("Redo ({})", KEYS[3])).clicked() { self.rig.redo() }
            let n = self.rig.order.hidden.len();
            let add = if n > 0 { format!("Add a pedal ({n} hidden)") } else { "Add a pedal".into() };
            if ui.add(Button::new(add).selected(self.drawer)).on_hover_text("All effects (A)").clicked() { self.drawer = !self.drawer }
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(6.0);
            let s = self.board.scale();
            if ui.add_enabled(s > crate::place::LEAST + 0.001, Button::new("−")).on_hover_text("Smaller pedals, so that more are in view (−)").clicked() { self.board.resize(Some(1.0 / 1.15)) }
            if ui.add(Button::new("Fit").selected(self.board.asked.is_none())).on_hover_text("As large as the window has room for (0)").clicked() { self.board.resize(None) }
            if ui.add_enabled(s < crate::place::BIG - 0.001, Button::new("+")).on_hover_text("Larger pedals (+)").clicked() { self.board.resize(Some(1.15)) }
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Sound settings").clicked() { self.page = Some(Page::Sound) }
                if self.rig.delay().is_none() { return }
                // A narrow window keeps the number, then has the bar, then the delay.
                let room = ui.available_width();
                let load = self.load();
                let c = if load > 0.85 { RED } else if load > 0.6 { AMBER } else { GREEN };
                let tip = "How much of each block's time the pedals take: the slowest block of the last second. It crackles near 100 %. Pedals that are off cost nothing.";
                ui.label(dim(if load > 1.0 { "over 100 %".into() } else { format!("{:.0} %", load * 100.0) })).on_hover_text(tip);
                if room < 220.0 { return }
                let (r, _) = ui.allocate_exact_size(vec2(80.0, 7.0), Sense::hover());
                ui.painter().rect_filled(r, 4.0, Color32::BLACK);
                ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(r.width() * load.min(1.0), r.height())), 4.0, c);
                ui.label(dim("Load")).on_hover_text(tip);
                if room < 410.0 { return }
                if let Some((text, tip)) = self.delay() { ui.label(dim(text)).on_hover_text(tip); }
            });
        });
    }

    fn delay(&self) -> Option<(String, String)> {
        let (d, pedals, rate) = self.rig.delay()?;
        let all = ms(d.input + d.output + d.blocks + pedals, rate);
        let tip = format!(
            "The interface's input {:.1} ms, two blocks of {} samples and what the device keeps in hand {:.1} ms, its output {:.1} ms, the pedals {:.1} ms.\n\
             The device says so itself, and some say less than is true.",
            ms(d.input, rate), self.rig.frames().unwrap_or(0), ms(d.blocks, rate), ms(d.output, rate), ms(pedals, rate),
        );
        Some((format!("{all:.1} ms from string to speaker"), tip))
    }

    /// Why there is no sound, and what to do about it; or that the board is too much.
    fn note(&mut self, ctx: &Context) {
        #[derive(Clone, Copy)]
        enum Do { Settings, On, Block(u32), Why, Again }
        let (mut text, mut doing): (String, Vec<(String, Do)>) = (String::new(), Vec::new());
        let settings = || ("Sound settings".to_string(), Do::Settings);
        let input = self.rig.device(&self.rig.settings.input).map_or("The input".into(), |d| d.name.clone());
        match &self.rig.silence {
            Some(Silence::Microphone) => {
                text = "The sound is off: the input is this computer's own microphone, and through loudspeakers that howls. Choose an interface, or put headphones on.".into();
                doing = vec![settings(), ("I wear headphones: turn it on".into(), Do::On)];
            }
            Some(Silence::OwnMix) => {
                text = format!("The sound is off: input {} of {input} is the mixer's own output, not your guitar. Our sound would come back in there and howl.", self.rig.channel() + 1);
                doing = vec![("Choose the guitar's channel".into(), Do::Settings)];
            }
            Some(Silence::Howled) => {
                text = "The sound went off because our own sound was coming back at the input and growing. With a mixer, choose the guitar's own channel, not the main mix. With a microphone, use headphones.".into();
                doing = vec![settings(), ("Turn the sound on".into(), Do::On)];
            }
            Some(Silence::NoChannel(n)) => {
                text = format!("{input} has no input {n} now, where the guitar was. The sound stays off until you choose another.");
                doing = vec![("Choose the input".into(), Do::Settings)];
            }
            Some(Silence::Gone(name)) => {
                text = format!("{name} is gone. Nothing plays, and the board waits. It goes on by itself when the device is back.");
                doing = vec![("Choose another".into(), Do::Settings)];
            }
            Some(Silence::Refused) => {
                text = "The system doesn't let this program hear the guitar. The board works, without sound.".into();
                doing = vec![("What to do".into(), Do::Why)];
            }
            Some(Silence::First | Silence::Unasked) => {
                text = "The guitar isn't connected yet.".into();
                doing = vec![("Connect it".into(), Do::Settings)];
            }
            Some(Silence::Trouble(e)) => {
                text = trouble(e);
                doing = vec![settings()];
                if !self.rig.tries() { doing.insert(0, ("Try again".into(), Do::Again)) }
            }
            _ => if let Some(e) = &self.rig.unsaved { text = e.clone() }
            else if self.late.1.is_some_and(|t| t.elapsed() < Duration::from_secs(8)) && self.load() > 0.7 {
                text = "This board needs more time than one core has, so it crackles. Turn a pedal off, or take a longer block.".into();
                let now = self.rig.frames().unwrap_or(64);
                if let Some(b) = BLOCKS.into_iter().find(|b| *b > now) { doing.push((format!("Blocks of {b} samples"), Do::Block(b))) }
            },
        }
        if text.is_empty() || self.page.is_some() { return }
        let frame = egui::Frame::new().fill(Color32::from_rgb(0x3a, 0x2c, 0x12)).inner_margin(egui::Margin::symmetric(14, 7));
        let mut done = None;
        egui::TopBottomPanel::top("note").frame(frame).show_separator_line(false).show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(text);
                for (t, d) in &doing { if ui.button(t).clicked() { done = Some(*d) } }
            });
        });
        match done {
            Some(Do::Settings) => self.page = Some(if self.rig.settings.started { Page::Sound } else { Page::First }),
            Some(Do::On) => self.rig.sound(true),
            Some(Do::Block(b)) => self.rig.choose_frames(b),
            Some(Do::Why) => self.page = Some(Page::Refused),
            Some(Do::Again) => self.rig.try_again(),
            None => {}
        }
    }

    fn amplifier(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.label(medium("AMPLIFIER", 13.0));
            let pair = self.rig.pair();
            let name = self.rig.device(&self.rig.settings.output).map_or("No output".into(), |d| format!("{}, {} and {}", d.name, pair[0] + 1, pair[1] + 1));
            ui.label(dim(name).size(12.5));
            let high = (ui.available_height() - 148.0).max(60.0);
            let r = meter(ui, high, self.output);
            r.on_hover_text("What goes to the amplifier");
            match self.held {
                Some((over, _)) => ui.label(dim(format!("held {over:.0} dB")).color(AMBER)),
                None => ui.label(dim(db(self.output.top))),
            }.on_hover_text("The pedals may give more than 1 volt. Then the sound is held at that, so that nothing louder than the volume comes out.");
            let mut v = self.rig.volume().max(FLOOR);
            ui.spacing_mut().slider_width = END - 20.0;
            let s = ui.add(Slider::new(&mut v, FLOOR..=0.0).show_value(false));
            if s.double_clicked() { v = QUIET }
            if s.changed() || s.double_clicked() { self.rig.set_volume(v) }
            s.on_hover_text("Volume: the loudest that can come out. It starts at −12 dB every time.");
            ui.label(dim(if v <= FLOOR { "off".into() } else { format!("{v:.0} dB") }));
            let on = self.rig.silence.is_none();
            ui.label(medium(if on && self.rig.measuring.is_some() { "Off while it listens" } else if on { "Sound is on" } else { "Sound is off" }, 13.0));
            let words = medium(if on { "Turn off" } else { "Turn on" }, 13.0);
            let b = if on { Button::new(words) } else { Button::new(words.color(Color32::from_rgb(0x1a, 0x14, 0x08))).fill(AMBER) };
            if ui.add_enabled(on || self.rig.can_sound(), b.min_size(vec2(END - 18.0, 0.0))).on_hover_text("Turns the sound on or off (M)").clicked() { self.rig.sound(!on) }
        });
    }

    fn guitar(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.label(medium("GUITAR", 13.0));
            let c = self.rig.channel() as usize;
            let name = self.rig.device(&self.rig.settings.input).map_or("No input".into(), |d| format!("{}, {}", d.name, channel(&d.inputs, c)));
            ui.label(dim(name).size(12.5));
            let m = self.input.get(c).copied().unwrap_or_default();
            let high = (ui.available_height() - 74.0).max(60.0);
            meter(ui, high, m).on_hover_text("The level at the interface, before anything else. That is where it clips.");
            ui.label(dim(db(m.top)));
            let clip = self.clipped.is_some();
            let (text, fill, ink) = if clip { ("Too loud: turn the gain down", RED, Color32::WHITE) } else { ("OK", RAISED, DIM) };
            let b = Button::new(RichText::new(text).size(12.0).color(ink)).fill(fill).wrap().min_size(vec2(END - 18.0, 34.0));
            if ui.add(b).on_hover_text("Lights for three seconds when the interface's input is full").clicked() { self.clipped = None }
        });
    }

    fn toast(&mut self, ctx: &Context) {
        let Some((text, since, undo)) = &self.said else { return };
        let stays = if text.len() > 60 { 2 * SAY } else { SAY };
        if since.elapsed() > stays { self.said = None; return }
        let (mut undone, mut closed) = (false, false);
        let above = if self.drawer { -DRAWER - 16.0 } else { -24.0 };
        egui::Area::new(Id::new("toast")).anchor(Align2::CENTER_BOTTOM, vec2(0.0, above)).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::new().fill(Color32::from_rgb(0x0c, 0x0c, 0x0d)).stroke(Stroke::new(1.0_f32, EDGE)).corner_radius(8).inner_margin(egui::Margin::symmetric(14, 7)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(text);
                    if *undo { undone = ui.button("Undo").clicked() } else { closed = ui.button("Close").clicked() }
                });
            });
        });
        if undone { self.rig.undo() }
        if undone || closed { self.said = None }
    }

    /// The drawer: pedals that are off the board first, then one card for every kind.
    fn cards(&mut self, ui: &mut Ui, frame: Option<&mut eframe::Frame>) {
        if !self.board.gallery(ui.ctx(), frame) { ui.ctx().request_repaint() }
        ui.horizontal(|ui| {
            ui.label(medium(if self.rig.order.hidden.is_empty() { "All pedals" } else { "Off the board, and all pedals" }, 15.0));
            ui.label(dim("Click, or drag one to its place. Drag a pedal down here to hide it."));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| if ui.small_button("Close").clicked() { self.drawer = false });
        });
        let mouse = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        let mut clicked = None;
        // a mouse wheel turns only one way
        ui.style_mut().always_scroll_the_only_direction = true;
        egui::ScrollArea::horizontal().auto_shrink(false).drag_to_scroll(false).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                let hidden: Vec<(u32, &'static Kind)> = self.rig.order.hidden.iter().filter_map(|h| Some((h.0, self.rig.item(h.0)?.kind))).collect();
                for (id, kind) in hidden {
                    if let Some(c) = self.card(ui, kind, "Put it back, as it was", true, Err(id)) { clicked = Some(c) }
                }
                for kind in pedals::ALL {
                    let n = self.rig.order.on.iter().filter(|i| self.rig.item(**i).is_some_and(|i| std::ptr::eq(i.kind, kind))).count();
                    let text = if n > 0 { format!("Add another ({n} on)") } else { "Add".into() };
                    if let Some(c) = self.card(ui, kind, &text, false, Ok(kind)) { clicked = Some(c) }
                }
            });
        });
        if let Some((what, from)) = self.card && let Some(m) = mouse.0 {
            if !mouse.1 { self.card = None }
            // out of the drawer, or far enough along it
            else if m.y < from.y - 8.0 || (m.x - from.x).abs() > 14.0 {
                self.card = None;
                self.board.take_up(&mut self.rig, what);
            }
        }
        match clicked {
            Some(Ok(kind)) => {
                let at = self.rig.order.on.len();
                if let Some(id) = self.rig.add(kind, at) { self.board.selected = Some(id) } else { self.say("The board is full.", false) }
            }
            Some(Err(id)) => { self.rig.show(id, None); self.board.selected = Some(id) }
            None => {}
        }
    }

    fn card(&mut self, ui: &mut Ui, kind: &'static Kind, below: &str, hidden: bool, what: Result<&'static Kind, u32>) -> Option<Result<&'static Kind, u32>> {
        let (r, response) = ui.allocate_exact_size(vec2(CARD.x + 16.0, 192.0), Sense::click_and_drag());
        let (fill, edge) = if hidden { (Color32::from_rgb(0x2f, 0x27, 0x18), Color32::from_rgb(0x7a, 0x5a, 0x1e)) } else { (Color32::from_rgb(0x29, 0x29, 0x2b), EDGE) };
        let p = ui.painter();
        p.rect(r, 6.0, fill, Stroke::new(1.0_f32, if response.hovered() { AMBER } else { edge }), StrokeKind::Inside);
        let i = pedals::ALL.iter().position(|k| std::ptr::eq(k, kind)).unwrap_or(0);
        self.board.card(p, Rect::from_min_size(r.min + vec2(8.0, 8.0), CARD), i);
        p.text(r.min + vec2(8.0, 100.0), Align2::LEFT_TOP, kind.name(), FontId::new(14.0, FontFamily::Name("medium".into())), INK);
        let g = p.layout(kind.based_on(), FontId::proportional(12.0), INK, r.width() - 14.0);
        p.galley(r.min + vec2(8.0, 118.0), g, INK);
        p.text(pos2(r.min.x + 8.0, r.max.y - 7.0), Align2::LEFT_BOTTOM, below, FontId::proportional(12.0), if hidden { AMBER } else { DIM });
        let response = response.on_hover_text(kind.about());
        if response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) && let Some(m) = response.interact_pointer_pos() { self.card = Some((what, m)) }
        response.clicked().then_some(what)
    }

    // --- pages

    fn pages(&mut self, ctx: &Context) {
        let Some(page) = self.page.clone() else { return };
        let room = ctx.screen_rect().size() - vec2(60.0, 60.0);
        let r = egui::Modal::new(Id::new("page")).backdrop_color(Color32::from_black_alpha(200)).frame(
            egui::Frame::new().fill(GROUND).stroke(Stroke::new(1.0_f32, EDGE)).corner_radius(12).inner_margin(24),
        ).show(ctx, |ui| {
            ui.set_width(600.0_f32.min(room.x));
            egui::ScrollArea::vertical().min_scrolled_height(room.y - 48.0).max_height(room.y - 48.0).show(ui, |ui| match page {
                Page::First => self.sound_page(ui, true),
                Page::Sound => self.sound_page(ui, false),
                Page::Refused => self.refused(ui),
                Page::Name(name) => self.naming(ui, name),
                Page::Leave(to) => self.leaving(ui, to),
                Page::Delete(name) => self.deleting(ui, name),
            });
        });
        if r.backdrop_response.clicked() && !matches!(self.page, Some(Page::First | Page::Refused)) { self.page = None }
    }

    fn sound_page(&mut self, ui: &mut Ui, first: bool) {
        ui.label(medium(if first { "Plug the guitar in" } else { "Sound settings" }, 22.0));
        ui.label(if first { "Use the instrument input of an audio interface or a mixer (INST or Hi-Z), and listen on the same device." } else { "After another device is chosen the sound is off until you turn it on." });
        ui.add_space(8.0);
        egui::Grid::new("sound").num_columns(2).spacing(vec2(14.0, 10.0)).min_col_width(130.0).show(ui, |ui| {
            self.devices(ui);
            self.channels(ui);
            self.outputs(ui);
            self.block(ui);
            self.level(ui);
            if !self.rig.midi.keyboards.is_empty() { self.midi(ui) }
        });
        ui.add_space(6.0);
        if let Some(Silence::Trouble(e)) = self.rig.silence.clone() {
            ui.label(medium(trouble(&e), 14.0).color(AMBER));
            if !self.rig.tries() && ui.button("Try again").clicked() { self.rig.try_again() }
            ui.add_space(6.0);
        }
        ui.label(dim(self.explain()));
        ui.add_space(10.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if !first && self.rig.settings.started {
                if ui.add(go("Done")).clicked() { self.page = None }
                if self.rig.silence.is_some() && self.rig.can_sound() && ui.button("Turn the sound on").clicked() { self.rig.sound(true) }
                return;
            }
            let ready = self.rig.settings.input.is_some() && self.rig.settings.output.is_some();
            if self.rig.allowed() == Allowed::Unasked {
                let b = ui.add_enabled(ready && !self.wanted, go(if self.wanted { "Waiting for your answer" } else { "Let the guitar in" }));
                if b.on_hover_text("The system asks whether this program may use the microphone. To it, every sound input is one.").clicked() {
                    self.wanted = true;
                    self.rig.ask();
                }
            } else if ui.add_enabled(self.rig.can_sound(), go("Turn the sound on")).clicked() {
                self.rig.sound(true);
                self.page = None;
            }
            if ui.button("Later").clicked() { self.page = None }
        });
    }

    fn devices(&mut self, ui: &mut Ui) {
        ui.label(dim("Guitar comes in at"));
        let (mut i, mut o) = (self.rig.settings.input.clone(), self.rig.settings.output.clone());
        let name = |w: &Self, id: &Option<String>| match (w.rig.device(id), id) {
            (Some(d), _) => d.name.clone(),
            (None, Some(id)) => format!("{} (gone)", w.rig.settings.names.get(id).unwrap_or(id)),
            _ => "Choose".into(),
        };
        ComboBox::from_id_salt("input").width(330.0).selected_text(name(self, &i)).show_ui(ui, |ui| for d in self.rig.devices.iter().filter(|d| !d.inputs.is_empty()) {
            let n = d.inputs.len();
            let name = if d.unread { d.name.clone() } else { format!("{} ({n} input{})", d.name, if n == 1 { "" } else { "s" }) };
            if ui.selectable_label(i.as_ref() == Some(&d.id), name).clicked() {
                // as quick as it gets: the same interface for both, if it can
                o = self.rig.partner(d, &i, &o);
                i = Some(d.id.clone());
            }
        });
        ui.end_row();
        ui.label(dim("Sound goes to"));
        ComboBox::from_id_salt("output").width(330.0).selected_text(name(self, &o)).show_ui(ui, |ui| for d in self.rig.devices.iter().filter(|d| !d.outputs.is_empty()) {
            if ui.selectable_label(o.as_ref() == Some(&d.id), &d.name).clicked() {
                i = self.rig.source(d, &i);
                o = Some(d.id.clone());
            }
        });
        ui.end_row();
        if (&i, &o) != (&self.rig.settings.input, &self.rig.settings.output) { self.rig.choose(i, o) }
    }

    /// Every input with its level, so that the guitar's shows itself.
    fn channels(&mut self, ui: &mut Ui) {
        let Some(d) = self.rig.device(&self.rig.settings.input).cloned() else { return };
        if d.inputs.len() < 2 { return }
        ui.label(dim("The guitar's input")).on_hover_text("Play, and choose the one that moves.");
        let (chosen, mut pick) = (self.rig.channel() as usize, None);
        ui.vertical(|ui| {
            egui::ScrollArea::vertical().id_salt("channels").min_scrolled_height(176.0).max_height(176.0).show(ui, |ui| for c in 0..d.inputs.len() {
                let (r, response) = ui.allocate_exact_size(vec2(430.0_f32.min(ui.available_width()), 22.0), Sense::click());
                let p = ui.painter();
                if c == chosen || response.hovered() { p.rect(r, 4.0, if c == chosen { Color32::from_rgb(0x3a, 0x2c, 0x12) } else { RAISED }, Stroke::new(1.0_f32, if c == chosen { AMBER } else { EDGE }), StrokeKind::Inside); }
                let own = levels::own_mix(&d, c);
                p.text(pos2(r.min.x + 8.0, r.center().y), Align2::LEFT_CENTER, channel(&d.inputs, c), FontId::proportional(14.0), if own { DIM } else { INK });
                if own { p.text(pos2(r.max.x - 120.0, r.center().y), Align2::RIGHT_CENTER, "the mixer's own output", FontId::proportional(12.5), DIM); }
                let bar = Rect::from_min_max(pos2(r.max.x - 110.0, r.center().y - 4.0), pos2(r.max.x - 8.0, r.center().y + 4.0));
                level_bar(p, bar, self.input.get(c).copied().unwrap_or_default(), true);
                if response.clicked() { pick = Some(c as u32) }
            });
        });
        ui.end_row();
        if let Some(c) = pick { self.rig.choose_channel(c) }
    }

    fn outputs(&mut self, ui: &mut Ui) {
        let Some(d) = self.rig.device(&self.rig.settings.output).cloned() else { return };
        if d.outputs.len() < 3 { return }
        ui.label(dim("Left and right"));
        let mut pair = self.rig.pair();
        ui.horizontal(|ui| for (k, side) in pair.iter_mut().enumerate() {
            ComboBox::from_id_salt(("side", k)).width(156.0).selected_text(channel(&d.outputs, *side as usize)).show_ui(ui, |ui| for c in 0..d.outputs.len() {
                ui.selectable_value(side, c as u32, channel(&d.outputs, c));
            });
        });
        ui.end_row();
        if pair != self.rig.pair() { self.rig.choose_pair(pair) }
    }

    fn block(&mut self, ui: &mut Ui) {
        ui.label(dim("Block"));
        let now = self.rig.block();
        let mut to = now;
        let rate = self.rig.delay().map_or(48000.0, |d| d.2);
        ui.horizontal(|ui| {
            ComboBox::from_id_salt("block").width(156.0).selected_text(format!("{now} samples")).show_ui(ui, |ui| for b in BLOCKS {
                ui.selectable_value(&mut to, b, format!("{b} samples: {:.1} ms twice", ms(b, rate)));
            });
            if self.rig.has_panel() && ui.button("Driver's settings").on_hover_text("The window that the interface's maker gives. Some drivers take their block only from there.").clicked() { self.rig.show_panel() }
            if let Some((text, tip)) = self.delay() { ui.label(dim(text)).on_hover_text(tip); }
        });
        ui.end_row();
        if to != now { self.rig.choose_frames(to) }
    }

    fn level(&mut self, ui: &mut Ui) {
        const OWN: &str = "Mixer or other interface";
        if self.rig.settings.input.is_none() { return }
        ui.label(dim("The interface is a"));
        let (now, told) = (self.rig.level(), self.rig.told_level().is_some());
        let (mut to, mut picked) = (now.clone(), false);
        let name = match &now { _ if !told => "Choose", Level::Known(n, _) => n.as_str(), Level::Own(_) => OWN };
        ComboBox::from_id_salt("level").width(330.0).selected_text(name).show_ui(ui, |ui| {
            for k in KNOWN { if ui.selectable_label(name == k.name, k.name).clicked() { (to, picked) = (Level::Known(k.name.into(), 0.0), true) } }
            if ui.selectable_label(name == OWN, OWN).clicked() { (to, picked) = (Level::Own(now.trim()), true) }
        });
        ui.end_row();
        match &mut to {
            _ if !told => return if picked { self.rig.choose_level(to) },
            Level::Known(name, gain) => {
                ui.label(dim("Gain set on it"));
                let least = KNOWN.iter().find(|k| k.name == name).and_then(|k| k.least);
                let mut shown = *gain + least.unwrap_or(0.0);
                ui.horizontal(|ui| {
                    if ui.add(Slider::new(&mut shown, least.unwrap_or(0.0)..=least.unwrap_or(0.0) + 40.0).step_by(1.0).suffix(" dB")).changed() { *gain = shown - least.unwrap_or(0.0) }
                    ui.label(dim(if least.is_some() { "as it shows it" } else { "above its lowest" }));
                });
            }
            Level::Own(trim) => {
                ui.label(dim("Level"));
                ui.vertical(|ui| {
                    self.by_playing(ui, now.trim());
                    ui.horizontal(|ui| {
                        ui.add(Slider::new(trim, levels::TRIM).step_by(0.1).suffix(" dB"));
                        ui.label(dim("by hand"));
                    });
                });
            }
        }
        ui.end_row();
        if to != now { self.rig.choose_level(to) }
    }

    /// Sets the level from the loudest chord. The player hears nothing meanwhile, sees what came of it, and takes it or not.
    fn by_playing(&mut self, ui: &mut Ui, now: f32) {
        let amber = |t: String| medium(t, 14.0).color(AMBER);
        let full = |x: f32| format!("{:.0} dB", 20.0 * x.max(1e-5).log10());
        if let Some((since, _)) = self.rig.measuring {
            ui.label(amber(if since.is_none() { "The sound is off. Play open chords as hard as you ever do." } else { "Go on, as hard as you ever do, for five seconds." }.into()));
            if ui.button("Cancel").clicked() { self.rig.stop_measuring() }
            return;
        }
        let again = match self.rig.found.clone() {
            None => "Set it by playing",
            Some(Found::Level(l, peak)) => {
                let by = l.trim() - now;
                ui.label(amber(format!("Your loudest chord came in at {}. That gives a level of {:.1} dB instead of {now:.1}: {:.1} dB {}.", full(peak), l.trim(), by.abs(), if by < 0.0 { "softer" } else { "louder" })));
                "Play again"
            }
            Some(Found::Soft(peak)) => {
                ui.label(amber(format!("The loudest was {}, too soft for a guitar played hard. Turn the gain up, or use an instrument input. The level stays as it is.", full(peak))));
                "Play again"
            }
            Some(Found::Full) => {
                ui.label(amber("The input was full. Turn the gain down on the interface. The level stays as it is.".into()));
                "Play again"
            }
        };
        ui.horizontal(|ui| {
            if matches!(self.rig.found, Some(Found::Level(..))) && ui.add(go("Use it")).clicked() { self.rig.take_found() }
            if ui.add_enabled(self.rig.can_sound(), Button::new(again)).on_hover_text("The sound is off while it listens.").clicked() { self.rig.measure() }
            if self.rig.found.is_some() && ui.button("Leave it").clicked() { self.rig.stop_measuring() }
        });
    }

    fn midi(&mut self, ui: &mut Ui) {
        ui.label(dim("MIDI pedals"));
        let all: Vec<(String, bool)> = self.rig.midi.keyboards.iter().map(|k| (k.name.clone(), !self.rig.settings.midi_off.contains(&k.name))).collect();
        ui.vertical(|ui| for (name, mut on) in all { if ui.checkbox(&mut on, &name).changed() { self.rig.listen(&name, on) } });
        ui.end_row();
    }

    /// What the choices mean.
    fn explain(&self) -> String {
        if self.rig.settings.input.is_none() { return "Choose where the guitar comes in first.".into() }
        let l = self.rig.level();
        let volts = 10.0_f32.powf(l.trim() / 20.0);
        let level = match &l {
            _ if self.rig.told_level().is_none() => "Choose the interface, or \"Mixer or other interface\" and then Set it by playing, so that the pedals get as many volts as from the guitar itself. Until then it counts as a Scarlett 2i2, which may be too soft or too loud.".into(),
            Level::Known(name, gain) => {
                let mut how = KNOWN.iter().find(|k| k.name == name).map_or("", |k| k.gain).to_string();
                if *gain > 0.0 { how += &format!(", and {gain:.0} dB more set here") }
                format!("Its loudest input stands for {volts:.2} volts at the first pedal, so every pedal is driven as hard as by the real guitar. That holds with {how}. If the guitar still clips there, turn its own volume down a little.")
            }
            Level::Own(_) => format!(
                "Its loudest input stands for {volts:.2} volts at the first pedal. Playing sets it so that your loudest chord is {} volts, about a hard open chord from a guitar's bridge pickup. That measures how you play, not the interface.",
                levels::HARD,
            ),
        };
        // what `windows.rs` does
        let whole = self.rig.device(&self.rig.settings.input).is_some_and(|d| d.whole);
        let level = if whole { format!("{level}\n\nThis is the interface's own ASIO driver, past Windows' sound system. It may keep the interface from other programs while the board is open.") }
            else if cfg!(windows) { format!("{level}\n\nWith short blocks, most devices play for this program alone. With blocks of 10 ms or longer, such as 512 samples at 48 kHz, other programs can play along. If your interface is also in the list as ASIO, that is its maker's own driver, and mostly the quickest.") }
            else { level };
        let mixer = self.rig.device(&self.rig.settings.input).is_some_and(|d| d.inputs.len() > 4);
        if mixer { format!("{level}\n\nA mixer: choose the guitar's own channel, not the main mix, or our sound comes back in and howls. Turn that channel's fader down on the mixer, or you hear the guitar twice.") } else { level }
    }

    fn refused(&mut self, ui: &mut Ui) {
        let windows = cfg!(windows);
        let system = if windows { "Windows" } else { "macOS" };
        ui.label(medium(format!("{system} keeps the guitar out"), 22.0));
        ui.label(format!("To {system} every sound input is a microphone, an audio interface too, and this program isn't allowed to use one."));
        ui.add_space(6.0);
        let steps = if windows {
            [
                "1.  Open Settings, Privacy & security, Microphone.",
                "2.  Turn on \"Microphone access\" and, further down, \"Let desktop apps access your microphone\".",
                "3.  Come back. The board goes on a moment later.",
            ]
        } else {
            [
                "1.  Open System Settings, Privacy & Security, Microphone.",
                "2.  Turn on Vintage Pedalboard.",
                "3.  Come back. If macOS offers to quit and reopen the program, accept: the board is saved.",
            ]
        };
        for t in steps { ui.label(t); }
        if self.rig.devices.iter().any(|d| d.whole) { ui.label("Or choose your interface's ASIO driver in the sound settings: Windows has no say over that."); }
        ui.add_space(6.0);
        ui.label(dim("It listens only while it is open. It records nothing but what you put on Tape-70, and sends nothing anywhere."));
        ui.add_space(10.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if ui.add(go(if windows { "Open Settings" } else { "Open System Settings" })).clicked() { self.rig.show_setting() }
            if ui.button("Look at the board without sound").clicked() { self.page = None }
        });
    }

    fn naming(&mut self, ui: &mut Ui, mut name: String) {
        ui.label(medium("Save as a new board", 22.0));
        let e = ui.add(egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY).char_limit(60));
        if !e.has_focus() && !e.lost_focus() { e.request_focus() }
        let (clean, enter) = (name.trim().to_string(), e.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)));
        let there = self.rig.same_board(&clean);
        if let Some(t) = &there { ui.label(RichText::new(format!("There is a board with this name, \"{t}\". Saving replaces it.")).color(AMBER)); }
        let there = there.is_some();
        ui.add_space(10.0);
        self.page = Some(Page::Name(name));
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if (ui.add_enabled(!clean.is_empty(), go(if there { "Replace it" } else { "Save" })).clicked() || enter && !there) && !clean.is_empty() {
                self.rig.save_board(&clean);
                self.page = None;
                self.say(format!("Saved as {clean}"), false);
            }
            if ui.button("Cancel").clicked() { self.page = None }
        });
    }

    fn leaving(&mut self, ui: &mut Ui, to: Option<String>) {
        ui.label(medium("This board has changes that aren't saved", 22.0));
        ui.label("Opening another one ends them.");
        ui.add_space(10.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if let Some(n) = self.rig.settings.board.clone() {
                if ui.add(go("Save, then open")).clicked() { self.rig.save_board(&n); self.leave_for(to.clone()) }
            } else if ui.add(go("Save it first")).clicked() { self.name_it() }
            if ui.button("Open without saving").clicked() { self.leave_for(to) }
            if ui.button("Cancel").clicked() { self.page = None }
        });
    }

    fn deleting(&mut self, ui: &mut Ui, name: String) {
        ui.label(medium(format!("Delete \"{name}\"?"), 22.0));
        ui.label("Its file is deleted. What is on the board now stays there.");
        ui.add_space(10.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if ui.add(go("Delete")).clicked() { self.rig.forget_board(&name); self.page = None }
            if ui.button("Cancel").clicked() { self.page = None }
        });
    }
}

/// "3" or "3, Vocal".
fn channel(names: &[String], c: usize) -> String {
    match names.get(c).map(|n| n.as_str()).unwrap_or("") { "" => format!("{}", c + 1), n => format!("{}, {n}", c + 1) }
}

/// Green, then amber, then red near the top.
fn level_bar(p: &egui::Painter, r: Rect, m: Meter, flat: bool) {
    let share = |db: f32| ((db - FLOOR) / -FLOOR).clamp(0.0, 1.0);
    p.rect(r, 4.0, Color32::from_gray(5), Stroke::new(1.0_f32, Color32::BLACK), StrokeKind::Outside);
    let part = |from: f32, to: f32| if flat {
        Rect::from_min_max(pos2(r.min.x + r.width() * from, r.min.y), pos2(r.min.x + r.width() * to, r.max.y))
    } else {
        Rect::from_min_max(pos2(r.min.x, r.max.y - r.height() * to), pos2(r.max.x, r.max.y - r.height() * from))
    };
    let top = share(m.db);
    for (from, to, c) in [(0.0, share(-12.0), GREEN), (share(-12.0), share(-3.0), AMBER), (share(-3.0), 1.0, RED)] { if top > from { p.rect_filled(part(from, to.min(top)), 0.0, c); } }
    if m.top > FLOOR { let s = share(m.top); p.rect_filled(part((s - 0.006).max(0.0), (s + 0.006).min(1.0)), 0.0, INK); }
}

fn meter(ui: &mut Ui, high: f32, m: Meter) -> egui::Response {
    let (r, response) = ui.allocate_exact_size(vec2(16.0, high), Sense::hover());
    level_bar(ui.painter(), r, m, false);
    response
}

/// Why the sound can't start, as a sentence. A driver may have brought its own full stop.
fn trouble(e: &str) -> String {
    format!("The sound can't start: {e}{}", if e.ends_with(['.', '?', '!']) { "" } else { "." })
}

#[cfg(test)]
mod tests;
