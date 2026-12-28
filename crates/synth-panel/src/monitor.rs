//! The monitor look: a green screen over a keyboard, with a page for each thing one does to a sound. The mouse is the light pen. Files are read and
//! converted by a thread of their own; the panel only asks whether it has finished.

use super::*;

pub(crate) mod compose;

use crate::deck::Dialog;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;
use synth_samples::convert::{self, Converted, Wish};
use synth_samples::file::{self, Audio};
use synth_samples::make::{self, Shape, Tool};
use synth_samples::{Bank, HARMONICS, LENGTH, SEGMENT, SEGMENTS, SLOTS, Sound, TIMES, factory};

pub const SOUNDS: u8 = 0;
pub const HARMONY: u8 = 1;
pub const WAVES: u8 = 2;
pub const DRAW: u8 = 3;
pub const CONTROL: u8 = 4;
pub const SAMPLE: u8 = 5;
pub const RELIEF: u8 = 6;
/// Page R.
pub const COMPOSE: u8 = 7;
/// What `tools` has for its song editor.
const SONG: u8 = 8;
pub(crate) const PAGES: [(&str, &str); 8] = [("3", "SOUNDS"), ("4", "HARMONICS"), ("5", "SPECTRUM"), ("6", "DRAW"), ("7", "CONTROL"), ("8", "SAMPLE"), ("D", "DISPLAY"), ("R", "COMPOSER")];

/// What a synth tells the look about its sounds. Its engine puts three numbers for each voice on the `Screen`: the sound it plays, from 1, or 0; the
/// segment it is in; and how far its envelope is up.
pub struct Monitor {
    /// The parameter that chooses the sound the pages work on.
    pub sound: u16,
    /// A sound's parameters: whether it is looped, the loop's first segment and its length, and the segment it starts at.
    pub looped: fn(usize) -> [usize; 4],
    /// The pattern that Page R shows, and whether it plays that or the song.
    pub pattern: u16,
    pub plays: u16,
}
impl PartialEq for Monitor {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
pub(crate) const VOICES: usize = 8;

/// What the mouse can be on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Page(u8),
    Slot(u8),
    Name,
    /// One of the sounds that come with it.
    Built(u8),
    /// A harmonic, from 0, or the loudness.
    Line(u8),
    Graph,
    Tool(u8),
    /// The points in time, or the segments, in small.
    Strip,
    /// The loop's ends, and the segment a note starts at.
    Loop(u8),
    /// The two ends of the part of a file that is taken.
    Mark(u8),
    /// A step down or up of the note (0) and the rate (1), and back to what is found by itself.
    Less(u8),
    More(u8),
    Auto(u8),
    /// Page R: a track's staff, what notes are lined up with, and a step of the song or a section.
    Staff(u8),
    Grid(u8),
    Place(u16),
}
impl Part {
    pub(crate) fn number(self) -> u32 {
        let (k, n) = match self {
            Part::Page(n) => (1, n), Part::Slot(n) => (2, n), Part::Name => (3, 0), Part::Built(n) => (4, n), Part::Line(n) => (5, n), Part::Graph => (6, 0),
            Part::Tool(n) => (7, n), Part::Strip => (8, 0), Part::Loop(n) => (9, n), Part::Mark(n) => (10, n), Part::Less(n) => (11, n), Part::More(n) => (12, n),
            Part::Auto(n) => (13, n), Part::Staff(n) => (14, n), Part::Grid(n) => (15, n), Part::Place(n) => return 16 << 16 | n as u32,
        };
        k << 8 | n as u32
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Do {
    Analyse,
    Compute,
    /// The chosen line, or everything.
    Zero,
    ZeroAll,
    Rise,
    Fall,
    /// This time's, or this segment's, up to the end.
    Copy,
    /// In straight lines to the last.
    Ramp,
    /// Page R goes along with the song.
    Follow,
    Scope,
    Work(Tool),
    Blend,
    Load,
    Whole,
    Undo,
    // Page R's
    Editor,
    Record,
    Erase,
    Fill,
    CopyLine,
    CopyBar,
    Paste,
    Up,
    Down,
    Harder,
    Softer,
    Insert,
    Delete,
    End,
    Make,
    Open,
}
/// What the buttons at the right of a page do, and what the foot of the screen says about them.
pub(crate) fn tools(page: u8) -> &'static [(&'static str, Do, &'static str)] {
    const ANALYSE: (&str, Do, &str) = ("ANALYSE", Do::Analyse, "FINDS THE HARMONICS OF THE WAVE; THE WAVE STAYS AS IT IS UNTIL COMPUTE");
    const COMPUTE: (&str, Do, &str) = ("COMPUTE", Do::Compute, "MAKES THE WAVE FROM THE HARMONICS; AFTER THAT DRAWING IS HEARD AT ONCE");
    const UNDO: (&str, Do, &str) = ("UNDO", Do::Undo, "TAKES THE LAST CHANGE BACK, AND AGAIN PUTS IT BACK");
    const RECORD: (&str, Do, &str) = ("RECORD", Do::Record, "WHILE IT IS LIT AND PLAYS, YOUR KEYS GO INTO THE PATTERN, ON THE LINES OF THE SOUNDS THEY PLAY");
    const COPY: (&str, Do, &str) = ("COPY TO END", Do::Copy, "FROM HERE TO THE END OF THE SOUND THE SAME");
    match page {
        HARMONY => &[ANALYSE, COMPUTE, ("RISE", Do::Rise, "FROM NOTHING TO FULL OVER THE WHOLE SOUND"), ("FALL", Do::Fall, "FROM FULL TO NOTHING OVER THE WHOLE SOUND"),
            ("ZERO", Do::Zero, "EMPTIES THIS LINE"), ("ZERO ALL", Do::ZeroAll, "EMPTIES ALL HARMONICS"), UNDO],
        WAVES => &[ANALYSE, COMPUTE, COPY, ("RAMP TO END", Do::Ramp, "MOVES FROM THIS SPECTRUM TO THE LAST ONE IN STRAIGHT LINES"), ("ZERO", Do::Zero, "EMPTIES THE SPECTRUM HERE"), UNDO],
        DRAW => &[
            ("", Do::Scope, "WHETHER THE TOOLS WORK ON ONE SEGMENT OR ON THE WHOLE SOUND"),
            ("SINE", Do::Work(Tool::Shape(Shape::Sine)), "ONE SINE A CYCLE"), ("TRIANGLE", Do::Work(Tool::Shape(Shape::Triangle)), "A TRIANGLE A CYCLE"),
            ("RAMP", Do::Work(Tool::Shape(Shape::Ramp)), "A SAWTOOTH A CYCLE"), ("PULSE", Do::Work(Tool::Shape(Shape::Pulse(0.3))), "A PULSE OF 30 % A CYCLE"),
            ("NOISE", Do::Work(Tool::Shape(Shape::Noise)), "WHITE NOISE"), ("ZERO", Do::Work(Tool::Zero), "SILENCE"), ("INVERT", Do::Work(Tool::Invert), "UPSIDE DOWN"),
            ("REVERSE", Do::Work(Tool::Reverse), "BACKWARDS"), ("ROTATE", Do::Work(Tool::Rotate), "AN EIGHTH OF A SEGMENT TO THE LEFT"),
            ("REFLECT", Do::Work(Tool::Reflect), "THE SECOND HALF OF A SEGMENT MIRRORS THE FIRST"), ("SMOOTH", Do::Work(Tool::Smooth), "ROUNDS THE CORNERS OFF"),
            ("GAIN", Do::Work(Tool::Gain), "AS LOUD AS IT CAN BE"), ("HALVE", Do::Work(Tool::Halve), "HALF AS LOUD"), COPY, UNDO],
        CONTROL => &[("BLEND LOOP", Do::Blend, "FADES THE LOOP'S FIRST HALF INTO ITS SECOND, WHICH IS THE NEW LOOP: FOR A LOOP THAT CLICKS"), UNDO],
        SAMPLE => &[("LOAD FILE", Do::Load, "A WAV OR AIFF FILE FOR THE CHOSEN SOUND; OR DROP ONE ON THE SCREEN"), ("WHOLE FILE", Do::Whole, "TAKES ALL OF THE FILE, WITHOUT ITS SILENT ENDS"), UNDO],
        COMPOSE => &[("SONG", Do::Editor, "TO THE SONG EDITOR: WHICH PATTERNS PLAY WHEN"), RECORD, ("DELETE", Do::Erase, "WHILE IT IS LIT, THE MOUSE TAKES NOTES OUT"),
            ("FILL", Do::Fill, "THE NOTE OF THE TABLE ON EVERY LINE OF THE GRID"), ("ZERO", Do::Zero, "EMPTIES THIS LINE"), ("COPY LINE", Do::CopyLine, "KEEPS THIS LINE, FOR ANOTHER SOUND OR PATTERN"),
            ("COPY BAR", Do::CopyBar, "KEEPS THIS PATTERN, FOR ANOTHER"), ("PASTE", Do::Paste, "PUTS THE LINE OR BAR THAT WAS COPIED HERE"), ("KEY UP", Do::Up, "THIS LINE, OR THE CHOSEN NOTE, A SEMITONE UP"),
            ("KEY DOWN", Do::Down, "THIS LINE, OR THE CHOSEN NOTE, A SEMITONE DOWN"), ("LOUDER", Do::Harder, "THIS LINE, OR THE CHOSEN NOTE, A STEP HARDER"), ("SOFTER", Do::Softer, "THIS LINE, OR THE CHOSEN NOTE, A STEP SOFTER"),
            ("RESET BAR", Do::ZeroAll, "EMPTIES THE WHOLE PATTERN"), UNDO,
            ("FOLLOW", Do::Follow, "WHILE IT IS LIT AND A SONG PLAYS, THE PAGE SHOWS THE PATTERN THAT PLAYS")],
        SONG => &[("PATTERN", Do::Editor, "TO THE PATTERN EDITOR"), RECORD, ("INSERT", Do::Insert, "A STEP MORE HERE; THE OTHERS MOVE UP"), ("DELETE", Do::Delete, "TAKES THIS STEP OUT"),
            ("END HERE", Do::End, "THIS STEP AND THOSE AFTER IT GO"), ("MAKE SECTION", Do::Make, "THE NEXT EIGHT STEPS BECOME A SECTION, WHICH PLAYS IN THEIR PLACE"), ("OPEN", Do::Open, "TO THIS STEP'S PATTERN"), UNDO],
        _ => &[],
    }
}

// where things are on the screen
pub(crate) const SCREEN: Rect = Rect::from_min_max(pos2(60.0, 20.0), pos2(1220.0, 560.0));
pub(crate) const FOOT: f32 = 543.0;
/// The graph of a page, by its height; its zero is at the left of the first point.
pub(crate) fn graph(page: u8) -> Rect {
    let low = match page { HARMONY => 420.0, WAVES => 340.0, DRAW => 418.0, CONTROL => 262.0, SAMPLE => 330.0, _ => 516.0 };
    Rect::from_min_max(pos2(112.0, 98.0), pos2(1040.0, low))
}
pub(crate) fn strip(page: u8) -> Rect {
    let (top, low) = match page { WAVES => (376.0, 424.0), DRAW => (448.0, 516.0), _ => return Rect::NOTHING };
    Rect::from_min_max(pos2(112.0, top), pos2(1040.0, low))
}
pub(crate) fn tab(n: u8) -> Rect {
    Rect::from_min_size(pos2(76.0 + 141.0 * n as f32, 29.0), vec2(135.0, 21.0))
}
pub(crate) const NAME: Rect = Rect::from_min_max(pos2(410.0, 58.0), pos2(554.0, 80.0));
pub(crate) fn tool(n: usize) -> Rect {
    Rect::from_min_size(pos2(1064.0, 98.0 + 26.3 * n as f32), vec2(140.0, 23.0))
}
pub(crate) fn slot(n: u8) -> Rect {
    Rect::from_min_size(pos2(76.0, 118.0 + 28.0 * n as f32), vec2(166.0, 25.0))
}
pub(crate) fn built(n: u8) -> Rect {
    Rect::from_min_size(pos2(704.0 + 168.0 * (n / 12) as f32, 118.0 + 22.5 * (n % 12) as f32), vec2(160.0, 21.0))
}
pub(crate) fn line(n: u8) -> Rect {
    let w = 928.0 / (HARMONICS + 1) as f32;
    Rect::from_min_size(pos2(112.0 + w * n as f32, 446.0), vec2(w - 2.0, 70.0))
}
/// The buttons beside the note and the rate a sample is kept at.
pub(crate) fn step(row: u8, n: u8) -> Rect {
    Rect::from_min_size(pos2([300.0, 332.0, 372.0][n as usize], 424.0 + 30.0 * row as f32), vec2([26.0, 26.0, 60.0][n as usize], 24.0))
}
fn along(r: Rect, x: f32, n: usize) -> usize {
    (((x - r.min.x) / r.width() * n as f32) as isize).clamp(0, n as isize - 1) as usize
}
fn up(r: Rect, y: f32) -> f32 {
    ((r.max.y - y) / r.height()).clamp(0.0, 1.0)
}

/// A file that was read, and how it looks.
pub(crate) struct Take {
    pub name: String,
    pub audio: Audio,
    /// The lowest and highest point of each column.
    pub peaks: Vec<(f32, f32)>,
}
type Done = Result<(Arc<Take>, Wish, Converted), String>;
#[derive(Default)]
enum Work {
    #[default]
    None,
    Asking(Dialog, usize),
    Converting(Receiver<Done>, usize),
}

/// What an open window remembers of it.
#[derive(Default)]
pub(crate) struct Desk {
    pub page: u8,
    pub paper: compose::Paper,
    pub harmonic: u8,
    pub time: usize,
    pub segment: usize,
    pub whole: bool,
    /// The name while it is being typed.
    pub typing: Option<String>,
    pub message: Option<String>,
    /// The sound the pages show, as it was at this version of the bank.
    pub sound: Sound,
    seen: Option<(usize, u32)>,
    pub names: Vec<(String, u8)>,
    pub take: Option<Arc<Take>>,
    pub wish: Wish,
    pub got: Option<(f64, f32, bool, (f64, f64))>,
    /// The slot that the file went into.
    pub into: usize,
    work: Work,
    /// A file is held over the panel.
    pub over: bool,
    /// Before the last change: the slot, the sound and its loop.
    before: Option<(usize, Sound, [f32; 4])>,
    /// Where the pen was last, so that a quick stroke has no gaps.
    pen: Option<(usize, f32)>,
    moving: Option<(Instant, Vec<u32>)>,
    /// Parameters the mouse moves without a control of their own.
    held: Vec<usize>,
    /// The composer as it was last frame.
    heard: Option<u32>,
}
const EVERY: Duration = Duration::from_millis(40);

impl Desk {
    pub fn busy(&self) -> bool {
        matches!(self.work, Work::Converting(..))
    }
    /// Whose tools are up.
    pub fn kit(&self) -> u8 {
        if self.page == COMPOSE && self.paper.song { SONG } else { self.page }
    }
    fn say(&mut self, t: impl Into<String>) {
        self.message = Some(t.into().to_uppercase());
    }
    /// Takes the chosen sound out of the bank if it has changed.
    pub fn refresh(&mut self, b: &Bank, slot: usize) {
        let now = Some((slot, b.version()));
        if self.seen == now { return }
        (self.sound, self.seen) = (b.sound(slot), now);
        self.names = b.names().into();
    }
    /// Whether the voices are no longer where they were drawn.
    pub fn moved(&mut self, sh: &Shared) -> bool {
        if self.moving.as_ref().is_some_and(|(at, _)| at.elapsed() < EVERY) { return false }
        let was = self.moving.take();
        self.look(sh);
        was.map(|w| w.1) != self.moving.as_ref().map(|m| m.1.clone())
    }
    pub fn look(&mut self, sh: &Shared) {
        let shown = matches!(self.page, SOUNDS | CONTROL | RELIEF | DRAW | COMPOSE);
        self.moving = Some((Instant::now(), if shown { (0..3 * VOICES + 8).filter(|i| self.page == COMPOSE || *i < 3 * VOICES).map(|i| sh.screen.get(i).to_bits()).collect() } else { Vec::new() }));
    }
    pub fn digest(&self, now: &mut Vec<u32>) {
        now.extend([self.page as u32 | (self.harmonic as u32) << 8 | (self.time as u32) << 16 | (self.whole as u32) << 24, self.segment as u32,
            self.busy() as u32 + 2 * self.over as u32 + 4 * self.take.is_some() as u32, self.seen.map_or(0, |s| s.1), self.into as u32]);
        now.extend([self.wish.start, self.wish.end, self.wish.rate.unwrap_or(0.0)].map(|x| (x as f32).to_bits()));
        now.push(self.wish.root.unwrap_or(0.0).to_bits());
        for t in [&self.typing, &self.message].into_iter().flatten() {
            now.push(t.len() as u32);
            now.extend(t.bytes().map(u32::from));
        }
    }
}

pub(crate) fn at(d: &Desk, p: Pos2) -> Option<Part> {
    if !SCREEN.contains(p) { return None }
    if let Some(n) = (0..PAGES.len() as u8).find(|n| tab(*n).contains(p)) { return Some(Part::Page(n)) }
    if NAME.contains(p) { return Some(Part::Name) }
    if let Some(n) = (0..tools(d.kit()).len()).find(|n| tool(*n).contains(p)) { return Some(Part::Tool(n as u8)) }
    let g = graph(d.page);
    match d.page {
        COMPOSE => compose::at(&d.paper, p),
        SOUNDS => (0..SLOTS as u8).find(|n| slot(*n).contains(p)).map(Part::Slot).or_else(|| (0..factory::NAMES.len() as u8).find(|n| built(*n).contains(p)).map(Part::Built)),
        HARMONY => (0..=HARMONICS as u8).find(|n| line(*n).contains(p)).map(Part::Line).or(g.expand(6.0).contains(p).then_some(Part::Graph)),
        WAVES | DRAW if strip(d.page).expand(4.0).contains(p) => Some(Part::Strip),
        WAVES | DRAW if g.expand(6.0).contains(p) => Some(Part::Graph),
        // the bar under the wave has the loop, and the one above it the start
        CONTROL if (g.max.y..g.max.y + 22.0).contains(&p.y) && g.expand(8.0).x_range().contains(p.x) => Some(Part::Loop(2)),
        CONTROL if (g.min.y - 14.0..g.min.y + 4.0).contains(&p.y) && g.expand(8.0).x_range().contains(p.x) => Some(Part::Loop(3)),
        SAMPLE => {
            for row in 0..2 {
                for (n, part) in [Part::Less(row), Part::More(row), Part::Auto(row)].into_iter().enumerate() { if step(row, n as u8).contains(p) { return Some(part) } }
            }
            let a = d.take.as_ref()?;
            if !g.expand(10.0).contains(p) { return None }
            let [from, to] = marks(a, &d.wish).map(|t| g.min.x + g.width() * t);
            Some(Part::Mark(((p.x - to).abs() < (p.x - from).abs()) as u8))
        }
        _ => None,
    }
}
/// The part that is taken, as fractions of the file.
pub(crate) fn marks(a: &Take, w: &Wish) -> [f32; 2] {
    let long = (a.audio.samples.len() as f64 / a.audio.rate).max(1e-9);
    [w.start / long, if w.end <= 0.0 { 1.0 } else { w.end / long }].map(|x| x.clamp(0.0, 1.0) as f32)
}

/// What the foot of the screen says about what the mouse is on.
pub(crate) fn says(d: &Desk, part: Option<Part>) -> String {
    let Some(part) = part else { return String::new() };
    match part {
        Part::Slot(n) if d.page == COMPOSE => format!("LINE {} PLAYS SOUND {}: ONE NOTE AT A TIME", n + 1, n + 1),
        Part::Staff(_) | Part::Grid(_) | Part::Place(_) => compose::says(&d.paper, part),
        Part::Less(n) | Part::More(n) if n >= compose::KEY => compose::says(&d.paper, part),
        Part::Page(n) => format!("PAGE {}  {}", PAGES[n as usize].0, ["THE EIGHT SOUNDS, THEIR KEYS AND LEVELS", "EACH HARMONIC'S LOUDNESS OVER TIME", "ALL HARMONICS AT ONE TIME", "THE WAVE ITSELF, ONE SEGMENT AT A TIME", "LOOP, FILTER, ENVELOPE, VIBRATO AND TOUCH OF ONE SOUND", "A RECORDING FROM A FILE", "THE WHOLE SOUND AS A RELIEF", "PATTERNS FOR THE EIGHT SOUNDS, AND SONGS OF THEM, IN TIME WITH THE HOST"][n as usize]),
        Part::Slot(n) => format!("SOUND {}  THE OTHER PAGES WORK ON THIS ONE", n + 1),
        Part::Name => "CLICK TO TYPE ANOTHER NAME, RETURN WHEN DONE".into(),
        Part::Built(n) => format!("PUTS {} INTO THE CHOSEN SOUND", factory::NAMES[n as usize]),
        Part::Line(n) if n as usize == HARMONICS => "THE LOUDNESS OF THE WHOLE SOUND OVER TIME, ON TOP OF THE HARMONICS".into(),
        Part::Line(n) => format!("HARMONIC {}", n + 1),
        Part::Graph if matches!(d.page, HARMONY | WAVES) && !d.sound.drawn && !(d.page == HARMONY && d.harmonic as usize == HARMONICS) => "DRAW, THEN COMPUTE: THIS WAVE ISN'T MADE FROM HARMONICS YET".into(),
        Part::Graph => "DRAW WITH THE MOUSE".into(),
        Part::Tool(n) => tools(d.kit()).get(n as usize).map_or(String::new(), |t| t.2.into()),
        Part::Strip => if d.page == DRAW { format!("SEGMENT {} OF {SEGMENTS}", d.segment + 1) } else { format!("TIME {} OF {TIMES}", d.time + 1) },
        Part::Loop(3) => "DRAG WHERE A NOTE STARTS".into(),
        Part::Loop(_) => "DRAG THE LOOP'S ENDS, OR ITS MIDDLE TO MOVE IT".into(),
        Part::Mark(n) => format!("DRAG WHERE THE PART THAT IS TAKEN {}", ["STARTS", "ENDS"][n as usize]),
        Part::Less(n) | Part::More(n) => ["THE NOTE THE RECORDING IS OF: A SEMITONE LOWER OR HIGHER", "THE RATE IT IS KEPT AT: LOWER IS LONGER AND DULLER, HIGHER SHORTER AND BRIGHTER"][n as usize].into(),
        Part::Auto(n) => ["FINDS THE NOTE IN THE RECORDING", "TAKES THE RATE THAT SUITS THE LENGTH"][n as usize].into(),
    }
}

fn set(s: &ParamSetter, p: &P1, plain: f32) {
    let v = unsafe { p.ptr.preview_normalized(plain) };
    if p.snap(v) != p.value() { p.set_once(s, v) }
}
/// The same between `begin` and `end`.
fn slide(s: &ParamSetter, p: &P1, plain: f32) {
    let v = unsafe { p.ptr.preview_normalized(plain) };
    if p.snap(v) != p.value() { p.set(s, v) }
}
fn loop_of(m: &Monitor, ps: &[P1], slot: usize) -> [f32; 4] {
    (m.looped)(slot).map(|i| ps[i].plain())
}
pub(crate) fn chosen(m: &Monitor, ps: &[P1]) -> usize {
    (ps[m.sound as usize].plain().round() as usize).min(SLOTS - 1)
}

/// The keys while a name is typed. As on the studio's page, the focus is what makes the host leave them to the panel.
pub(super) fn typed<P: Params>(ctx: &egui::Context, s: &ParamSetter, ed: &Editor<P>, m: &Monitor, ps: &[P1], d: &mut Desk) {
    let id = egui::Id::new("sound name");
    let Some(name) = &mut d.typing else {
        ctx.memory_mut(|m| m.surrender_focus(id));
        return;
    };
    ctx.check_for_id_clash(id, NAME, "");
    ctx.memory_mut(|m| m.request_focus(id));
    let mut done = None;
    ctx.input(|i| for e in &i.events {
        match e {
            egui::Event::Text(t) => name.extend(t.to_uppercase().chars().filter(|c| c.is_ascii() && !c.is_control()).take(synth_samples::NAME.saturating_sub(name.len()))),
            egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => { name.pop(); }
            egui::Event::Key { key: egui::Key::Enter, pressed: true, .. } => done = Some(true),
            egui::Event::Key { key: egui::Key::Escape, pressed: true, .. } => done = Some(false),
            _ => {}
        }
    });
    if done == Some(true) { name_it(s, ed, m, ps, d) }
    if done.is_some() { d.typing = None }
}
/// Takes the name that was typed.
pub(super) fn name_it<P: Params>(s: &ParamSetter, ed: &Editor<P>, m: &Monitor, ps: &[P1], d: &mut Desk) {
    let (Some(b), Some(name)) = (&ed.surface.bank, d.typing.take()) else { return };
    let name = synth_samples::tidy_name(&name);
    if name.is_empty() || name == d.sound.name { return }
    keep(ed, m, ps, d, chosen(m, ps));
    b.edit(chosen(m, ps), |s| s.name = name);
    cables::changed(s, ps);
}

fn read(path: &Path) -> Result<(Arc<Take>, Wish), String> {
    let audio = file::open(path)?;
    let (from, to) = convert::trim(&audio);
    let wish = Wish { start: from as f64 / audio.rate, end: to as f64 / audio.rate, ..Wish::default() };
    let n = audio.samples.len();
    let columns = 928.min(n.max(1));
    let peaks = (0..columns).map(|i| audio.samples[i * n / columns..((i + 1) * n / columns).max(i * n / columns + 1).min(n)].iter().fold((0.0f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)))).collect();
    let name = path.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    Ok((Arc::new(Take { name, audio, peaks }), wish))
}
/// Reads a file, or takes another part of one, in a thread of its own.
fn start(d: &mut Desk, slot: usize, what: impl FnOnce() -> Result<(Arc<Take>, Wish), String> + Send + 'static) {
    let (done, wait) = channel();
    let work = move || {
        let _ = done.send(what().and_then(|(take, wish)| {
            let got = convert::convert(&take.audio, &take.name, &wish)?;
            Ok((take, wish, got))
        }));
    };
    match std::thread::Builder::new().name("sample".into()).spawn(work) {
        Ok(_) => {
            d.message = None;
            d.work = Work::Converting(wait, slot);
        }
        Err(_) => d.say("the computer has no room to work on it"),
    }
}
fn load(d: &mut Desk, slot: usize, path: PathBuf) {
    start(d, slot, move || read(&path));
}
/// Takes the part between the marks again.
fn again(d: &mut Desk) {
    let (Some(take), wish, slot) = (d.take.clone(), d.wish, d.into) else { return };
    start(d, slot, move || Ok((take, wish)));
}

/// Once a frame: files that were dropped, and what the dialog and the thread have come to.
pub(super) fn attend<P: Params>(ctx: &egui::Context, s: &ParamSetter, ed: &Editor<P>, m: &Monitor, ps: &[P1], d: &mut Desk) {
    ctx.data_mut(|x| x.insert_temp(egui::Id::new("takes files"), true));
    let (over, dropped) = ctx.input(|i| (!i.raw.hovered_files.is_empty(), i.raw.dropped_files.iter().find_map(|f| f.path.clone())));
    d.over = over;
    if let Some(c) = &ed.surface.composer {
        compose::attend(&ed.surface, m, ps, &mut d.paper);
        // what is recorded belongs to the project
        let now = c.version();
        if c.record.load(Relaxed) && d.heard.is_some_and(|v| v != now) { cables::changed(s, ps) }
        d.heard = Some(now);
    }
    if let Some(path) = dropped {
        d.page = SAMPLE;
        load(d, chosen(m, ps), path);
    }
    match std::mem::take(&mut d.work) {
        Work::Asking(mut dialog, slot) => match dialog.answer() {
            None => d.work = Work::Asking(dialog, slot),
            Some(Some(path)) => load(d, slot, path),
            Some(None) => {}
        },
        Work::Converting(wait, slot) => match wait.try_recv() {
            Ok(Ok((take, wish, got))) => {
                keep(ed, m, ps, d, slot);
                let Some(b) = &ed.surface.bank else { return };
                let seconds = got.taken.1 - got.taken.0;
                d.got = Some((got.rate, got.root, got.sure, got.taken));
                b.put(slot, got.sound);
                for (i, v) in (ed.library.looped)(slot, got.looped) { set(s, &ps[i], v) }
                cables::changed(s, ps);
                d.say(format!("{} IS SOUND {}: {seconds:.2} S AT {:.0} HZ", take.name, slot + 1, got.rate));
                (d.take, d.wish, d.into) = (Some(take), wish, slot);
            }
            Ok(Err(e)) => d.say(e),
            Err(TryRecvError::Empty) => d.work = Work::Converting(wait, slot),
            Err(TryRecvError::Disconnected) => d.say("the file could not be read"),
        },
        Work::None => {}
    }
}

/// Remembers a sound before it changes.
fn keep<P: Params>(ed: &Editor<P>, m: &Monitor, ps: &[P1], d: &mut Desk, slot: usize) {
    if let Some(b) = &ed.surface.bank { d.before = Some((slot, b.sound(slot), loop_of(m, ps, slot))) }
}

pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, m: &Monitor, ps: &[P1], d: &mut Desk, part: Part, at: Pos2) {
    let Some(b) = &ed.surface.bank else { return };
    let n = chosen(m, ps);
    d.message = None;
    if d.page == COMPOSE && compose::press(&ed.surface, s, m, ps, d, n, part, at) { return }
    match part {
        Part::Page(p) => d.page = p,
        Part::Slot(k) => set(s, &ps[m.sound as usize], k as f32),
        Part::Name => d.typing = Some(d.typing.take().unwrap_or_default()),
        Part::Built(k) => {
            let name = factory::NAMES[k as usize];
            let Some(sound) = factory::get(name) else { return };
            keep(ed, m, ps, d, n);
            b.put(n, sound);
            for (i, v) in (ed.library.looped)(n, factory::looped(name)) { set(s, &ps[i], v) }
            cables::changed(s, ps);
        }
        Part::Line(k) => d.harmonic = k,
        Part::Graph => {
            keep(ed, m, ps, d, n);
            d.pen = None;
            stroke(b, n, d, at);
        }
        Part::Tool(k) => {
            if let Some(t) = tools(d.kit()).get(k as usize) { work(s, ed, m, ps, d, n, t.1) }
        }
        Part::Strip | Part::Loop(_) | Part::Mark(_) => {
            d.pen = None;
            if let Part::Loop(k) = part {
                keep(ed, m, ps, d, n);
                // one move for the host, from press to release
                d.held = if k == 3 { vec![(m.looped)(n)[3]] } else { (m.looped)(n)[1..3].to_vec() };
                for i in &d.held { ps[*i].begin(s) }
            }
            drag(s, ed, m, ps, d, part, at);
        }
        Part::Less(0) | Part::More(0) => {
            let Some((_, root, ..)) = d.got else { return };
            let by = if matches!(part, Part::More(_)) { 1.0 } else { -1.0 };
            d.wish.root = Some((d.wish.root.unwrap_or(root).round() + by).clamp(0.0, 127.0));
            again(d);
        }
        Part::Less(_) | Part::More(_) => {
            let Some((rate, ..)) = d.got else { return };
            let by = if matches!(part, Part::More(_)) { 2f64.powf(1.0 / 6.0) } else { 0.5f64.powf(1.0 / 6.0) };
            d.wish.rate = Some((d.wish.rate.unwrap_or(rate) * by).clamp(convert::RATES.0, convert::RATES.1));
            again(d);
        }
        Part::Auto(k) => {
            if k == 0 { d.wish.root = None } else { d.wish.rate = None }
            again(d);
        }
        Part::Staff(_) | Part::Grid(_) | Part::Place(_) => {}
    }
}

/// Draws with the pen from where it was to here.
fn stroke(b: &Bank, n: usize, d: &mut Desk, at: Pos2) {
    let g = graph(d.page);
    let points = match d.page { HARMONY => TIMES, WAVES => HARMONICS, DRAW => SEGMENT, _ => return };
    let (i, v) = (along(g, at.x, points), up(g, at.y));
    let (j, w) = d.pen.replace((i, v)).unwrap_or((i, v));
    let (page, line, time, segment) = (d.page, d.harmonic as usize, d.time, d.segment);
    b.edit(n, |s| {
        for k in i.min(j)..=i.max(j) {
            let x = if i == j { v } else { w + (v - w) * (k as f32 - j as f32) / (i as f32 - j as f32) };
            match page {
                HARMONY if line == HARMONICS => s.energy[k] = (x * 255.0).round() as u8,
                HARMONY => s.harmonics[k][line] = (x * 255.0).round() as u8,
                WAVES => s.harmonics[time][k] = (x * 255.0).round() as u8,
                _ => {
                    s.wave[segment * SEGMENT + k] = synth_samples::code(2.0 * x - 1.0);
                    s.drawn = false;
                }
            }
        }
        if s.drawn && !(page == HARMONY && line == HARMONICS) { make::compute(s) }
    });
}

/// A button at the right of the page.
fn work<P: Params>(s: &ParamSetter, ed: &Editor<P>, m: &Monitor, ps: &[P1], d: &mut Desk, n: usize, what: Do) {
    let Some(b) = &ed.surface.bank else { return };
    if d.page == COMPOSE {
        if let Err(e) = compose::work(&ed.surface, s, m, ps, &mut d.paper, n, what) { d.say(e) }
        return;
    }
    match what {
        Do::Scope => return d.whole = !d.whole,
        Do::Load => return match Dialog::ask("choose file with prompt \"A recording for the sampler (WAV or AIFF)\" of type {\"wav\", \"wave\", \"aif\", \"aiff\", \"aifc\"}") {
            Ok(x) => d.work = Work::Asking(x, n),
            Err(_) => d.say("no file dialog here: drop a file on the screen"),
        },
        Do::Whole => {
            let Some(t) = &d.take else { return d.say("load a file first") };
            let (from, to) = convert::trim(&t.audio);
            (d.wish.start, d.wish.end) = (from as f64 / t.audio.rate, to as f64 / t.audio.rate);
            return again(d);
        }
        Do::Undo => {
            let Some((slot, sound, looped)) = d.before.take() else { return d.say("nothing to undo") };
            keep(ed, m, ps, d, slot);
            b.put(slot, sound);
            for (i, v) in (m.looped)(slot).into_iter().zip(looped) { set(s, &ps[i], v) }
            return cables::changed(s, ps);
        }
        _ => {}
    }
    keep(ed, m, ps, d, n);
    let (page, line, time, segment, whole) = (d.page, d.harmonic as usize, d.time, d.segment, d.whole);
    let [_, start, len, _] = loop_of(m, ps, n);
    let mut new = None;
    b.edit(n, |s| {
        let mut put = |k: usize, v: u8| if line == HARMONICS { s.energy[k] = v } else { s.harmonics[k][line] = v };
        let ramp = |k: usize| (255.0 * k as f32 / (TIMES - 1) as f32).round() as u8;
        match what {
            Do::Analyse => make::analyse(s),
            Do::Compute => make::compute(s),
            Do::Zero if page == WAVES => s.harmonics[time] = [0; HARMONICS],
            Do::Zero => for k in 0..TIMES { put(k, 0) },
            Do::ZeroAll => s.harmonics = [[0; HARMONICS]; TIMES],
            Do::Rise => for k in 0..TIMES { put(k, ramp(k)) },
            Do::Fall => for k in 0..TIMES { put(k, 255 - ramp(k)) },
            Do::Copy if page == WAVES => for k in time..TIMES { s.harmonics[k] = s.harmonics[time] },
            Do::Copy => make::fill(s, segment, segment..SEGMENTS),
            Do::Ramp => {
                let (a, z) = (s.harmonics[time], s.harmonics[TIMES - 1]);
                for k in time..TIMES {
                    let x = (k - time) as f32 / (TIMES - 1 - time).max(1) as f32;
                    for h in 0..HARMONICS { s.harmonics[k][h] = (a[h] as f32 + (z[h] as f32 - a[h] as f32) * x).round() as u8 }
                }
            }
            Do::Work(t) => {
                make::apply(s, t, if whole { 0..SEGMENTS } else { segment..segment + 1 });
                s.drawn = false;
            }
            Do::Blend => new = make::blend(s, start as usize - 1, len as usize),
            _ => {}
        }
        if s.drawn && matches!(what, Do::Zero | Do::ZeroAll | Do::Rise | Do::Fall | Do::Copy | Do::Ramp) { make::compute(s) }
    });
    match (what, new) {
        (Do::Blend, Some((at, len))) => for (i, v) in (m.looped)(n).into_iter().zip([1.0, at as f32 + 1.0, len as f32]) { set(s, &ps[i], v) },
        (Do::Blend, None) => d.say("the loop is too short to blend"),
        (Do::Analyse, _) => d.say("these are its harmonics. compute makes the wave from them"),
        _ => {}
    }
    cables::changed(s, ps);
}

pub(super) fn drag<P: Params>(s: &ParamSetter, ed: &Editor<P>, m: &Monitor, ps: &[P1], d: &mut Desk, part: Part, at: Pos2) {
    let Some(b) = &ed.surface.bank else { return };
    let n = chosen(m, ps);
    if d.page == COMPOSE { return compose::drag(&ed.surface, s, ps, d, part, at) }
    let g = graph(d.page);
    match part {
        Part::Graph => {
            let to = Some((along(g, at.x, match d.page { HARMONY => TIMES, WAVES => HARMONICS, _ => SEGMENT }), up(g, at.y)));
            if d.pen != to { stroke(b, n, d, at) }
        }
        Part::Strip if d.page == WAVES => d.time = along(strip(WAVES), at.x, TIMES),
        Part::Strip => d.segment = along(strip(DRAW), at.x, SEGMENTS),
        Part::Loop(3) => slide(s, &ps[(m.looped)(n)[3]], along(g, at.x, SEGMENTS) as f32 + 1.0),
        Part::Loop(_) => {
            let [on, start, len, _] = loop_of(m, ps, n);
            let (from, to) = (start - 1.0, (start - 1.0 + len).min(SEGMENTS as f32));
            let x = (at.x - g.min.x) / g.width() * SEGMENTS as f32;
            // what the pen took hold of: an end, or the middle, and how far into the loop
            let (end, grip) = *d.pen.get_or_insert_with(|| {
                let near = (to - from).min(12.0) / 3.0 + 1.0;
                (if (x - from).abs() < near { 0 } else if (x - to).abs() < near { 1 } else { 2 }, x - from)
            });
            let i = (m.looped)(n);
            let (a, z) = match end {
                0 => (x.round().clamp(0.0, to - 1.0), to),
                1 => (from, x.round().clamp(from + 1.0, SEGMENTS as f32)),
                _ => { let a = (x - grip).round().clamp(0.0, SEGMENTS as f32 - (to - from)); (a, a + to - from) }
            };
            if on < 0.5 { set(s, &ps[i[0]], 1.0) }
            slide(s, &ps[i[1]], a + 1.0);
            slide(s, &ps[i[2]], z - a);
        }
        Part::Mark(k) => {
            let Some(t) = &d.take else { return };
            let long = t.audio.samples.len() as f64 / t.audio.rate;
            let x = ((at.x - g.min.x) / g.width()).clamp(0.0, 1.0) as f64 * long;
            let end = if d.wish.end <= 0.0 { long } else { d.wish.end };
            let least = (0.01f64).min(long);
            if k == 0 { d.wish.start = x.min(end - least).max(0.0) } else { d.wish.end = x.max(d.wish.start + least).min(long) }
        }
        _ => {}
    }
}
pub(super) fn release(sh: &Shared, s: &ParamSetter, ps: &[P1], d: &mut Desk, part: Part) {
    match part {
        Part::Staff(_) | Part::Place(_) => compose::release(sh, s, ps, &mut d.paper),
        Part::Graph => cables::changed(s, ps),
        Part::Mark(_) => again(d),
        _ => {}
    }
    for i in d.held.drain(..) { ps[i].end(s) }
    d.pen = None;
}

/// The lowest and highest point of each of `n` columns.
pub(crate) fn peaks(wave: &[u8; LENGTH], n: usize) -> Vec<(f32, f32)> {
    (0..n).map(|i| wave[i * LENGTH / n..(i + 1) * LENGTH / n].iter().fold((1.0f32, -1.0f32), |(a, b), x| { let x = synth_samples::level(*x); (a.min(x), b.max(x)) })).collect()
}
