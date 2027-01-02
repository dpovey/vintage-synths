//! The window. Its first page has a picture of every synth, and the sound and MIDI settings; picking a synth replaces it
//! with that synth's own panel, under a bar with a menu of the others. The page and the bar are drawn here; the panel is the plug-in's.

use crate::audio::{Audio, BUFFERS, Voice};
use crate::embed::{Drawing, Panel, complain, desk};
use crate::keys::Keys;
use crate::menu::Menu;
use crate::rack::{self, Rack};
use crate::synths::{self, Entry};
use eframe::egui::{self, Align, Color32, FontData, FontDefinitions, FontFamily, FontId, Layout, RichText, Sense, Stroke, StrokeKind, Vec2, vec2};
use std::sync::{Arc, mpsc::{Receiver, Sender, TryRecvError, channel}};
use std::time::{Duration, Instant};
use synth_plugin::glow;

/// The first page, as small as it goes.
const LEAST: Vec2 = vec2(720.0, 420.0);
const BAR: f32 = 38.0;
/// What Windows adds to a window's width.
const EDGES: f32 = 16.0;
/// The narrowest a synth's card gets, and the space between two.
const CARD: f32 = 196.0;
const GAP: f32 = 10.0;
/// About what the first page has around its cards: the edges, the line above and the settings below. It is measured when first drawn.
const AROUND: Vec2 = vec2(16.0, 190.0);
/// A menu of numbers, and what stands in the place of a device that isn't there.
const SMALL: f32 = 62.0;
const GONE: &str = "(not connected)";
const INK: Color32 = Color32::from_rgb(0xe6, 0xe2, 0xd6);
const DIM: Color32 = Color32::from_rgb(0x9a, 0x96, 0x8c);
const AMBER: Color32 = Color32::from_rgb(0xf2, 0xa9, 0x3b);
const GROUND: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1b);
const RAISED: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2c);

struct App {
    /// None once the window has closed.
    rack: Option<Rack>,
    keys: Keys,
    drawing: Drawing,
    menu: Menu,
    /// The first page is showing. A synth that is on plays on behind it.
    home: bool,
    size: Vec2,
    /// What the first page goes back to: the size it was given or dragged to, or None for one that shows every synth.
    home_size: Option<Vec2>,
    /// What there is around the cards. Measured once, so that the window doesn't change under the hand when a setting takes another line.
    around: Option<Vec2>,
    /// Frames since the window was last told its size.
    settled: u32,
    /// The page or the synth in view, and for how many frames.
    view: (Option<&'static str>, u32),
    pictures: Vec<Option<egui::TextureHandle>>,
    devices: Vec<(String, String)>,
    inputs: Vec<synth_io::Device>,
    /// The voice, as the meter shows it: up at once, and slowly down.
    voice: f32,
    /// What was said of it when `inputs` was last read.
    told: Voice,
    /// How many messages the keyboards had sent when last looked at, and when that changed.
    heard: (u32, Option<Instant>),
    glow: glow::Setting,
    /// The page about the app covers the first one.
    about: bool,
    vst: Option<egui::TextureHandle>,
    quit: Option<Instant>,
    /// Where a picture of the window goes before the end, for checks.
    picture: Option<std::path::PathBuf>,
    piped: Option<Receiver<()>>,
    tour: Option<Tour>,
}

/// For checks: every synth in turn, each picked from the menu's own line for it.
struct Tour {
    each: Duration,
    next: Instant,
    rest: std::slice::Iter<'static, Entry>,
    /// How many more pictures of the window to look at for the bar's text. One taken just after a change of size can be empty.
    looks: u32,
    /// How many synths the bar had its text over.
    drawn: usize,
    /// How many more pictures of the window to look at for the present panel, a tenth of a second apart. Counted and not timed, so that a slow Mac gets as many.
    tries: u32,
    /// The system gives pictures of the window.
    pictured: bool,
    /// How many panels could be seen in them, and which could not.
    seen: usize,
    empty: Vec<&'static str>,
}

/// About three seconds.
const TRIES: u32 = 30;

impl Tour {
    /// True when it is time for the next synth. `seen` says whether the panel can be seen.
    fn step(&mut self, ctx: &egui::Context, on: Option<&str>, seen: impl FnOnce() -> Option<bool>) -> bool {
        for e in ctx.input(|i| i.events.clone()) {
            if let egui::Event::Screenshot { image, .. } = e && self.looks > 0 {
                let bar = image.width() * (BAR * ctx.pixels_per_point()) as usize;
                let picked = on.is_some() && on == synths::ALL.iter().rev().nth(self.rest.len()).map(|e| e.id);
                let drawn = picked && image.pixels[..bar].iter().any(|p| p.r() > 0xc0);
                self.drawn += drawn as usize;
                self.looks = if drawn { 0 } else { self.looks - 1 };
                if self.looks > 0 { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())) }
            }
        }
        if self.looks > 0 || Instant::now() < self.next { return false }
        if self.tries > 0 {
            let now = seen();
            self.pictured |= now.is_some();
            self.tries = if self.pictured && now != Some(true) { self.tries - 1 } else { 0 };
            if self.tries > 0 {
                self.next = Instant::now() + Duration::from_millis(100);
                return false;
            }
            if now == Some(true) { self.seen += 1 } else { self.empty.extend(synths::ALL.iter().rev().nth(self.rest.len()).map(|e| e.id)) }
        }
        true
    }
}

/// The README says the same.
const OURS: &str = "An independent project, not made or endorsed by the makers of the originals. Their names belong to their owners.";
/// Steinberg asks for this, its logo, and the sign at the first mention wherever VST is named. The words are in the logo too, but small.
const VST: &str = "The plug-ins that come with the app are Audio Units and VST® 3. VST is a registered trademark of Steinberg Media Technologies GmbH.";
const VST_LOGO: &[u8] = include_bytes!("../../docs/vst-compatible.png");
const NOTICES: &str = include_str!("../../THIRD-PARTY.txt");

/// A Mac takes it from the app's bundle; without one of ours, eframe shows its own. On Windows this is the window's.
fn icon() -> egui::IconData {
    if cfg!(windows) { drawn().unwrap_or_default() } else { egui::IconData::default() }
}

/// The icon's largest picture, which is the last in its file, and a PNG.
fn drawn() -> Option<egui::IconData> {
    let ico = &include_bytes!("../icon/icon.ico")[..];
    let last = 6 + 16 * (ico[4] as usize - 1);
    let at = u32::from_le_bytes(ico[last + 12..last + 16].try_into().unwrap()) as usize;
    let i = read_png(&ico[at..])?;
    Some(egui::IconData { width: i.size[0] as u32, height: i.size[1] as u32, rgba: i.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect() })
}

/// Returns when the window is closed, or after `quit` seconds, spent on every synth in turn for a `tour`, or if `piped` when the standard input ends.
///
/// `background` is for checks: the window doesn't take the keyboard from another app. On a Mac it is out of sight behind the
/// desktop picture; elsewhere it stays in front, so that it draws.
pub fn run(rack: Rack, quit: Option<f32>, piped: bool, tour: bool, background: bool, size: Option<Vec2>, picture: Option<std::path::PathBuf>) -> eframe::Result {
    let (home, home_size, inputs) = (rack.playing.is_none(), size, rack.audio.inputs());
    let size = size.unwrap_or_else(|| first_page(synths::ALL.len(), AROUND, Vec2::INFINITY));
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(size).with_resizable(home).with_maximize_button(false).with_icon(icon());
    if home { viewport = viewport.with_min_inner_size(LEAST) }
    if background { viewport = viewport.with_always_on_top().with_active(false) }
    let options = eframe::NativeOptions {
        viewport,
        // our own settings remember what matters
        persist_window: false,
        event_loop_builder: background.then(|| Box::new(crate::embed::stay_behind) as _),
        ..Default::default()
    };
    let end = eframe::run_native("Vintage Synths", options, Box::new(move |cc| {
        dress(&cc.egui_ctx);
        Ok(Box::new(App {
            home,
            rack: Some(rack),
            keys: Keys::default(),
            drawing: Drawing::current(),
            menu: Menu::new({
                let ctx = cc.egui_ctx.clone();
                move || ctx.request_repaint()
            }),
            size,
            home_size,
            around: None,
            settled: 0,
            view: (None, 0),
            pictures: vec![None; synths::ALL.len()],
            devices: Audio::devices(),
            inputs,
            voice: 0.0,
            told: Voice::Unwanted,
            heard: (0, None),
            glow: glow::Setting::default(),
            about: false,
            vst: None,
            tour: quit.filter(|_| tour).map(|s| Tour {
                each: Duration::from_secs_f32(s / synths::ALL.len() as f32), next: Instant::now(), rest: synths::ALL.iter(), looks: 0, drawn: 0,
                tries: 0, pictured: false, seen: 0, empty: Vec::new(),
            }),
            picture,
            quit: quit.map(|s| Instant::now() + Duration::from_secs_f32(s)),
            piped: piped.then(|| {
                let (open, ended) = channel();
                std::thread::spawn(move || {
                    let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
                    drop::<Sender<()>>(open);
                });
                ended
            }),
        }))
    }));
    if let Err(e) = &end && quit.is_none() {
        complain(&format!("The window can't be opened. The usual cause is graphics without OpenGL, which it needs.\n\n{e}"));
    }
    end
}

fn dress(ctx: &egui::Context) {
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
    ctx.options_mut(|o| o.zoom_with_keyboard = false); // the panel wouldn't follow
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.visuals.panel_fill = GROUND;
        s.visuals.override_text_color = Some(INK);
        s.interaction.selectable_labels = false;
        s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(15.0));
        s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(15.0));
    });
}

fn medium(text: &str, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, FontFamily::Name("medium".into())))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let Some(rack) = &mut self.rack else { return };
        rack.tick();
        // while the menu is open it has the keys
        if !self.menu.is_open() { self.keys.update(ctx, &rack.audio.link) }
        let heard = rack.audio.link.heard.load(std::sync::atomic::Ordering::Relaxed);
        if heard != self.heard.0 { self.heard = (heard, Some(Instant::now())) }
        if self.told != rack.audio.voice {
            self.told = rack.audio.voice.clone();
            self.inputs = rack.audio.inputs();
        }
        self.voice = rack.audio.voice_level().max(self.voice * 0.8);

        let mut pick = self.menu.picked();
        let mut open = None;
        if self.home {
            let edge = egui::Frame::new().fill(GROUND).inner_margin(egui::Margin::symmetric(20, 0));
            let mut below = 0.0;
            egui::TopBottomPanel::bottom("settings").frame(edge).show_separator_line(false).show(ctx, |ui| {
                self.settings(ui);
                below = ui.min_rect().height();
            });
            egui::CentralPanel::default().show(ctx, |ui| if self.about { self.about(ui) } else { pick = self.chooser(ui, below) });
        } else {
            let edge = egui::Frame::new().fill(GROUND).inner_margin(egui::Margin::symmetric(10, 0));
            egui::TopBottomPanel::top("bar").exact_height(BAR).frame(edge).show_separator_line(false).show(ctx, |ui| open = self.bar(ui));
            egui::CentralPanel::default().show(ctx, |_| {});
        }
        let Some(rack) = &mut self.rack else { return };
        let on = rack.playing.as_ref().map(|p| p.entry.id);
        if let Some(at) = open {
            // it takes the keys, so they wouldn't be seen to come up
            self.keys.release(&rack.audio.link);
            self.menu.open(frame, at, on);
        }
        let seen = || rack.playing.as_ref().and_then(|p| p.face.with_panel(Panel::seen)).flatten();
        if let Some(t) = &mut self.tour && t.step(ctx, on.filter(|_| !self.home), seen) && let Some(e) = t.rest.next() {
            // from now, and not by a timetable: one that was late would give the next ones no time at all
            t.next = Instant::now() + t.each;
            (t.looks, t.tries) = (10, TRIES);
            // the old panel then closes in our context, not in none, as when it hasn't drawn since we did: that once cost the bar its text (F-000)
            self.drawing.resume();
            self.menu.rehearse(e, on);
            pick = self.menu.picked();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        if let Some(e) = pick {
            if rack.playing.as_ref().is_none_or(|p| p.entry.id != e.id) { rack.pick(e) }
            self.home = false;
        }
        if let Some(p) = &rack.playing {
            let again = p.face.with_panel(Panel::outdated) == Some(true);
            if again { p.face.close() }
            if (again || !self.home) && p.face.with_panel(|_| ()).is_none() {
                // room for the bar here, and the window's title and the menu bar above it
                let room = ctx.input(|i| i.viewport().monitor_size).map_or((u32::MAX, u32::MAX), |m| (m.x as u32, (m.y - BAR - 90.0) as u32));
                if let Some(panel) = Panel::new(frame, BAR as u32, room) { p.face.open(panel); }
                if let Some(t) = &self.tour { p.face.with_panel(|panel| panel.mark(t.rest.len() % 2 == 0)); }
            }
            p.face.with_panel(|panel| panel.show(!self.home));
        }
        let size = match &rack.playing {
            Some(p) if !self.home => {
                // the panel follows the place it was given a frame later
                let (w, h) = p.face.with_panel(Panel::size).unwrap_or(p.face.size());
                vec2(w as f32, h as f32 + BAR)
            }
            _ => {
                let room = ctx.input(|i| i.viewport().monitor_size).map_or(Vec2::INFINITY, room);
                self.home_size.unwrap_or_else(|| first_page(synths::ALL.len(), self.around.unwrap_or(AROUND), room)).min(room).max(LEAST)
            }
        };
        // only the first page can be dragged to another size; a panel has a corner of its own for that
        let showing = self.rack.as_ref().is_some_and(|r| r.playing.is_some()) && !self.home;
        let view = self.rack.as_ref().and_then(|r| r.playing.as_ref()).filter(|_| !self.home).map(|p| p.entry.id);
        self.view = if view == self.view.0 { (view, self.view.1.saturating_add(1)) } else { (view, 0) };
        if size != self.size {
            let first = self.rack.as_ref().is_some_and(|r| r.playing.is_none());
            // not when the player drags the panel's corner; a new panel may need a few frames for its size
            if (first || self.view.1 < 10) && let (Some(outer), Some(inner)) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect)) {
                // in the middle before a synth is picked; later the player may have put it where it is
                let half = if first { (size.x - self.size.x).max(0.0) / 2.0 } else { 0.0 };
                let to = place(outer, size + outer.size() - inner.size(), half, desk(frame));
                if to != outer.min { ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(to)) }
            }
            self.size = size;
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(!showing));
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(if showing { Vec2::ZERO } else { LEAST }));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            self.settled = 0;
        } else if !showing && let Some(now) = ctx.input(|i| i.viewport().inner_rect).map(|r| r.size()) {
            // after a change of page the window reports its old size for a few frames
            self.settled += 1;
            if self.settled > 10 && (now - size).length() > 1.0 { (self.size, self.home_size) = (now, Some(now)) }
        }
        self.drawing.resume();
        let ended = self.piped.as_ref().is_some_and(|p| p.try_recv() == Err(TryRecvError::Disconnected));
        let touring = self.tour.as_ref().is_some_and(|t| t.looks > 0 || t.tries > 0 || t.rest.len() > 0);
        // a tour may be late, but not for ever
        let grace = Duration::from_secs(if touring { 300 } else { 0 });
        let shot = ctx.input(|i| i.events.iter().find_map(|e| match e { egui::Event::Screenshot { image, .. } => Some(image.clone()), _ => None }));
        if ended || self.quit.is_some_and(|t| Instant::now() > t + grace) {
            match (&self.picture, shot) {
                (Some(_), None) => ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())),
                (Some(to), Some(i)) => {
                    if let Err(e) = write_png(to, &i) { eprintln!("{}: {e}", to.display()) }
                    self.picture = None;
                }
                (None, _) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
        // for the lights and figures, and for keyboards and devices that come and go
        ctx.request_repaint_after(Duration::from_millis(100));
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if let Some(rack) = self.rack.take()
            && (self.quit.is_some() || self.piped.is_some())
        {
            if let Some(t) = &self.tour {
                println!("bar drawn over {} of {} synths", t.drawn, synths::ALL.len());
                if t.pictured {
                    println!("panel seen of {} of {} synths{}{}", t.seen, synths::ALL.len(), if t.empty.is_empty() { "" } else { ", not of " }, t.empty.join(" "));
                } else {
                    println!("no picture of the window");
                }
            }
            println!("peak {:.4} load {:.2}% delay {:.1} ms", rack.audio.peak(), rack.audio.load() * 100.0, rack.delay().unwrap_or(0.0) * 1e3);
        }
    }
}

impl App {
    /// The first page: a picture of each synth to click. The settings `below` it are this high.
    fn chooser(&mut self, ui: &mut egui::Ui, below: f32) -> Option<&'static Entry> {
        let mut pick = None;
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(medium("Pick a synth", 24.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(12.0);
                if ui.button("About").clicked() { self.about = true }
            });
        });
        ui.add_space(6.0);
        let grid = egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(GAP, GAP);
            let wide = ui.available_width() - 2.0 * GAP;
            let across = across(wide);
            let card_w = ((wide + GAP) / across as f32 - GAP).floor();
            for (row, some) in synths::ALL.chunks(across).enumerate() {
                ui.horizontal(|ui| {
                    ui.add_space(GAP);
                    for (i, e) in some.iter().enumerate() {
                        let on = self.rack.as_ref().and_then(|r| r.playing.as_ref()).is_some_and(|p| p.entry.id == e.id);
                        let picture = self.pictures[row * across + i].get_or_insert_with(|| picture(ui.ctx(), e));
                        if card(ui, e, picture, on, card_w) { pick = Some(e) }
                    }
                });
            }
            ui.add_space(GAP);
        });
        // the settings' own height, because on the first frame their panel doesn't have it yet
        self.around.get_or_insert(vec2(AROUND.x, grid.inner_rect.top() + below + AROUND.x / 2.0).ceil());
        pick
    }

    /// Which version this is, and the notices of what others made in it.
    fn about(&mut self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(medium(concat!("Vintage Synths ", env!("CARGO_PKG_VERSION")), 24.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(12.0);
                if ui.button("Close").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) { self.about = false }
            });
        });
        ui.add_space(6.0);
        let logo = self.vst.get_or_insert_with(|| texture(ui.ctx(), "vst", VST_LOGO)).id();
        ui.horizontal_top(|ui| {
            ui.add_space(12.0);
            ui.add(egui::Image::new((logo, vec2(107.0, 100.0))));
            ui.add_space(12.0);
            ui.vertical(|ui| for words in [OURS, VST] {
                ui.add(egui::Label::new(RichText::new(words).font(FontId::proportional(15.0))).wrap());
                ui.add_space(6.0);
            });
        });
        ui.add_space(10.0);
        let lines: Vec<&str> = NOTICES.lines().collect();
        let font = FontId::proportional(13.0);
        let tall = ui.fonts(|f| f.row_height(&font));
        egui::ScrollArea::both().auto_shrink(false).show_rows(ui, tall, lines.len(), |ui, seen| {
            for line in &lines[seen] {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.add(egui::Label::new(RichText::new(*line).font(font.clone())).extend());
                });
            }
        });
    }

    /// Sound out, sound in and MIDI, each with a menu of what there is.
    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        ui.columns(3, |c| {
            self.sound_out(&mut c[0]);
            self.sound_in(&mut c[1]);
            self.midi_in(&mut c[2]);
        });
        ui.add_space(12.0);
    }

    fn sound_out(&mut self, ui: &mut egui::Ui) {
        let Some(rack) = &mut self.rack else { return };
        ui.label(medium("Sound out", 17.0));
        let s = rack.settings.clone();
        let (mut device, mut buffer) = (s.device.clone(), s.buffer);
        let auto = "The system's sound output".to_string();
        ui.horizontal_top(|ui| {
            let name = device.as_ref().map_or(auto.clone(), |id| self.devices.iter().find(|d| d.0 == *id).map_or(GONE.into(), |d| d.1.clone()));
            let menu = egui::ComboBox::from_id_salt("device").width(ui.available_width() - SMALL - 10.0).truncate().selected_text(name).show_ui(ui, |ui| {
                ui.selectable_value(&mut device, None, auto);
                for (id, name) in &self.devices { ui.selectable_value(&mut device, Some(id.clone()), name); }
            });
            if menu.response.clicked() { self.devices = Audio::devices() }
            egui::ComboBox::from_id_salt("buffer").width(SMALL).selected_text(buffer.to_string()).show_ui(ui, |ui| {
                for n in BUFFERS { ui.selectable_value(&mut buffer, n, format!("{n} samples")); }
            }).response.on_hover_text("The buffer, in samples. Smaller is quicker; larger is safer from clicks");
        });
        if (&device, buffer) != (&s.device, s.buffer) { rack.choose_output(device, buffer) }
        let delay = rack.delay().map_or(String::new(), |d| format!(", {:.0} ms from key to sound", d * 1e3));
        ui.label(small(format!("{}{delay}.", rack.audio.place)));
        for t in rack.audio.trouble.iter().chain(&rack.unsaved).chain(&rack.damaged) { ui.label(RichText::new(t).color(AMBER)); }
    }

    fn sound_in(&mut self, ui: &mut egui::Ui) {
        let Some(rack) = &mut self.rack else { return };
        ui.horizontal(|ui| {
            ui.label(medium("Sound in", 17.0));
            if rack.audio.voice == Voice::Heard { meter(ui, self.voice) }
        });
        let (mut input, mut channel) = (rack.settings.input.clone(), rack.settings.channel);
        ui.horizontal_top(|ui| {
            let on = input.as_ref().and_then(|id| self.inputs.iter().find(|d| d.id == *id));
            let channels = on.map_or(&[][..], |d| &d.inputs);
            // also to get away from a channel that isn't there
            let several = channels.len() > 1 || on.is_some() && channel as usize >= channels.len();
            let wide = ui.available_width() - if several { SMALL + 10.0 } else { 0.0 };
            let name = match (&input, on) { (None, _) => "No input", (_, Some(d)) => &d.name, _ => GONE };
            let menu = egui::ComboBox::from_id_salt("input").width(wide).truncate().selected_text(name).show_ui(ui, |ui| {
                ui.selectable_value(&mut input, None, "No input");
                for d in &self.inputs { ui.selectable_value(&mut input, Some(d.id.clone()), &d.name); }
            });
            if several {
                egui::ComboBox::from_id_salt("channel").width(SMALL).selected_text((channel + 1).to_string()).show_ui(ui, |ui| {
                    for (i, c) in channels.iter().enumerate() {
                        let name = if c.is_empty() { format!("Channel {}", i + 1) } else { format!("{}: {c}", i + 1) };
                        ui.selectable_value(&mut channel, i as u32, name);
                    }
                }).response.on_hover_text("Which channel of it the voice is on");
            }
            if menu.response.clicked() { self.inputs = rack.audio.inputs() }
        });
        if input != rack.settings.input { channel = 0 }
        if (&input, channel) != (&rack.settings.input, rack.settings.channel) { rack.choose_input(input, channel) }
        match rack.audio.voice {
            Voice::Unwanted | Voice::Unchosen => { ui.label(small("For the voice of a vocoder, Talk-E76 or Talk-E77. It is open only while one of them is on.")); }
            Voice::Heard => {
                let delay = rack.audio.voice_delay().map_or(String::new(), |d| format!(", {:.0} ms from voice to sound", d * 1e3));
                ui.label(small(format!("The vocoder hears it{delay}.")));
            }
            _ => { voice(ui, rack, true); }
        }
    }

    fn midi_in(&mut self, ui: &mut egui::Ui) {
        let Some(rack) = &mut self.rack else { return };
        ui.horizontal(|ui| {
            ui.label(medium("MIDI in", 17.0));
            light(ui, self.heard.1);
        });
        let (mut all, mut one) = (None, None);
        let names: Vec<&str> = rack.midi.keyboards.iter().map(|k| k.name.as_str()).collect();
        let off = &rack.settings.midi_off;
        // it stays open, so that more than one can be ticked
        egui::ComboBox::from_id_salt("midi").width(ui.available_width()).truncate().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .selected_text(rack::heard(&names, off)).show_ui(ui, |ui| {
                let mut on = off.is_empty();
                if ui.checkbox(&mut on, "All keyboards").on_hover_text("Also one that is plugged in later").changed() { all = Some(on) }
                ui.separator();
                for k in &names {
                    let mut on = !off.iter().any(|o| o == k);
                    if ui.checkbox(&mut on, *k).changed() { one = Some((k.to_string(), on)) }
                }
                if names.is_empty() { ui.label(small("None is connected. One plugged in now will show up here.")); }
            });
        if let Some(on) = all { rack.listen_to_all(on) }
        if let Some((name, on)) = one { rack.listen(&name, on) }
        ui.label(small(format!("This computer's keys play too: A to P from {}, Z and X change octave.", self.keys.name())));
        let mut on = self.glow.on();
        if ui.checkbox(&mut on, glow::LABEL).changed() { self.glow.set(on) }
    }

    /// Above a synth's panel. Where to open the menu, if it is asked for.
    fn bar(&mut self, ui: &mut egui::Ui) -> Option<(f32, f32)> {
        let mut open = None;
        let rack = self.rack.as_mut()?;
        let name = rack.playing.as_ref()?.entry.synth.name;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let delay = rack.delay().map_or(String::new(), |d| format!("{:.0} ms, ", d * 1e3));
            ui.label(RichText::new(format!("{delay}{:.0} % load", rack.audio.load() * 100.0)).color(DIM).size(13.0));
            let keyboards = match rack.midi.listening() { 0 => format!("keys A to P from {}", self.keys.name()), 1 => "1 keyboard".into(), n => format!("{n} keyboards") };
            ui.label(RichText::new(keyboards).color(DIM).size(13.0));
            light(ui, self.heard.1);
            if let Some(t) = rack.audio.trouble.as_ref().or(rack.unsaved.as_ref()).or(rack.damaged.as_ref()) { ui.label(RichText::new("⚠").color(AMBER)).on_hover_text(t); }
            if rack.audio.voice == Voice::Heard {
                meter(ui, self.voice);
                ui.label(small("voice"));
            } else if voice(ui, rack, false) { self.home = true }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                if ui.button("‹ All synths").clicked() { self.home = true }
                let synth = ui.button(format!("{name}  ⏷"));
                if synth.clicked() { open = Some((synth.rect.left(), synth.rect.bottom() + 2.0)) }
            });
        });
        open
    }
}

/// How many cards go side by side.
fn across(wide: f32) -> usize {
    (((wide + GAP) / (CARD + GAP)) as usize).max(1)
}

/// The smallest first page that has every synth in view and fits the room there is, no taller than wide if it can be. If none fits, the
/// smallest as if there were room.
fn first_page(synths: usize, around: Vec2, room: Vec2) -> Vec2 {
    let grid = |across: usize| vec2(across as f32 * (CARD + GAP) + GAP, synths.div_ceil(across) as f32 * (tall(CARD) + GAP) + GAP) + around;
    let rank = |s: &Vec2| (s.x > room.x || s.y > room.y, s.x < s.y, (s.x * s.y) as u32);
    (1..=synths).map(grid).min_by_key(rank).unwrap_or(LEAST).max(LEAST)
}

/// What a screen has for the first page: the window's title and the menu bar need some too, or on Windows the taskbar and the window's edges, which aren't seen.
fn room(screen: Vec2) -> Vec2 {
    screen - vec2(if cfg!(windows) { EDGES } else { 0.0 }, 90.0)
}

/// Where the window `at` goes as it gets this size: `half` of what it grows to the left, so that it stays in the middle, or its right edge could leave the
/// screen. Windows doesn't open it in the middle, and lets it leave; so there it also keeps to the `desk`, and if it is larger, its top left corner does.
fn place(at: egui::Rect, size: Vec2, half: f32, desk: Option<egui::Rect>) -> egui::Pos2 {
    let to = at.min - vec2(half, 0.0);
    desk.map_or(to, |d| to.min(d.max - size).max(d.min))
}

/// A card this wide: its picture, with room for the tallest panel, and its text.
fn tall(card: f32) -> f32 {
    card * 0.55 + 74.0
}

fn small(text: impl Into<String>) -> RichText {
    RichText::new(text).color(DIM).size(13.0)
}

/// What keeps the voice from a vocoder, and a button for what helps; on the first page with the whole story. True if the first page is wanted,
/// where there is room for it: a hover text in the bar would be under the panel.
fn voice(ui: &mut egui::Ui, rack: &mut Rack, whole: bool) -> bool {
    let say = |ui: &mut egui::Ui, short: &str, long: &str| {
        if whole { ui.label(RichText::new(long).color(AMBER).size(13.0)) } else { ui.label(RichText::new(short).color(AMBER).size(13.0)).on_hover_text(long) };
    };
    match rack.audio.voice.clone() {
        Voice::Unwanted | Voice::Heard => {}
        Voice::Unchosen => return ui.button("Choose a voice input").on_hover_text("A vocoder needs a microphone, or another input with a voice").clicked(),
        Voice::Unasked => say(ui, "Waiting for permission", "Waiting for you to let the app use the microphone. To the system, every sound input is one."),
        Voice::Refused => {
            if ui.button("Allow the microphone").clicked() { rack.audio.show_setting() }
            say(ui, "No voice", "The app isn't allowed to use the microphone, and to the system every sound input is one.");
        }
        Voice::Gone | Voice::NoChannel(_) | Voice::Trouble(_) if !whole => return ui.button(RichText::new("No voice input").color(AMBER)).clicked(),
        Voice::Gone => say(ui, "", "The chosen input isn't connected."),
        Voice::NoChannel(n) => say(ui, "", &format!("The input has no channel {n}. Choose another.")),
        Voice::Trouble(e) => {
            say(ui, "", &format!("The input doesn't open: {e}."));
            if ui.button("Try again").clicked() { rack.audio.again() }
        }
        Voice::Aloud => {
            let why = "The input is this computer's own microphone. It would hear the vocoder through the loudspeakers, and that can howl.";
            if ui.button("I wear headphones").on_hover_text(why).clicked() { rack.audio.wear_headphones() }
            say(ui, "No voice yet", why);
        }
    }
    false
}

/// How loud the voice is, from -50 dB to full, amber near the top.
fn meter(ui: &mut egui::Ui, level: f32) {
    let (r, seen) = ui.allocate_exact_size(vec2(70.0, 12.0), Sense::hover());
    seen.on_hover_text("The voice");
    let r = r.shrink2(vec2(0.0, 3.0));
    let share = (1.0 + 20.0 * level.max(1e-6).log10() / 50.0).clamp(0.0, 1.0);
    ui.painter().rect_filled(r, 2.0, RAISED);
    ui.painter().rect_filled(egui::Rect::from_min_size(r.min, vec2(r.width() * share, r.height())), 2.0, if level > 0.9 { AMBER } else { INK });
}

/// Lit for a moment after each MIDI message.
fn light(ui: &mut egui::Ui, heard: Option<Instant>) {
    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
    let lit = heard.is_some_and(|t| t.elapsed() < Duration::from_millis(150));
    ui.painter().circle(r.center(), 4.0, if lit { AMBER } else { RAISED }, Stroke::new(1.0_f32, DIM));
}

fn card(ui: &mut egui::Ui, e: &Entry, picture: &egui::TextureHandle, on: bool, wide: f32) -> bool {
    let (r, seen) = ui.allocate_exact_size(vec2(wide, tall(wide)), Sense::click());
    let tall = r.height() - 74.0;
    let edge = if on || seen.hovered() { AMBER } else { Color32::from_rgb(0x3a, 0x3a, 0x3c) };
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    p.rect(r, 6.0, RAISED, Stroke::new(if on { 2.0_f32 } else { 1.0 }, edge), StrokeKind::Inside);
    // whole, in the middle of its place
    let place = egui::Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(wide - 16.0, tall - 8.0));
    let size = picture.size_vec2();
    let size = size * (place.width() / size.x).min(place.height() / size.y);
    p.image(picture.id(), egui::Rect::from_center_size(place.center(), size), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    p.text(r.min + vec2(10.0, tall + 6.0), egui::Align2::LEFT_TOP, e.synth.name, FontId::new(17.0, FontFamily::Name("medium".into())), INK);
    for (i, job) in about(e.synth.about, wide).into_iter().enumerate() {
        p.galley(r.min + vec2(10.0, tall + 31.0 + 17.0 * i as f32), p.layout_job(job), DIM);
    }
    seen.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// What a synth is, and on a line of its own what it is based on, for a card this wide. The text must fit the narrowest card: a test checks it.
fn about(about: &str, wide: f32) -> Vec<egui::text::LayoutJob> {
    let lines = match about.find("based on") { Some(i) => vec![about[..i].trim_end_matches([' ', ',']), &about[i..]], None => vec![about] };
    let rows = 3 - lines.len();
    lines.into_iter().map(|line| {
        let mut job = egui::text::LayoutJob::simple(line.to_string(), FontId::proportional(12.5), DIM, wide - 20.0);
        job.wrap.max_rows = rows;
        job
    }).collect()
}

fn picture(ctx: &egui::Context, e: &Entry) -> egui::TextureHandle {
    texture(ctx, e.id, e.picture)
}

fn texture(ctx: &egui::Context, name: &str, png: &[u8]) -> egui::TextureHandle {
    let image = read_png(png).unwrap_or_else(|| egui::ColorImage::new([1, 1], RAISED));
    ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
}

fn write_png(to: &std::path::Path, i: &egui::ColorImage) -> Result<(), Box<dyn std::error::Error>> {
    let mut w = png::Encoder::new(std::fs::File::create(to)?, i.width() as u32, i.height() as u32);
    w.set_color(png::ColorType::Rgba);
    w.write_header()?.write_image_data(&i.pixels.iter().flat_map(|c| c.to_array()).collect::<Vec<_>>())?;
    Ok(())
}

fn read_png(data: &[u8]) -> Option<egui::ColorImage> {
    let mut d = png::Decoder::new(std::io::Cursor::new(data));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut raw = vec![0; r.output_buffer_size()?];
    let f = r.next_frame(&mut raw).ok()?;
    (f.color_type == png::ColorType::Rgba).then(|| egui::ColorImage::from_rgba_unmultiplied([f.width as usize, f.height as usize], &raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_can_be_read() {
        for e in synths::ALL { assert!(read_png(e.picture).is_some_and(|i| i.size[0] > 400), "{}", e.id) }
        assert!(read_png(VST_LOGO).is_some_and(|i| i.size == [474, 443]));
    }

    #[test]
    fn the_first_page_has_room_for_every_synth() {
        let whole = |n: usize, s: Vec2| {
            let grid = s - AROUND;
            n.div_ceil(across(grid.x - 2.0 * GAP)) as f32 * (tall(CARD) + GAP) + GAP <= grid.y + 0.01
        };
        for n in 1..60 {
            let s = first_page(n, AROUND, Vec2::INFINITY);
            assert!(whole(n, s) && s.x >= s.y, "{n} synths in {s}");
        }
        // a low screen takes more cards side by side, and a tall one more rows
        for room in [vec2(1680.0, 960.0), vec2(1080.0, 1830.0)] {
            let s = first_page(23, AROUND, room);
            assert!(whole(23, s) && s.x <= room.x && s.y <= room.y, "23 synths in {s}");
        }
    }

    #[test]
    fn the_first_page_opens_on_the_screen() {
        use egui::{Rect, pos2};
        // what Windows has around ours, and its taskbar; 1920 x 1080, the same at 125 and 150 %, and two others
        let (edges, bar) = (vec2(EDGES, 39.0), vec2(0.0, 48.0));
        for screen in [vec2(1920.0, 1080.0), vec2(1536.0, 864.0), vec2(1280.0, 720.0), vec2(1366.0, 768.0), vec2(2560.0, 1440.0)] {
            // on a second screen too
            for corner in [pos2(0.0, 0.0), pos2(-1920.0, 200.0)] {
                let (desk, room) = (Rect::from_min_size(corner, screen - bar), screen - vec2(EDGES, 90.0));
                for n in 1..60 {
                    let (before, after) = (first_page(n, AROUND, Vec2::INFINITY), first_page(n, AROUND, room).min(room));
                    for at in [vec2(26.0, 26.0), vec2(86.0, 78.0), vec2(208.0, 208.0)] {
                        let at = Rect::from_min_size(corner + at, before.min(screen) + edges);
                        let now = Rect::from_min_size(place(at, after + edges, (after.x - before.x).max(0.0) / 2.0, Some(desk)), after + edges);
                        assert!(desk.contains_rect(now), "{n} synths, {screen} at {at}: {now}");
                    }
                }
            }
        }
        // a Mac opens it in the middle, and it stays there
        let at = Rect::from_min_size(pos2(226.0, 30.0), vec2(1468.0, 900.0));
        assert_eq!(place(at, vec2(1880.0, 900.0), 206.0, None), pos2(20.0, 30.0));
        assert_eq!(place(at, vec2(1262.0, 900.0), 0.0, None), at.min);
    }

    #[test]
    fn the_page_about_the_app_says_what_the_readme_says() {
        let readme = include_str!("../../README.md");
        for s in ["An independent project, not made or endorsed by the makers of the originals.", "names belong to their owners"] {
            assert!(OURS.contains(s) && readme.contains(s), "{s}");
        }
    }

    #[test]
    fn the_icon_can_be_read() {
        assert_eq!(drawn().map(|i| i.width), Some(256));
    }

    /// A synth's `DESCRIPTION` shows whole on its card: about 30 letters up to "based on", or 60 without it.
    #[test]
    fn every_description_fits_the_narrowest_card() {
        let ctx = egui::Context::default();
        dress(&ctx);
        let _ = ctx.run(Default::default(), |ctx| for e in synths::ALL {
            for job in about(e.synth.about, CARD) {
                let line = ctx.fonts(|f| f.layout_job(job));
                assert!(!line.elided, "{}: \"{}\" is too long for its card", e.id, line.text());
            }
        });
    }
}
