//! How the buttons of the `digital` look work: 32 of them choose a voice, or with EDIT or FUNCTION lit a parameter, which the data
//! slider and the NO and YES buttons then set. The others store voices, compare, and load and save cartridges.

use super::*;
use crate::draw::digital::{TRAVEL, place};
use crate::library::plain_name;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// What a synth puts on the buttons.
pub struct Membrane {
    /// The panel's height with its drawer open.
    pub open: u32,
    /// What is printed above each button, for editing, and below it, for its function. Lines are parted by `\n`.
    pub edit: [&'static str; 32],
    pub function: [&'static str; 32],
    /// Names over several of them: the first button, the last, the name.
    pub edit_groups: &'static [(usize, usize, &'static str)],
    pub function_groups: &'static [(usize, usize, &'static str)],
    /// The parameters a button chooses, one after the other when it is pressed again: button, whether as a function, operator.
    pub pick: fn(usize, bool, usize) -> Vec<usize>,
    pub operators: usize,
    /// The first so many buttons switch their parameter at once while editing.
    pub toggles: usize,
    /// The function button that starts a new voice.
    pub init: usize,
    /// The display's upper line while editing: from the parameters' plain values and the operator.
    pub status: fn(&dyn Fn(usize) -> f32, usize) -> String,
    /// Printed at the top right.
    pub chart: fn(&Sketch),
}
impl PartialEq for Membrane {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Key(u8),
    Store,
    Edit,
    Load,
    Save,
    Internal,
    Cartridge,
    Operator,
    Function,
    No,
    Yes,
    Data,
    Drawer,
}
impl Part {
    /// All but the 32.
    pub const OTHERS: [Part; 12] = [
        Part::Store, Part::Edit, Part::Load, Part::Save, Part::Internal, Part::Cartridge, Part::Operator, Part::Function, Part::No, Part::Yes, Part::Data, Part::Drawer,
    ];
    pub fn number(self) -> u32 {
        match self { Part::Key(n) => n as u32, p => 32 + Self::OTHERS.iter().position(|o| *o == p).unwrap_or(0) as u32 }
    }
}
pub fn at(p: Pos2) -> Option<Part> {
    (0..32).map(Part::Key).chain(Part::OTHERS).find(|k| place(*k).contains(p))
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Mode {
    #[default]
    Play,
    Edit,
    Function,
}

#[derive(Default)]
pub struct Deck {
    pub mode: Mode,
    /// The 32 buttons play the cartridge's voices, not the synth's own.
    pub cartridge: bool,
    /// The button that chose the parameter, and how many times it was pressed again.
    pub picked: Option<(u8, usize)>,
    pub operator: usize,
    /// STORE was pressed: the next of the 32 says where.
    pub armed: bool,
    /// The edited values, while the voice they came from sounds instead.
    pub edited: Option<Vec<f32>>,
    pub message: Option<String>,
    pub(super) dialog: Option<Dialog>,
}

impl Deck {
    pub fn param(&self, m: &Membrane) -> Option<usize> {
        let (n, k) = self.picked?;
        (m.pick)(n as usize, self.mode == Mode::Function, self.operator).get(k).copied()
    }
    /// What the drawing depends on.
    pub fn digest(&self, now: &mut Vec<u32>) {
        let picked = self.picked.map_or(0, |(n, k)| 1 + n as u32 + 32 * k as u32);
        now.extend([self.mode as u32, self.cartridge as u32, picked, self.operator as u32, self.armed as u32, self.edited.is_some() as u32]);
        now.extend(self.message.iter().flat_map(|m| m.bytes()).map(u32::from));
    }
    pub fn message(&self) -> Option<&str> { self.message.as_deref() }
    /// A button of the `COMPACT` look: asks for a file to read, or for one to write the sound to.
    pub fn file<P: Params>(&mut self, ed: &Editor<P>, save: bool) {
        self.message = None;
        let Some(files) = ed.library.files.filter(|_| self.dialog.is_none()) else { return };
        match Dialog::open(save, files) { Ok(x) => self.dialog = Some(x), Err(_) => self.say("NO FILE DIALOG") }
    }
    fn say(&mut self, what: impl Into<String>) {
        self.message = Some(what.into());
    }
}

/// The system's own panel to choose a file, in a process of its own so that the host never waits for it.
pub(super) struct Dialog {
    child: Child,
    save: bool,
    extension: &'static str,
}
impl Dialog {
    pub(super) fn open(save: bool, files: &Files) -> std::io::Result<Self> {
        let ask = if save {
            format!("choose file name with prompt \"Save the cartridge\" default name \"cartridge.{}\"", files.extension)
        } else {
            format!("choose file with prompt \"Load a cartridge or a voice (.{})\"", files.extension)
        };
        Ok(Self { child: Self::run(&ask)?, save, extension: files.extension })
    }
    /// A dialog of these words of AppleScript, for a file to read.
    pub(super) fn ask(ask: &str) -> std::io::Result<Self> {
        Ok(Self { child: Self::run(ask)?, save: false, extension: "" })
    }
    fn run(ask: &str) -> std::io::Result<Child> {
        Command::new("/usr/bin/osascript").args(["-e", "try", "-e", "activate", "-e", "end try", "-e", &format!("POSIX path of ({ask})")])
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
    }
    /// Once it has closed: the file, or none if it was cancelled.
    pub(super) fn answer(&mut self) -> Option<Option<PathBuf>> {
        let status = self.child.try_wait().ok()??;
        let mut path = String::new();
        if let Some(mut out) = self.child.stdout.take() { let _ = out.read_to_string(&mut path); }
        let path = path.strip_suffix('\n').unwrap_or(&path);
        Some((status.success() && !path.is_empty()).then(|| path.into()))
    }
}
impl Drop for Dialog {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|_| "can't open the file")?;
    if !file.metadata().is_ok_and(|m| m.is_file()) { return Err("not a file".into()) }
    let mut bytes = Vec::new();
    file.take(LONGEST + 1).read_to_end(&mut bytes).map_err(|_| "can't read the file")?;
    Ok(bytes)
}
/// The dialog has asked before replacing the file it was given, but not one that only an added ending leads to.
fn write_file(path: &Path, extension: &str, bytes: &[u8]) -> std::io::Result<()> {
    if path.extension().is_some() { return std::fs::write(path, bytes) }
    use std::io::Write;
    std::fs::File::create_new(path.with_extension(extension))?.write_all(bytes)
}

/// Once a frame: what the file dialog has come to.
pub(super) fn attend<P: Params>(s: &ParamSetter, ed: &Editor<P>, ps: &[P1], v: &mut View) {
    let Some(d) = &mut v.deck.dialog else { return };
    let Some(answer) = d.answer() else { return };
    let (save, extension) = (d.save, d.extension);
    v.deck.dialog = None;
    v.menu.book = menu::Book::Play;
    let Some(path) = answer else { return };
    if save {
        // that look has no cartridge to store in: it writes the sound that is on the panel
        let one = ed.panel.style.look == Look::Compact;
        let bytes = if one {
            let name = ed.preset.read().map(|p| plain_name(&p).to_string()).unwrap_or_default();
            ed.library.files.map(|f| (f.write)(&[Sound { name, values: ps.iter().map(|p| (p.id.clone(), p.plain())).collect() }]))
        } else { ed.library.file() };
        let done = bytes.map(|b| write_file(&path, extension, &b));
        v.deck.say(match done { Some(Ok(())) if one => "SOUND SAVED", Some(Ok(())) => "CARTRIDGE SAVED", Some(Err(_)) => "CAN'T WRITE THE FILE", None => "NO CARTRIDGE" });
        return;
    }
    match read_file(&path).and_then(|b| ed.library.load(&b)) {
        Ok(Some(preset)) => {
            let was = v.deck.edited.take();
            v.menu.keep(ed, was.clone().unwrap_or_else(|| ps.iter().map(P1::value).collect()));
            choose(s, ed, ps, &preset, was);
            (v.deck.mode, v.deck.picked) = (Mode::Play, None);
        }
        Ok(None) => {
            (v.deck.mode, v.deck.cartridge, v.deck.picked) = (Mode::Play, true, None);
            v.deck.say("CARTRIDGE LOADED");
            touch(s, ps);
        }
        Err(e) => v.deck.say(e.to_uppercase()),
    }
}

/// The mouse goes down on a part. Returns where the value it drags starts.
pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, ps: &[P1], l: &Layout, v: &mut View, part: Part) -> f32 {
    let Look::Digital(m) = ed.panel.style.look else { return 0.0 };
    let d = &mut v.deck;
    d.message = None;
    // anything but EDIT ends a comparison. The host takes a change in its own time, so what is put back can't be read from `ps` yet
    let was = if part == Part::Edit { None } else { d.edited.take() };
    let chooses = d.mode == Mode::Play && !d.armed && matches!(part, Part::Key(_)) || d.mode == Mode::Function && part == Part::Key(m.init as u8)
        || d.mode == Mode::Play && matches!(part, Part::No | Part::Yes);
    if !chooses && let Some(w) = &was { put(s, &ed.surface, ps, w) }
    let value = |i: usize| was.as_ref().map_or_else(|| ps[i].value(), |w| w[i]);
    if !matches!(part, Part::Key(_) | Part::Store) { d.armed = false }
    let (own, all) = (ed.library.own().len(), ed.library.all());
    match part {
        Part::Key(n) if d.armed => {
            let name = ed.preset.read().map(|p| plain_name(&p).to_string()).unwrap_or_default();
            ed.library.store(n as usize, Sound { name, values: ps.iter().enumerate().map(|(i, p)| (p.id.clone(), p.plain_of(value(i)))).collect() });
            if let Some(p) = ed.library.all().get(own + n as usize) { rename(ed, &p.name) }
            (d.armed, d.mode, d.cartridge, d.picked) = (false, Mode::Play, true, None);
            d.say(format!("STORED IN\nCARTRIDGE {}", n + 1));
            ps[0].set_once(s, value(0)); // see `touch`
        }
        Part::Key(n) if d.mode == Mode::Play => match all.get(n as usize + if d.cartridge { own } else { 1 }) {
            Some(p) => choose(s, ed, ps, p, was),
            None => {
                if let Some(w) = &was { put(s, &ed.surface, ps, w) }
                d.say("NO CARTRIDGE:\nPRESS LOAD");
            }
        },
        Part::Key(n) => {
            let function = d.mode == Mode::Function;
            let list = (m.pick)(n as usize, function, d.operator);
            if function && n as usize == m.init {
                choose(s, ed, ps, &all[0], was);
                d.picked = None;
                d.say("VOICE INIT");
            } else if !function && (n as usize) < m.toggles {
                if let Some(i) = list.first() { ps[*i].set_once(s, 1.0 - value(*i).round()) }
            } else if !list.is_empty() {
                d.picked = Some((n, match d.picked { Some((was, k)) if was == n => (k + 1) % list.len(), _ => 0 }));
            }
        }
        Part::Store => d.armed = !d.armed,
        Part::Edit if d.mode != Mode::Edit => (d.mode, d.picked) = (Mode::Edit, None),
        Part::Edit => match d.edited.take() {
            Some(e) => put(s, &ed.surface, ps, &e),
            None => {
                let name = ed.preset.read().map(|p| p.clone()).unwrap_or_default();
                if let Some(p) = all.iter().find(|p| p.name == name) {
                    d.edited = Some(ps.iter().map(P1::value).collect());
                    load_preset(s, &ed.surface, ps, p, None, None);
                }
            }
        },
        Part::Load | Part::Save => {
            let Some(files) = ed.library.files.filter(|_| d.dialog.is_none()) else { return 0.0 };
            if part == Part::Save && ed.library.file().is_none() {
                d.say("NO CARTRIDGE:\nSTORE A VOICE");
            } else {
                match Dialog::open(part == Part::Save, files) { Ok(x) => d.dialog = Some(x), Err(_) => d.say("NO FILE DIALOG") }
            }
        }
        Part::Internal | Part::Cartridge => (d.mode, d.cartridge, d.picked) = (Mode::Play, part == Part::Cartridge, None),
        Part::Operator => {
            if d.mode == Mode::Edit { d.operator = (d.operator + 1) % m.operators }
            if d.mode == Mode::Function { d.picked = None }
            d.mode = Mode::Edit;
        }
        Part::Function => (d.mode, d.picked) = (Mode::Function, None),
        Part::No | Part::Yes => {
            let by = if part == Part::Yes { 1 } else { -1 };
            match (d.param(m), d.mode) {
                (Some(i), _) => ps[i].set_once(s, value(i) + by as f32 / ps[i].steps().unwrap_or(100) as f32),
                (None, Mode::Play) => {
                    step_preset(s, ed, ps, by, was);
                    let name = ed.preset.read().map(|p| p.clone()).unwrap_or_default();
                    d.cartridge = all.iter().position(|p| p.name == name).is_some_and(|i| i >= own);
                }
                _ => {}
            }
        }
        Part::Data => if let Some(i) = d.param(m) {
            ps[i].begin(s);
            return value(i);
        },
        Part::Drawer => ed.turn_drawer(l),
    }
    0.0
}

/// Moves no parameter, but tells the host that the project has changed: it hears of parameters only, not of the cartridge.
fn touch(s: &ParamSetter, ps: &[P1]) {
    ps[0].set_once(s, ps[0].value());
}

pub(super) fn put(s: &ParamSetter, sh: &Shared, ps: &[P1], values: &[f32]) {
    sh.loaded();
    for (p, v) in ps.iter().zip(values) {
        if (p.value() - v).abs() > 1e-6 { p.set_once(s, *v) }
    }
}

/// Where a drag that starts now would start from.
pub(super) fn held<P: Params>(ed: &Editor<P>, ps: &[P1], d: &Deck) -> f32 {
    let Look::Digital(m) = ed.panel.style.look else { return 0.0 };
    d.param(m).map_or(0.0, |i| ps[i].value())
}

/// `up` is how far the mouse has gone since it went down, when the value was `from`.
#[allow(clippy::too_many_arguments)]
pub(super) fn drag<P: Params>(s: &ParamSetter, ed: &Editor<P>, ps: &[P1], d: &Deck, part: Part, from: f32, up: f32, fine: bool) {
    let Look::Digital(m) = ed.panel.style.look else { return };
    if part != Part::Data { return }
    if let Some(p) = d.param(m).map(|i| &ps[i]) {
        let to = from + up / TRAVEL * if fine { 0.1 } else { 1.0 };
        if p.snap(to) != p.value() { p.set(s, to) }
    }
}
pub(super) fn release<P: Params>(s: &ParamSetter, ed: &Editor<P>, ps: &[P1], d: &Deck, part: Part) {
    let Look::Digital(m) = ed.panel.style.look else { return };
    if part == Part::Data && let Some(i) = d.param(m) { ps[i].end(s) }
}

/// The number on the light, and the display's two lines.
pub(super) fn display(m: &Membrane, ps: &[P1], sh: &Shared, v: &View, preset: &str, library: &Library) -> (String, [String; 2]) {
    let d = &v.deck;
    let all = library.all();
    let at = all.iter().position(|p| p.name == preset);
    let own = library.own().len();
    let number = match (d.mode, d.picked) {
        (Mode::Play, _) => at.filter(|i| *i > 0).map_or("--".into(), |i| if i >= own { i - own + 1 } else { i }.to_string()),
        (_, Some((n, _))) => (n + 1).to_string(),
        _ => String::new(),
    };
    let value = |i: usize| [ps[i].name().to_uppercase(), format!("= {}", ps[i].text(ps[i].value()).to_uppercase())];
    let two = |a: &str, b: &str| [a.to_string(), b.to_string()];
    let lines = if let Some(i) = sh.learning() {
        [String::from("MOVE A CONTROL"), format!("FOR {}", ps[i].name().to_uppercase())]
    } else if let Some(t) = &d.message {
        wrap(t)
    } else if d.armed {
        two("MEMORY STORE", "PRESS 1 TO 32")
    } else if let Some(i) = v.tip.turned() {
        value(i)
    } else if d.edited.is_some() {
        two("COMPARE", plain_name(preset))
    } else {
        match (d.mode, d.param(m)) {
            (Mode::Edit, p) => [(m.status)(&|i| ps[i].plain(), d.operator), p.map_or("CHOOSE 1 TO 32".into(), |i| {
                let [name, value] = value(i);
                format!("{} {value}", name.strip_prefix(&format!("OP{} ", d.operator + 1)).unwrap_or(&name))
            })],
            (Mode::Function, Some(i)) => value(i),
            (Mode::Function, None) => two("FUNCTION CONTROL", "CHOOSE 1 TO 32"),
            (Mode::Play, _) => two(
                match at { Some(i) if i >= own => "CARTRIDGE VOICE", Some(0) => "NEW VOICE", Some(_) => "INTERNAL VOICE", None => "VOICE" },
                if preset.is_empty() { "INIT" } else { plain_name(preset) },
            ),
        }
    };
    (number, lines)
}

/// On two lines, parted at the line break or at a space.
fn wrap(t: &str) -> [String; 2] {
    if let Some((a, b)) = t.split_once('\n') { return [a.into(), b.into()] }
    if t.chars().count() <= 16 { return [t.into(), String::new()] }
    let cut = t.char_indices().take(17).filter(|c| c.1 == ' ').last().map_or(t.len(), |c| c.0);
    [t[..cut].into(), t[cut..].trim_start().into()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_parted_at_a_space() {
        assert_eq!(wrap("THE CHECKSUM IS WRONG"), ["THE CHECKSUM IS", "WRONG"]);
        assert_eq!(wrap("A\nB"), ["A", "B"]);
        assert_eq!(wrap("SHORT"), ["SHORT", ""]);
    }

    #[test]
    fn buttons_do_not_overlap() {
        let all: Vec<Part> = (0..32).map(Part::Key).chain(Part::OTHERS).collect();
        for (i, a) in all.iter().enumerate() {
            assert_eq!(at(place(*a).center()), Some(*a));
            for b in &all[..i] { assert!(!place(*a).shrink(0.1).intersects(place(*b).shrink(0.1)), "{a:?} {b:?}") }
        }
    }

    #[test]
    fn a_saved_file_gets_an_ending_but_never_replaces_another_that_way() {
        let dir = std::env::temp_dir().join(format!("deck-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        write_file(&dir.join("a"), "syx", b"1").unwrap();
        assert_eq!(read_file(&dir.join("a.syx")).unwrap(), b"1");
        assert!(write_file(&dir.join("a"), "syx", b"2").is_err());
        write_file(&dir.join("a.syx"), "syx", b"3").unwrap();
        assert_eq!(read_file(&dir.join("a.syx")).unwrap(), b"3");
        assert!(read_file(&dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
