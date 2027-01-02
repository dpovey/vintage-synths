//! The part every synth shares: an `Instrument` describes the parameters, panel and engine; `Synth<I>` is the plug-in,
//! with the host's side, MIDI, hardware controllers and the editor wired up. An effect that is a plug-in of its own is an
//! `outboard::Effect` instead.

pub mod apart;
mod blocks;
mod check;
pub mod controls;
pub mod effects;
pub mod outboard;
mod released;
mod remote;
#[cfg(doctest)]
mod mistakes;
mod rates;
pub mod settings;

use nih_plug::prelude::*;
use nih_plug::wrapper::clap::Wrapper;
pub use nih_plug::wrapper::clap::{clap_host, clap_plugin};
use nih_plug::params::persist::PersistentField;
use nih_plug::wrapper::state::ParamValue;
use nih_plug_egui::EguiState;
use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::{Arc, OnceLock, RwLock, atomic::{AtomicBool, Ordering::Relaxed}};
pub use synth_panel::glow;
use synth_panel::{Bindings, Editor as PanelEditor, Files, Library, Panel, Preset};
use synth_dsp::arp::Transport;
use synth_dsp::door;
pub use synth_surface::READINGS;
pub use synth_surface::cables::{Board, Jack, Plugged};
pub use synth_surface::score::{NOTES, Note, Score};
pub use synth_surface::screen::{CELLS, Screen};
pub use synth_surface::composer::{self, Composer};
pub use synth_surface::tape::{self, Tape};
pub use synth_surface::Sequencer;
pub use synth_samples::Bank;
use synth_surface::{LAUNCHKEY_61, Recording, Shared, Surface};

/// Makes sound from notes and a patch (everything the panel sets, in plain units).
pub trait Engine: Send {
    type Patch: Copy;
    fn new(sample_rate: f32) -> Self;
    fn note_on(&mut self, note: u8, velocity: f32, p: &Self::Patch);
    fn note_off(&mut self, note: u8, p: &Self::Patch);
    fn pedal(&mut self, on: bool, p: &Self::Patch);
    /// -1..1
    fn bend(&mut self, v: f32);
    /// 0..1
    fn wheel(&mut self, v: f32);
    /// Another way to play with expression, 0..1. What an engine has no use for it ignores.
    fn express(&mut self, _: Expression, _: f32) {}
    /// How hard this one key is pressed, 0..1 (polyphonic aftertouch).
    fn press(&mut self, _note: u8, _pressure: f32) {}
    /// Where a finger is on the panel's ribbon, 0..1 from its left end, or that there is none.
    fn ribbon(&mut self, _: Option<f32>) {}
    /// How hard it presses, 0..1, for a panel that can tell; comes before `ribbon`.
    fn ribbon_press(&mut self, _: f32) {}
    fn all_off(&mut self);
    /// The host starts afresh: nothing that has sounded may be heard any more, and the next note is as the first of a new engine. What the player set
    /// stays as it is: wheels, pressure, pedal, cables, and what is loaded. It comes on the audio thread, so it must not take memory.
    fn reset(&mut self);
    /// Whether the host renders ahead of time, as for a bounce: an engine may then take longer to come closer, and may take memory in `render`.
    fn ahead(&mut self, _: bool) {}
    /// The host's tempo and position, before the notes and samples they are for.
    fn transport(&mut self, _: &Transport) {}
    /// The tempo it keeps by itself, in beats a minute, if it now goes by that instead of the song's: the echo then follows it too.
    fn tempo(&self, _: &Self::Patch) -> Option<f64> { None }
    /// The sound that comes in, mono, for as many samples as the `render` that follows; `side` is the side chain's. Only for an
    /// instrument with `INPUTS`.
    fn hear(&mut self, _main: &[f32], _side: &[f32]) {}
    /// What is plugged into what, before the notes and samples it is for. Only for an instrument with `JACKS`.
    fn cables(&mut self, _: &Plugged) {}
    /// The same for a `MATRIX`; its `version` says whether anything has changed.
    fn pins(&mut self, _: &Board) {}
    /// What its own sequencer has recorded: to be read when its `version` has changed, and written to while it records.
    fn score(&mut self, _: &Score) {}
    /// The same for an instrument with `Sequencer::Tape`, which it may keep: both read and write it as they go.
    fn tape(&mut self, _: &Arc<Tape>) {}
    /// The same for one with `Sequencer::Composer`.
    fn composer(&mut self, _: &Arc<Composer>) {}
    /// Its samples, for an instrument with `SOUNDS`, which it may keep: the panel changes them while it plays.
    fn bank(&mut self, _: &Arc<Bank>) {}
    /// Puts what the panel's displays need on the screen, for a look that has them.
    fn show(&mut self, _: &Screen) {}
    /// Whether the panel's own light is on (`Section::light`).
    fn light(&self) -> bool { false }
    /// What the panel shows besides the parameters, for a look that does. It is drawn again whenever one of them changes.
    fn readings(&self) -> [f32; READINGS] { [0.0; READINGS] }
    /// The step of its pattern that plays, from 0, for a panel that shows one.
    fn step(&self) -> Option<usize> { None }
    /// How far the sound lags behind the notes, in samples of the host, which makes up for it. It may change with a setting.
    fn latency(&self, _: &Self::Patch) -> f32 { synth_dsp::oversample::Decimate2::DELAY }
    /// Fills both channels; at most `BLOCK` samples.
    fn render(&mut self, p: &Self::Patch, left: &mut [f32], right: &mut [f32]);
    /// What the last `render` gave for one of the instrument's `OUTPUTS`, mono.
    fn part(&self, _: usize) -> &[f32] { &[] }
    /// Bit n set: key n is sounding.
    fn sounding(&self) -> u128;
    /// The keys that its arpeggiator or its pattern has struck since this was last asked, for one that may strike a key while it still sounds.
    /// Where strikes come in by other keys too, as a drum's do, they count here as well.
    fn struck(&mut self) -> u128 { 0 }
    /// How hard this key was struck, 0..1, if its arpeggiator or its pattern did it and gives its notes a strength.
    fn strength(&self, _key: u8) -> Option<f32> { None }
    fn silent(&self) -> bool;
}

/// What a keyboard may send besides its wheels, and an `Engine` may follow.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Expression {
    Breath,
    Foot,
    /// The expression pedal, which rests at 1.
    Pedal,
    /// Channel aftertouch.
    Pressure,
    /// The portamento pedal; on from 0.5.
    Portamento,
}

/// What an instrument hears besides notes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Inputs {
    None,
    /// A track or, for a MIDI-controlled effect, whatever its side chain is set to.
    Main,
    /// A track, and a side chain besides.
    MainAndSide,
}
const fn layout(inputs: u32, outputs: u32, side: bool) -> AudioIOLayout {
    AudioIOLayout {
        main_input_channels: NonZeroU32::new(inputs),
        main_output_channels: NonZeroU32::new(outputs),
        aux_input_ports: if side { const { &[new_nonzero_u32(2)] } } else { &[] },
        ..AudioIOLayout::const_default()
    }
}
impl Inputs {
    const fn layouts(self) -> &'static [AudioIOLayout] {
        match self {
            Self::None => const { &[layout(0, 2, false), layout(0, 1, false)] },
            Self::Main => const { &[layout(2, 2, false), layout(1, 2, false), layout(1, 1, false)] },
            Self::MainAndSide => const { &[layout(2, 2, true), layout(1, 2, true), layout(1, 1, true)] },
        }
    }
}

/// With outputs besides the main one, stereo as it is, because the Audio Unit wrapper wants them alike in every layout.
const fn parted(outputs: u32, parts: &'static [&'static str]) -> AudioIOLayout {
    const TWOS: &[NonZeroU32] = &[new_nonzero_u32(2); 16];
    let all = layout(0, outputs, false);
    AudioIOLayout { aux_output_ports: TWOS.split_at(parts.len()).0, names: PortNames { aux_outputs: parts, ..all.names }, ..all }
}

/// Longest run rendered with one patch.
pub const BLOCK: usize = 32;

/// The plug-ins with a `RUN`, which every one's tests compare with this. So does a test the list in docs/using.md.
const PLAY_AND_STOP: [&str; 12] = ["Drum-K66", "Drum-K79", "Drum-L82", "Drum-Ob80", "Drum-R78", "Drum-R80", "Drum-R81", "Drum-R83", "Bass-R81", "Sample-F83", "Table-P82", "Desk-E71"];

pub trait Instrument: 'static {
    const NAME: &'static str;
    const CLAP_ID: &'static str;
    const DESCRIPTION: &'static str;
    /// The parameters' ids in the order `Params` declares them; `params!` and `settings!` make both this and the numbering.
    const IDS: &'static [&'static str];
    /// The ids of the parameters that came after a release, in the order they came, those of the effects among them: an Audio Unit lists them last.
    const ADDED: &'static [&'static str] = effects::ADDED;
    /// The patch library as the build script gathers it: `include_str!(concat!(env!("OUT_DIR"), "/bank.json"))`.
    const PATCHES: &'static str;
    /// What the nine faders and eight knobs of a known keyboard move, left to right.
    const FADERS: &'static [usize];
    const KNOBS: &'static [usize];
    /// What a known keyboard's PLAY and STOP turn on and off, for one that plays a pattern or a sequence by itself. Its second step is forward.
    const RUN: Option<usize> = None;
    /// For a synth that also takes its original's patch files.
    const FILES: Option<&'static Files> = None;
    /// The sockets of its patch panel, in the order the engine numbers them.
    const JACKS: &'static [Jack] = &[];
    /// They are the rows (the outputs) and columns of a pin matrix, where any output goes to any input, and several to one.
    const MATRIX: bool = false;
    /// Which kind of sequencer it has, if it has one that records.
    const SEQUENCER: Sequencer = Sequencer::Score;
    /// It plays samples from a bank of eight, and these are there at first, by the names `synth_samples::factory` makes them by.
    const SOUNDS: &'static [&'static str] = &[];
    /// What is plugged in at first, as a project's text has it: for a synth that is silent without.
    const PLUGGED: &'static str = "";
    /// For one that also takes sound in.
    const INPUTS: Inputs = Inputs::None;
    /// Names of its outputs besides the main one, for parts that can be mixed apart: see `Engine::part`. Not for one with `INPUTS`.
    const OUTPUTS: &'static [&'static str] = &[];
    /// Parameters that belong to the place it is used in rather than to a sound: a patch leaves them as they are, unless it names them.
    const KEPT: &'static [usize] = &[];
    /// Switches that only a press turns on: a patch and a project turn them off, whatever they say.
    const PRESSED: &'static [usize] = &[];
    type Params: Params + Default;
    type Engine: Engine + 'static;
    fn panel() -> Panel;
    /// The parameters to set when a sound comes into this slot, with its loop's first segment and length if it has one, and their plain values.
    fn looped(_slot: usize, _loop: Option<(usize, usize)>) -> Vec<(usize, f32)> { Vec::new() }
    /// Builds the patch from `read(parameter number)`, which gives plain values with hardware moves included.
    fn patch(read: &mut dyn FnMut(usize) -> f32) -> <Self::Engine as Engine>::Patch;
}

/// Numbers the parameters: `enum Ix` with one name per parameter, and `IDS` in the same order.
#[macro_export]
macro_rules! params {
    ($($id:ident),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy)]
        enum Ix { $($id),* }
        const IDS: &[&str] = &[$(stringify!($id)),*];
    };
}

/// Numbers a synth's jacks: `enum J` with one name per jack, and `JACKS` in the same order. Each is `out` or `input` (`out2` or `input2` on a second
/// matrix), its name in files, and its name for people. New ones go at the end.
#[macro_export]
macro_rules! jacks {
    ($($way:ident $name:ident $text:literal),* $(,)?) => {
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum J { $($name),* }
        pub const JACKS: &[$crate::Jack] = &[$($crate::Jack::$way(stringify!($name), $text)),*];
    };
}

/// Whether this program makes its synths itself, as the app does, and no host with songs plays them.
static ALONE: AtomicBool = AtomicBool::new(false);

/// A synth to be run inside another program, through the same CLAP interface a host uses.
#[derive(Clone, Copy)]
pub struct Linked {
    /// Its CLAP ID.
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Makes a `clap_plugin` for this host, on the thread CLAP is to call the main one. Then call its `init`; its own
    /// `destroy` frees it. nih-plug logs only if the program sets up a logger.
    ///
    /// # Safety
    /// The host must stay valid for as long as the plug-in lives.
    pub create: unsafe fn(host: *const clap_host) -> *const clap_plugin,
}

impl Linked {
    pub const fn new<I: Instrument>() -> Self {
        Self { id: I::CLAP_ID, name: I::NAME, about: I::DESCRIPTION, create: create::<Synth<I>> }
    }
    pub const fn effect<U: outboard::Unit>() -> Self {
        Self { id: U::CLAP_ID, name: U::NAME, about: U::DESCRIPTION, create: create::<outboard::Outboard<U>> }
    }
}

unsafe fn create<P: ClapPlugin>(host: *const clap_host) -> *const clap_plugin {
    ALONE.store(true, Relaxed);
    unsafe { (*Arc::into_raw(Wrapper::<P>::new(host))).clap_plugin.as_ptr() }
}

/// Exports an instrument, tested in blocks of any length, and others that go in the same bundle: `SYNTH`, the first of them, for a program that links the crate and, with the crate's `plugin` feature, the entry
/// points of a plug-in. Those have fixed names, so a program that links several synths must leave the feature off.
#[macro_export]
macro_rules! export {
    ($instrument:ident $(, $more:ident)*) => {
        pub const SYNTH: $crate::Linked = $crate::Linked::new::<$instrument>();
        pub const APART: $crate::apart::Halves = $crate::apart::Halves::new::<$instrument>();
        #[cfg(test)]
        mod blocks_of_any_length {
            use super::*;
            #[test]
            fn sound_the_same() {
                $crate::Synth::<$instrument>::check_blocks(false);
                $($crate::Synth::<$more>::check_blocks(false);)*
            }
            #[test]
            #[ignore = "every patch: takes minutes"]
            fn sound_the_same_with_every_patch() {
                $crate::Synth::<$instrument>::check_blocks(true);
                $($crate::Synth::<$more>::check_blocks(true);)*
            }
        }
        #[cfg(feature = "plugin")]
        use $crate::Synth;
        #[cfg(feature = "plugin")]
        ::nih_plug::nih_export_clap!(Synth<$instrument> $(, Synth<$more>)*);
        #[cfg(feature = "plugin")]
        clap_wrapper::export_auv2!();
        #[cfg(feature = "plugin")]
        clap_wrapper::export_vst3!();
    };
}

/// What is saved with the project: the instrument's parameters and the panel's own state.
#[derive(Params)]
struct Saved<P: Params> {
    #[persist = "window"]
    size: Arc<EguiState>,
    #[persist = "bindings"]
    bindings: Arc<RwLock<Bindings>>,
    #[persist = "preset"]
    preset: Arc<RwLock<String>>,
    /// Voices loaded from the original's patch files; empty for most synths.
    #[persist = "cartridge"]
    cartridge: Arc<RwLock<String>>,
    /// Empty for a synth without jacks.
    #[persist = "cables"]
    cables: Cables,
    /// Empty for a synth without a sequencer that records.
    #[persist = "sequence"]
    sequence: Sequence,
    /// Empty for a synth without samples.
    #[persist = "sounds"]
    sounds: Sounds,
    #[persist = "moves"]
    moves: Moves,
    #[nested]
    inner: P,
    /// After the instrument's own, so that those keep their numbers.
    #[nested(group = "Effects")]
    fx: effects::FxParams,
}

/// The patch cables, saved as text. What plays is this board itself, so the two can't differ.
struct Cables(Arc<Board>);

impl PersistentField<'_, String> for Cables {
    fn set(&self, text: String) {
        self.0.set(&self.0.read(&text));
    }
    fn map<F, R>(&self, f: F) -> R
    where
        F: Fn(&String) -> R,
    {
        f(&self.0.text())
    }
}

fn board<I: Instrument>() -> Arc<Board> {
    let b = if I::MATRIX { Board::matrix(I::JACKS) } else { Board::new(I::JACKS) };
    b.set(&b.read(I::PLUGGED));
    Arc::new(b)
}

/// What the sequencer has recorded, saved as text. Damaged text is no sequence.
struct Sequence(Arc<Shared>);

impl PersistentField<'_, String> for Sequence {
    fn set(&self, text: String) {
        let read = |t: &str| Recording::parse(t, self.0.sequencer());
        if let Ok(r) = read(&text).or_else(|_| read("")) { self.0.play_back(&r) }
    }
    fn map<F, R>(&self, f: F) -> R
    where
        F: Fn(&String) -> R,
    {
        f(&self.0.recorded())
    }
}

/// The bank of samples, saved as text. Damaged text, or none, is the bank it starts with.
struct Sounds(Arc<Shared>, &'static [&'static str]);

impl PersistentField<'_, String> for Sounds {
    fn set(&self, text: String) {
        let Some(b) = &self.0.bank else { return };
        match Bank::parse(&text) { Ok(all) => b.put_all(all), Err(_) => self.0.take_sounds(self.1) }
    }
    fn map<F, R>(&self, f: F) -> R
    where
        F: Fn(&String) -> R,
    {
        f(&self.0.bank.as_ref().map(|b| b.text()).unwrap_or_default())
    }
}

/// What is played but isn't in the parameters yet, as no editor is open to pass it on: knobs turned on a controller, and a patch from outside. A project keeps it
/// beside the parameters, which only the host may set, and `Moves::settle` puts it in them when that project is loaded.
struct Moves {
    shared: Arc<Shared>,
    /// Every parameter with its id. Set once: they are part of what this is part of.
    all: OnceLock<(Arc<Vec<String>>, Vec<ParamPtr>)>,
}
/// Values as the host has them, 0..1, by id, and the patch's name.
type Moved = (BTreeMap<String, f32>, Option<String>);

impl PersistentField<'_, Moved> for Moves {
    /// By now the parameters have them.
    fn set(&self, _: Moved) {
        if let Ok(mut n) = self.shared.pending_name.lock() { *n = None }
        self.shared.forget_moves();
    }
    fn map<F, R>(&self, f: F) -> R
    where
        F: Fn(&Moved) -> R,
    {
        // Safety: the pointers are to what this is a part of
        let host = |p: &ParamPtr| unsafe { p.unmodulated_normalized_value() };
        let values = self.all.get().into_iter().flat_map(|(ids, ptrs)| ids.iter().zip(ptrs).enumerate())
            .filter_map(|(i, (id, p))| Some((id.clone(), self.shared.unsent(i, host(p))?))).collect();
        f(&(values, self.shared.pending_name.lock().ok().and_then(|n| n.clone())))
    }
}
impl Moves {
    fn new(shared: Arc<Shared>) -> Self {
        Self { shared, all: OnceLock::new() }
    }
    /// Puts the moves of a saved state in its parameters. An empty field stays, so that loading it calls `set`.
    fn settle(state: &mut PluginState, all: &dyn Params) {
        let was = state.fields.insert("moves".into(), "[{},null]".into());
        let (values, name) = was.and_then(|t| serde_json::from_str::<Moved>(&t).ok()).unwrap_or_default();
        for (id, p, _) in all.param_map() {
            let Some(v) = values.get(&id).filter(|v| (0.0..=1.0).contains(*v)) else { continue };
            // Safety: `all` outlives the pointers
            let plain = unsafe { p.preview_plain(*v) };
            state.params.insert(id, match p {
                ParamPtr::FloatParam(_) => ParamValue::F32(plain),
                ParamPtr::BoolParam(_) => ParamValue::Bool(plain > 0.5),
                _ => ParamValue::I32(plain.round() as i32),
            });
        }
        if let Some(n) = name { state.fields.insert("preset".into(), serde_json::Value::from(n).to_string()); }
    }
}

/// Makes a saved state fit `all`, today's parameters, and a panel of one of these sizes. A window saved before the panel changed shape
/// would show it small, with a bare strip: forget its size. A parameter that the project is too old to have goes to its
/// default, or loading it would leave, say, an effect on. So does one whose value is damaged; one out of its range goes to
/// the range's end. A project from before patch cables, sequences or samples, or whose aren't text, has none: those there now must go.
fn tidy(state: &mut PluginState, all: &dyn Params, shapes: &[(u32, u32)]) {
    for (id, p, _) in all.param_map() {
        // Safety: `all` outlives the pointers
        let plain = |n| unsafe { p.preview_plain(n) };
        let (ends, default) = ([plain(0.0), plain(1.0)], plain(unsafe { p.default_normalized_value() }));
        let (lo, hi) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
        // the ends are rounded, so a value a hair outside is left alone
        let slack = (hi - lo) * 1e-4;
        let old = state.params.get(&id);
        let new = match p {
            ParamPtr::FloatParam(_) => match old {
                Some(ParamValue::F32(v)) if (lo - slack..=hi + slack).contains(v) => continue,
                Some(ParamValue::F32(v)) if !v.is_nan() => ParamValue::F32(v.clamp(lo, hi)),
                _ => ParamValue::F32(default),
            },
            ParamPtr::IntParam(_) => match old {
                Some(ParamValue::I32(v)) => ParamValue::I32((*v).clamp(lo as i32, hi as i32)),
                _ => ParamValue::I32(default as i32),
            },
            _ => continue,
        };
        state.params.insert(id, new);
    }
    for id in ["cables", "sequence", "sounds"] {
        if state.fields.get(id).is_none_or(|t| serde_json::from_str::<String>(t).is_err()) {
            state.fields.insert(id.into(), "\"\"".into());
        }
    }
    let fits = state.fields.get("window").and_then(|t| serde_json::from_str::<EguiState>(t).ok()).is_some_and(|s| shapes.iter().any(|(w, h)| {
        let (x, y) = (s.size().0 as f32 / *w as f32, s.size().1 as f32 / *h as f32);
        (x / y - 1.0).abs() < 0.02 && (synth_panel::MIN_SCALE - 0.02..=synth_panel::MAX_SCALE + 0.02).contains(&x)
    }));
    if !fits { state.fields.remove("window"); }
}

/// Tells the panel which keys sound and how hard they were struck: one of a keyboard at once, so that none is missed however short it is, and one that
/// the engine plays by itself, or later, when it begins to sound.
struct Told {
    sounding: u128,
    /// How hard the keys that are down were struck; NaN for the others.
    down: [f32; synth_surface::KEYS],
}
impl Default for Told {
    fn default() -> Self {
        Self { sounding: 0, down: [f32::NAN; synth_surface::KEYS] }
    }
}
/// How hard a note counts as struck if nothing says.
const MIDDLE: f32 = 64.0 / 127.0;
impl Told {
    /// After a key's `note_on`: it, if it is heard, and whatever else sounds because of it was struck this hard.
    fn on(&mut self, key: u8, velocity: f32, e: &mut impl Engine, to: &Shared) {
        let key = key & 127;
        self.down[key as usize] = velocity;
        self.look(1 << key, Some(velocity), e, to);
    }
    fn off(&mut self, key: u8, e: &mut impl Engine, to: &Shared) {
        self.down[key as usize & 127] = f32::NAN;
        // not every keyboard says so
        to.press(Some(key), 0.0);
        self.follow(e, to);
    }
    /// After an `all_off`.
    fn clear(&mut self, e: &mut impl Engine, to: &Shared) {
        for key in 0..128 { to.press(Some(key), 0.0) }
        self.down = Self::default().down;
        self.follow(e, to);
    }
    /// After anything else that may change what sounds.
    fn follow(&mut self, e: &mut impl Engine, to: &Shared) {
        self.look(0, None, e, to);
    }
    fn look(&mut self, struck: u128, hard: Option<f32>, e: &mut impl Engine, to: &Shared) {
        let was = std::mem::replace(&mut self.sounding, e.sounding());
        let mut new = self.sounding & (!was | struck | e.struck());
        while new != 0 {
            let key = new.trailing_zeros() as u8;
            new &= new - 1;
            let down = Some(self.down[key as usize]).filter(|v| !v.is_nan());
            to.strike(key, hard.or_else(|| e.strength(key)).or(down).unwrap_or(MIDDLE));
        }
        // last, so that whoever sees a key sound also sees its strike
        if self.sounding != was { to.set_sounding(self.sounding) }
    }
}

pub struct Synth<I: Instrument> {
    params: Arc<Saved<I::Params>>,
    /// The instrument's parameters in the order of `I::IDS`, then the effects'.
    ids: Arc<Vec<String>>,
    ptrs: Vec<ParamPtr>,
    shared: Arc<Shared>,
    surface: Surface,
    engine: I::Engine,
    chain: effects::Chain,
    fx: effects::Values,
    told: Told,
    /// The host's number for the note that each key last started, if it gave one.
    numbers: Box<[Option<i32>; synth_surface::KEYS]>,
    panel_note: u8,
    /// The mouse holds the pitch wheel off centre.
    mouse_bend: bool,
    /// The panel's pitch wheel springs back.
    sprung: bool,
    /// Where the host last said the song is.
    song: Option<f64>,
    /// The last tempo the host gave: some give none while the song is stopped.
    tempo: f64,
    /// How many channels come in.
    channels_in: usize,
    library: Arc<Library>,
    notes: Arc<remote::Notes>,
    remote: Option<remote::Server>,
}

/// "Init", which is every parameter at its default, then the library.
fn presets(json: &str, board: &Board, first: &str, sequencer: Sequencer, sounds: &[&str]) -> Vec<Preset> {
    let library: serde_json::Value = serde_json::from_str(json).expect("the patch library is JSON");
    let text = |v: &serde_json::Value| v.as_str().expect("a patch has a name").to_string();
    let named = |list: &[&str]| (!sounds.is_empty()).then(|| list.iter().map(|n| n.to_string()).collect::<Vec<_>>());
    let mut all = vec![Preset { name: "Init".into(), bank: "house".into(), about: String::new(), values: Vec::new(), cables: board.read(first), sequence: None, sounds: named(sounds), partial: false }];
    all.extend(library.as_array().into_iter().flatten().map(|p| Preset {
        name: text(&p["patch"]["name"]),
        bank: text(&p["bank"]),
        about: p["patch"]["after"].as_str().unwrap_or("").into(),
        values: p["patch"]["values"].as_object().expect("a patch has values").iter()
            .map(|(k, v)| (k.clone(), v.as_f64().expect("patch values are numbers") as f32)).collect(),
        cables: p["patch"]["cables"].as_array().into_iter().flatten()
            .map(|c| board.parse(&text(c)).unwrap_or_else(|e| panic!("{}: {e}", p["patch"]["name"]))).collect(),
        sequence: p["patch"]["sequence"].as_str().map(|t| Recording::parse(t, sequencer).unwrap_or_else(|e| panic!("{}: {e}", p["patch"]["name"]))),
        sounds: p["patch"]["sounds"].as_array().map_or_else(|| named(sounds), |l| Some(l.iter().map(&text).collect())),
        partial: false,
    }));
    all
}

// Safety: the `ParamPtr`s point into `params`, which this struct keeps alive.
unsafe impl<I: Instrument> Send for Synth<I> {}

impl<I: Instrument> Default for Synth<I> {
    fn default() -> Self {
        let size = I::panel().size;
        let mut shared = Shared::default();
        match I::SEQUENCER {
            Sequencer::Score => {}
            Sequencer::Tape => shared.tape = Some(Arc::default()),
            Sequencer::Composer => shared.composer = Some(Arc::default()),
        }
        if !I::SOUNDS.is_empty() { shared.bank = Some(Arc::default()) }
        let shared = Arc::new(shared);
        shared.take_sounds(I::SOUNDS);
        let params = Arc::new(Saved {
            size: EguiState::from_size(size.0, size.1),
            bindings: Default::default(),
            preset: Default::default(),
            cartridge: Default::default(),
            cables: Cables(board::<I>()),
            sequence: Sequence(shared.clone()),
            sounds: Sounds(shared.clone(), I::SOUNDS),
            moves: Moves::new(shared.clone()),
            inner: I::Params::default(),
            fx: Default::default(),
        });
        let map = params.param_map();
        assert!(map.len() < synth_surface::MAX_PARAMS);
        assert!(map.iter().map(|m| m.0.as_str()).take(map.len() - effects::COUNT).eq(I::IDS.iter().copied()), "IDS and Params differ in order");
        let (ids, ptrs) = map.into_iter().map(|m| (m.0, m.1)).unzip::<_, _, Vec<_>, Vec<_>>();
        let ids = Arc::new(ids);
        let _ = params.moves.all.set((ids.clone(), ptrs.clone()));
        let mut library = Library::new(presets(I::PATCHES, &params.cables.0, I::PLUGGED, I::SEQUENCER, I::SOUNDS), I::FILES, params.cartridge.clone());
        library.kept = I::KEPT;
        library.pressed = I::PRESSED;
        library.looped = I::looped;
        Self {
            params, ids, ptrs, shared, surface: Default::default(), engine: I::Engine::new(48000.0),
            chain: effects::Chain::new(48000.0),
            fx: [0.0; effects::COUNT],
            told: Told::default(),
            numbers: Box::new([None; synth_surface::KEYS]),
            panel_note: 0xff,
            mouse_bend: false,
            sprung: !I::panel().style.wheel_stays(),
            song: None,
            tempo: Transport::default().tempo,
            channels_in: 0,
            library: Arc::new(library),
            notes: Arc::default(),
            remote: None,
        }
    }
}

type Patch<I> = <<I as Instrument>::Engine as Engine>::Patch;

/// The sample rates a synth plays at. A host that asks for another, or for one that isn't a number, is told that it can't.
const RATES: std::ops::RangeInclusive<f32> = 1e3..=1e7;

/// Whether the number that comes with it is one: a note's end counts whatever that says.
fn is_real(e: &NoteEvent<()>) -> bool {
    match e {
        NoteEvent::NoteOn { velocity: v, .. } | NoteEvent::PolyTuning { tuning: v, .. } | NoteEvent::PolyPressure { pressure: v, .. }
        | NoteEvent::MidiChannelPressure { pressure: v, .. } | NoteEvent::MidiPitchBend { value: v, .. } | NoteEvent::MidiCC { value: v, .. } => v.is_finite(),
        _ => true,
    }
}

/// For scripts/parameters.sh.
fn list_parameters(name: &str, params: &impl Params) {
    for (n, (id, p, group)) in params.param_map().into_iter().enumerate() {
        // Safety: the pointers are to what `params` owns
        unsafe {
            let default = p.default_normalized_value();
            let texts: Vec<_> = (0..=40).map(|i| i as f32 / 40.0).map(|at| (p.preview_plain(at), p.normalized_value_to_string(at, true))).collect();
            println!("\nPARAMETER {name} {n} {id} {group:?} {:?} {:?} steps {:?} default {} {texts:?}", p.name(), p.unit(), p.step_count(), p.preview_plain(default));
        }
    }
}

impl<I: Instrument> Synth<I> {
    /// Reads every parameter: the effects' go to `fx`.
    fn patch(&mut self) -> Patch<I> {
        let Self { surface, shared, ptrs, fx, .. } = self;
        // Safety: see `Send` above
        let pad = shared.panel_pad.load(Relaxed) as usize;
        let mut read = |i: usize| unsafe {
            let v = if i == pad { 1.0 } else { surface.value(shared, i, ptrs[i].unmodulated_normalized_value()) };
            ptrs[i].preview_plain(v)
        };
        for (i, v) in fx.iter_mut().enumerate() { *v = read(I::IDS.len() + i) }
        I::patch(&mut read)
    }

    fn song(&mut self, t: &nih_plug::prelude::Transport) -> Transport {
        let at = t.pos_beats().filter(|b| t.playing && b.is_finite());
        // a host may say it plays without moving: then only its tempo counts
        let moving = at != self.song;
        self.song = at;
        if let Some(b) = t.tempo.filter(|b| *b > 0.0 && b.is_finite()) { self.tempo = b }
        Transport { tempo: self.tempo, beat: at.filter(|_| moving) }
    }

    /// Hands the engine where the song is and what isn't in the patch: cables, sequences and samples.
    fn connect(&mut self, song: &Transport) {
        let Self { engine, params, shared, .. } = self;
        engine.transport(song);
        if I::MATRIX {
            engine.pins(&params.cables.0);
        } else if !I::JACKS.is_empty() {
            engine.cables(&params.cables.0.now());
        }
        engine.score(&shared.score);
        if let Some(t) = &shared.tape { engine.tape(t) }
        if let Some(c) = &shared.composer { engine.composer(c) }
        if let Some(b) = &shared.bank { engine.bank(b) }
    }

    fn wheel(&mut self, i: usize, v: f32) {
        self.shared.show_wheel(i, v);
        if i == 0 { self.engine.bend(v) } else { self.engine.wheel(v) }
    }

    /// Every key.
    fn let_go(&mut self) {
        self.engine.all_off();
        self.told.clear(&mut self.engine, &self.shared);
        self.numbers.fill(None);
    }
    fn key_up(&mut self, note: u8, p: &Patch<I>) {
        self.numbers[note as usize] = None;
        self.engine.note_off(note, p);
        self.told.off(note, &mut self.engine, &self.shared);
    }
    /// The engine as a new one.
    fn renew(&mut self) {
        self.engine.reset();
        self.told = Told::default();
        self.numbers.fill(None);
        self.shared.set_sounding(0);
        self.shared.let_up();
    }
    /// Renders a stretch and says whether it is a sound. If not, it is silence, and the engine starts anew: what isn't a number would stay in it.
    fn sound(&mut self, p: &Patch<I>, song: &Transport, parts: usize, left: &mut [f32], right: &mut [f32]) -> bool {
        self.engine.render(p, left, right);
        let n = left.len();
        let good = door::is_sound(left, right) && (0..parts).all(|i| door::is_sound(&self.engine.part(i)[..n], &[]));
        if !good {
            self.renew();
            self.connect(song);
            left.fill(0.0);
            right.fill(0.0);
        }
        self.chain.process(&self.fx, self.engine.tempo(p).unwrap_or(song.tempo), left, right);
        good
    }

    fn event(&mut self, e: NoteEvent<()>, p: &Patch<I>) {
        if !is_real(&e) { return }
        match e {
            NoteEvent::NoteOn { note, velocity, voice_id, .. } => {
                let (note, velocity) = (note & 127, velocity.clamp(0.0, 1.0));
                self.numbers[note as usize] = voice_id;
                self.engine.note_on(note, velocity, p);
                self.told.on(note, velocity, &mut self.engine, &self.shared);
            }
            // CLAP writes -1 for "every key"; with a note's number it means only that note
            NoteEvent::NoteOff { note: 0xff, voice_id, .. } | NoteEvent::Choke { note: 0xff, voice_id, .. } => match voice_id {
                None => self.let_go(),
                Some(_) => for note in 0..128 {
                    if self.numbers[note as usize] == voice_id { self.key_up(note, p) }
                },
            },
            NoteEvent::NoteOff { note, .. } | NoteEvent::Choke { note, .. } => self.key_up(note & 127, p),
            NoteEvent::MidiPitchBend { value, .. } => self.wheel(0, value * 2.0 - 1.0),
            // the Audio Unit wrapper turns the pitch wheel into this: a tuning of every note (key -1), 2 semitones at the end
            NoteEvent::PolyTuning { note: 0xff, tuning, .. } => self.wheel(0, (tuning / 2.0).clamp(-1.0, 1.0)),
            // and channel pressure into this
            NoteEvent::PolyPressure { note: 0xff, pressure, .. } | NoteEvent::MidiChannelPressure { pressure, .. } => {
                let pressure = pressure.clamp(0.0, 1.0);
                self.engine.express(Expression::Pressure, pressure);
                self.shared.press(None, pressure);
            }
            NoteEvent::PolyPressure { note, pressure, .. } => {
                let (note, pressure) = (note & 127, pressure.clamp(0.0, 1.0));
                self.engine.press(note, pressure);
                self.shared.press(Some(note), pressure);
            }
            NoteEvent::MidiCC { channel, cc, value, .. } => {
                let ptrs = &self.ptrs;
                let bound = self.surface.cc(
                    &self.shared, channel, cc, value,
                    |i| unsafe { ptrs[i].unmodulated_normalized_value() },
                    |i| unsafe { ptrs[i].step_count() },
                );
                match cc {
                    _ if bound => {}
                    2 => self.engine.express(Expression::Breath, value),
                    4 => self.engine.express(Expression::Foot, value),
                    11 => self.engine.express(Expression::Pedal, value),
                    65 => self.engine.express(Expression::Portamento, value),
                    1 => if !self.shared.rest_modulation(value) { self.wheel(1, value) },
                    64 => self.engine.pedal(value >= 0.5, p),
                    120 => {
                        self.let_go();
                        self.chain.cut();
                    }
                    // reset all controllers
                    121 => {
                        self.wheel(0, 0.0);
                        if !self.shared.rest_modulation(0.0) { self.wheel(1, 0.0) }
                        self.engine.pedal(false, p);
                        for e in [Expression::Breath, Expression::Foot, Expression::Pressure] { self.engine.express(e, 0.0) }
                        self.engine.express(Expression::Pedal, 1.0);
                        for note in 0..128 { self.engine.press(note, 0.0) }
                        self.shared.let_up();
                    }
                    123 => self.let_go(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Default bindings, then the project's own on top. `alone`: channel volume, which a keyboard's volume slider sends, is the synth's volume, or for one without
    /// it its ninth fader. In a host it isn't, because songs send it too.
    fn load_bindings(&self, alone: bool) {
        self.shared.clear_bindings();
        self.shared.bind_profile(&LAUNCHKEY_61, I::FADERS, I::KNOBS);
        if let Some(run) = I::RUN { self.shared.bind_transport(&LAUNCHKEY_61, run) }
        // only a drum machine has one
        if let Some(fill) = I::IDS.iter().position(|x| *x == "fill") { self.shared.bind_drum_buttons(&LAUNCHKEY_61, fill) }
        if alone && let Some(i) = I::IDS.iter().position(|x| *x == "volume").or(I::FADERS.get(8).copied()) {
            for ch in (0..16).filter(|ch| self.shared.binds(*ch, 7).is_none()) { self.shared.bind(ch, 7, i) }
        }
        if let Ok(b) = self.params.bindings.read() {
            for (ch, cc, id) in b.iter() {
                if let Some(i) = self.ids.iter().position(|x| x == id) {
                    self.shared.unbind(i);
                    self.shared.bind(*ch, *cc, i); // 0xff ("none") is not bindable, so it stays unbound
                }
            }
        }
    }

    fn panel_editor(&self) -> PanelEditor<Saved<I::Params>> {
        PanelEditor {
            panel: I::panel(),
            pedals: effects::pedals(I::IDS.len()),
            library: self.library.clone(),
            params: self.params.clone(),
            size: self.params.size.clone(),
            bindings: self.params.bindings.clone(),
            preset: self.params.preset.clone(),
            surface: self.shared.clone(),
            cables: self.params.cables.0.clone(),
            undrawn: Default::default(),
            circuit: None,
        }
    }

    /// Typing in what a setting shows leaves it showing the same, wherever it stands. clap-validator tries only a few places.
    fn check_texts(&self) {
        let wrong: Vec<_> = self.params.param_map().into_iter().filter_map(|(id, p, _)| (0..=2000).find_map(|i| {
            // Safety: the pointers are to what `self.params` owns
            let (shown, again) = unsafe {
                let shown = p.normalized_value_to_string(i as f32 / 2000.0, true);
                let again = p.string_to_normalized_value(&shown).map(|v| p.normalized_value_to_string(v, true));
                (shown, again)
            };
            (again.as_ref() != Some(&shown)).then(|| format!("{id}: {shown:?} becomes {again:?}"))
        })).collect();
        assert!(wrong.is_empty(), "{}: {wrong:#?}", I::NAME);
    }

    /// The panel hears of every key that is struck how hard it was, also of one that is struck again without a pause.
    fn check_strikes() {
        let mut s = Self::default();
        let patch = s.patch();
        let Self { engine, told, shared, .. } = &mut s;
        let key = (36..85).find(|k| {
            engine.note_on(*k, 0.4, &patch);
            told.on(*k, 0.4, engine, shared);
            engine.sounding() != 0
        }).expect("a key that sounds");
        let struck = |shared: &Shared| (0..128u32).filter(|k| engine.sounding() >> k & 1 == 1).map(|k| shared.strikes()[k as usize]).collect::<Vec<_>>();
        let first = struck(shared);
        assert!(first.iter().all(|n| *n == 0x100 | 102), "{}: {first:x?}", I::NAME);
        assert_eq!(shared.sounding(), engine.sounding());
        engine.note_off(key, &patch);
        engine.note_on(key, 0.8, &patch);
        told.on(key, 0.8, engine, shared);
        assert!(shared.strikes().contains(&(0x200 | 204)), "{}", I::NAME);
        engine.note_off(key, &patch);
        told.off(key, engine, shared);
        assert_eq!(shared.sounding(), engine.sounding());
    }

    /// For each synth's tests: the panel shows every parameter once, and presets use real ids and legal values.
    pub fn check_panel_and_presets() {
        Self::check_stack();
        Self::check_strikes();
        Self::check_every_key();
        Self::check_reset();
        Self::check_door();
        Self::check_rates();
        Self::check_levels();
        Self::default().check_texts();
        // an Audio Unit's places go by this list, so one that isn't there moves the others
        for id in effects::ADDED { assert!(I::ADDED.contains(id), "{id} is missing among the added parameters of {}", I::NAME) }
        let s = Self::default();
        s.load_bindings(true);
        let volume = s.shared.binds(0, 7).expect("a volume");
        assert!(I::IDS[volume] == "volume" || !I::IDS.contains(&"volume"));
        assert_eq!(s.shared.binds(15, 7), I::FADERS.get(2).copied(), "a Launchkey MK4's third fader");
        // what was learned wins: this slider for something else, or something else for the volume
        let other = (volume + 1) % I::IDS.len();
        *s.params.bindings.write().unwrap() = vec![(0, 7, I::IDS[other].into())];
        s.load_bindings(true);
        assert_eq!(s.shared.binds(0, 7), Some(other));
        *s.params.bindings.write().unwrap() = vec![(3, 74, I::IDS[volume].into())];
        s.load_bindings(true);
        assert_eq!((s.shared.binds(0, 7), s.shared.binds(3, 74)), (None, Some(volume)));
        s.params.bindings.write().unwrap().clear();
        s.load_bindings(false);
        assert_eq!(s.shared.binds(0, 7), None);
        assert_eq!(PLAY_AND_STOP.contains(&I::NAME), I::RUN.is_some(), "{}: PLAY_AND_STOP and RUN differ", I::NAME);
        if let Some(run) = I::RUN {
            let mut s = Self::default();
            let patch = s.patch();
            s.load_bindings(false);
            for (cc, value, on) in [(115, 1.0, true), (115, 0.0, true), (114, 1.0, false), (114, 0.0, false)] {
                s.event(NoteEvent::MidiCC { timing: 0, channel: 0, cc, value }, &patch);
                assert_eq!(s.shared.playing(run, 0.0) > 0.0, on, "{}: CC {cc} at {value}", I::NAME);
            }
        }
        synth_panel::check::panel(&s.panel_editor());
        if std::env::var_os("LIST_PARAMETERS").is_some() { list_parameters(I::NAME, &s.params) }
        released::check(I::CLAP_ID, &s.params);
        let panel = I::panel();
        for (size, kept) in [(panel.size, true), ((panel.size.0 * 7 / 10, panel.size.1 * 7 / 10), true), (panel.shapes()[panel.shapes().len() - 1], true), ((panel.size.0, panel.size.1 / 2), false)] {
            let window = serde_json::to_string(&*EguiState::from_size(size.0, size.1)).unwrap();
            let mut state = PluginState { version: String::new(), params: Default::default(), fields: [("window".to_string(), window)].into() };
            <Self as Plugin>::filter_state(&mut state);
            assert_eq!(state.fields.contains_key("window"), kept, "a saved window of {size:?}");
        }
        // whatever is chosen, no parameter has two controls; and each has one with some choice, always if nothing is to choose
        let default = |i: usize| unsafe { s.ptrs[i].preview_plain(s.ptrs[i].default_normalized_value()) as u8 };
        let mut seen = std::collections::BTreeSet::new();
        let mut look = |chosen: Option<(usize, u8)>| {
            let mut on = panel.controls(&|i| chosen.filter(|c| c.0 == i).map_or_else(|| default(i), |c| c.1));
            seen.extend(on.iter().copied());
            on.sort();
            assert!(on.windows(2).all(|w| w[0] != w[1]), "a parameter is on the panel twice with {chosen:?}");
            for i in panel.deciders() { assert!(on.contains(&i), "{} can't be changed back with {chosen:?}", I::IDS[i]) }
        };
        look(None);
        for i in panel.deciders() {
            for step in 0..=unsafe { s.ptrs[i].step_count() }.unwrap() { look(Some((i, step as u8))) }
        }
        assert!(seen.into_iter().eq(0..I::IDS.len()), "every parameter is on the panel");
        // a project from before the effects, loaded over a synth that has them on
        let mut old = PluginState { version: String::new(), params: Default::default(), fields: Default::default() };
        <Self as Plugin>::filter_state(&mut old);
        for e in synth_dsp::fx::ALL {
            assert!(matches!(old.params.get(&format!("fx_{}", e.id)), Some(ParamValue::I32(0))), "{} must be off", e.name);
        }
        // a switch that only a press turns on is off after a load
        let mut on = PluginState { version: String::new(), params: I::PRESSED.iter().map(|i| (I::IDS[*i].to_string(), ParamValue::I32(1))).collect(), fields: Default::default() };
        <Self as Plugin>::filter_state(&mut on);
        for i in I::PRESSED { assert!(matches!(on.params.get(I::IDS[*i]), Some(ParamValue::I32(0))), "{}", I::IDS[*i]) }
        // the jacks: each has its place on the panel and a name of its own, and a project's cables come back or go
        let board = &s.params.cables.0;
        for (i, j) in I::JACKS.iter().enumerate() {
            assert_eq!(board.find(j.id), Some(i), "two jacks are called {}", j.id);
            assert!(j.id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'), "{}", j.id);
        }
        let mut places: Vec<usize> = panel.jacks().map(|j| j.index).collect();
        places.sort();
        // the holes of a matrix are the look's to place
        if !I::MATRIX { assert!(places.into_iter().eq(0..I::JACKS.len()), "every jack is on the panel once") }
        if let (Some(out), Some(input)) = (I::JACKS.iter().position(|j| j.out), I::JACKS.iter().position(|j| !j.out)) {
            let load = |field: Option<&str>| {
                board.set(&[(out, input, 0)]);
                let mut state = PluginState { version: String::new(), params: Default::default(), fields: field.map(|f| ("cables".to_string(), f.to_string())).into_iter().collect() };
                <Self as Plugin>::filter_state(&mut state);
                s.params.deserialize_fields(&state.fields);
                board.cables()
            };
            board.set(&[(out, input, 0)]);
            let saved = s.params.serialize_fields();
            assert_eq!(load(Some(&saved["cables"])), [(out, input, 0)]);
            for bad in [None, Some("\"\""), Some("7"), Some("{"), Some("null"), Some("[\"a > b\"]"), Some("\"no > such, > ,,\"")] {
                assert_eq!(load(bad), [], "from {bad:?}");
            }
        }
        // what is played but not in the host's parameters yet is saved with the project, for every kind of parameter
        {
            let (from, to) = (Self::default(), Self::default());
            let host = |s: &Self, i: usize| unsafe { s.ptrs[i].unmodulated_normalized_value() };
            let far = |i: usize| if host(&from, i) < 0.5 { 1.0 } else { 0.0 };
            for i in 0..from.ptrs.len() { from.shared.drive(i, far(i), host(&from, i)); to.shared.drive(i, 0.5, host(&to, i)) }
            *from.shared.pending_name.lock().unwrap() = Some("Mine \"2\"".into());
            let mut state = PluginState { version: String::new(), params: Default::default(), fields: from.params.serialize_fields() };
            <Self as Plugin>::filter_state(&mut state);
            to.params.deserialize_fields(&state.fields);
            assert_eq!(*to.params.preset.read().unwrap(), "Mine \"2\"");
            for (i, id) in from.ids.iter().enumerate().filter(|x| !I::PRESSED.contains(&x.0)) {
                let plain = match state.params[id] { ParamValue::F32(v) => v, ParamValue::I32(v) => v as f32, ref v => panic!("{id}: {v:?}") };
                assert!((plain - unsafe { from.ptrs[i].preview_plain(far(i)) }).abs() < 1e-3, "{id} was saved as {plain}");
                assert_eq!(to.shared.playing(i, 7.0), 7.0, "{id}: a move from before the load");
            }
            // damaged, or none: the parameters as they were saved
            for bad in [None, Some("7"), Some("{"), Some("[{\"x\":null},null]")] {
                let mut state = PluginState { version: String::new(), params: Default::default(), fields: bad.map(|b| ("moves".to_string(), b.to_string())).into_iter().collect() };
                <Self as Plugin>::filter_state(&mut state);
                assert_eq!(state.fields["moves"], "[{},null]");
            }
        }
        // a sampler's bank comes back whole from a project; from damaged text, or none, comes the one it starts with
        if let Some(bank) = &s.shared.bank {
            let first = bank.text();
            bank.edit(3, |x| (x.name, x.wave[777], x.harmonics[5][6], x.energy[8]) = ("MINE".into(), 201, 77, 9));
            let (mine, saved) = (bank.sound(3), s.params.serialize_fields()["sounds"].clone());
            let load = |field: Option<&str>| {
                let mut state = PluginState { version: String::new(), params: Default::default(), fields: field.map(|f| ("sounds".to_string(), f.to_string())).into_iter().collect() };
                <Self as Plugin>::filter_state(&mut state);
                s.params.deserialize_fields(&state.fields);
                (bank.sound(3) == mine, bank.text() == first)
            };
            for bad in [None, Some("\"\""), Some("7"), Some("{"), Some("\"S1:AAAA\""), Some(&saved[..saved.len() / 2]), Some(&format!("{}\"", &saved[..saved.len() / 2]))] {
                assert_eq!(load(bad), (false, true), "from {:?}", bad.map(|b| &b[..b.len().min(20)]));
                assert_eq!(load(Some(&saved)), (true, false));
            }
            load(None);
        }
        let all = s.library.all();
        for n in all.iter().filter_map(|p| p.sounds.as_ref()).flatten() { assert!(n.is_empty() || synth_samples::factory::NAMES.contains(&n.as_str()), "no sound is called {n}") }
        for (n, p) in all.iter().enumerate() {
            assert!(all[..n].iter().all(|q| q.name != p.name), "two patches are called {}", p.name);
            for (id, plain) in &p.values {
                let i = s.ids.iter().position(|x| x == id).unwrap_or_else(|| panic!("{}: {id}", p.name));
                let back = unsafe { s.ptrs[i].preview_plain(s.ptrs[i].preview_normalized(*plain)) };
                assert!((back - plain).abs() < 1e-2, "{}: {id} {plain} is out of range", p.name);
            }
        }
    }
}

/// The mean of the channels, from sample `at`, for an engine to hear.
fn mix_down(to: &mut [f32], from: &[&mut [f32]], at: usize) {
    for c in from {
        for (t, x) in to.iter_mut().zip(c.iter().skip(at)) { *t += x / from.len() as f32 }
    }
    door::let_in(to);
}

impl<I: Instrument> Plugin for Synth<I> {
    const NAME: &'static str = I::NAME;
    const VENDOR: &'static str = "Dpvy";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = if I::OUTPUTS.is_empty() { I::INPUTS.layouts() } else { const { &[parted(2, I::OUTPUTS), parted(1, I::OUTPUTS)] } };
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        synth_panel::create(self.panel_editor())
    }

    fn initialize(&mut self, io: &AudioIOLayout, config: &BufferConfig, ctx: &mut impl InitContext<Self>) -> bool {
        if !RATES.contains(&config.sample_rate) { return false }
        self.channels_in = io.main_input_channels.map_or(0, |n| n.get() as usize);
        self.engine = I::Engine::new(config.sample_rate);
        self.engine.ahead(config.process_mode == ProcessMode::Offline);
        self.told = Told::default();
        self.shared.set_sounding(0);
        self.chain = effects::Chain::new(config.sample_rate);
        self.shared.show_wheel(0, 0.0);
        self.shared.show_wheel(1, 0.0);
        self.load_bindings(ALONE.load(Relaxed));
        self.library.restore();
        if self.remote.is_none() {
            self.remote = remote::Server::start(remote::Target {
                name: I::NAME,
                sounds: I::SOUNDS,
                ids: self.ids.clone(),
                ptrs: self.ptrs.clone(),
                _params: self.params.clone(),
                preset: self.params.preset.clone(),
                library: self.library.clone(),
                shared: self.shared.clone(),
                notes: self.notes.clone(),
                cables: self.params.cables.0.clone(),
            });
        }
        let patch = self.patch();
        ctx.set_latency_samples(self.engine.latency(&patch).round() as u32);
        true
    }

    fn filter_state(state: &mut PluginState) {
        let all = Saved::<I::Params> { size: EguiState::from_size(1, 1), bindings: Default::default(), preset: Default::default(), cartridge: Default::default(), cables: Cables(board::<I>()), sequence: Sequence(Arc::default()), sounds: Sounds(Arc::default(), &[]), moves: Moves::new(Arc::default()), inner: Default::default(), fx: Default::default() };
        Moves::settle(state, &all);
        tidy(state, &all, &I::panel().shapes());
        for i in I::PRESSED { state.params.insert(I::IDS[*i].into(), ParamValue::I32(0)); }
    }

    fn reset(&mut self) {
        self.renew();
        self.chain.clear();
        self.notes.clear();
    }

    fn process(&mut self, buffer: &mut Buffer, aux: &mut AuxiliaryBuffers, ctx: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let n = buffer.samples();
        let mut patch = self.patch();
        // the host hears of it only when it has changed
        ctx.set_latency_samples(self.engine.latency(&patch).round() as u32);
        self.engine.ahead(ctx.process_mode() == ProcessMode::Offline);
        let song = self.song(ctx.transport());
        self.connect(&song);

        if !self.params.size.is_open() {
            // closed with the mouse still down: nothing else would let these go
            self.shared.panel_note.store(0xff, Relaxed);
            // or the patch would change when the window is opened, much later
            self.shared.take_patch_steps();
            self.shared.panel_pad.store(synth_surface::NO_PARAM, Relaxed);
            if self.mouse_bend && self.sprung { self.shared.move_wheel(0, 0.0) }
            self.shared.release_modulation();
            self.shared.touch_ribbon(None);
        }
        self.engine.ribbon_press(self.shared.ribbon_press());
        self.engine.ribbon(self.shared.ribbon());
        for i in 0..2 {
            if let Some(v) = self.shared.take_wheel(i) {
                if i == 0 { self.mouse_bend = v != 0.0 }
                self.wheel(i, v);
            }
        }
        let key = self.shared.panel_note.load(Relaxed);
        if key != self.panel_note {
            // the new key first, so sliding along the panel's keyboard is legato
            if key != 0xff {
                let hard = f32::from_bits(self.shared.panel_hard.load(Relaxed));
                self.engine.note_on(key, hard, &patch);
                self.told.on(key, hard, &mut self.engine, &self.shared);
            }
            if self.panel_note != 0xff {
                self.engine.note_off(self.panel_note, &patch);
                self.told.off(self.panel_note, &mut self.engine, &self.shared);
            }
            self.panel_note = key;
        }

        if self.notes.audio_thread() {
            self.let_go();
            self.chain.cut();
        }
        let Self { engine, told, shared, notes, .. } = self;
        notes.take(|note, key| match key {
            remote::Key::On(velocity) => {
                engine.note_on(note, velocity, &patch);
                told.on(note, velocity, engine, shared);
            }
            remote::Key::Off => {
                engine.note_off(note, &patch);
                told.off(note, engine, shared);
            }
            remote::Key::Press(pressure) => {
                engine.press(note, pressure);
                shared.press(Some(note), pressure);
            }
        });

        let mut next = ctx.next_event();
        let mut at = 0;
        let out = buffer.as_slice();
        let beats_per_sample = song.tempo / 60.0 / ctx.transport().sample_rate as f64;
        while at < n {
            let now = Transport { beat: song.beat.map(|b| b + at as f64 * beats_per_sample), ..song };
            self.engine.transport(&now);
            while let Some(e) = next {
                if e.timing() as usize > at { break }
                self.event(e, &patch);
                patch = self.patch();
                next = ctx.next_event();
            }
            let mut end = (at + BLOCK).min(n);
            if let Some(e) = &next { end = end.min((e.timing() as usize).max(at + 1)) }
            if I::INPUTS != Inputs::None {
                // what came in is where the output goes
                let (mut main, mut side) = ([0.0; BLOCK], [0.0; BLOCK]);
                let given = self.channels_in.min(out.len());
                mix_down(&mut main[..end - at], &out[..given], at);
                if let Some(b) = aux.inputs.first_mut() { mix_down(&mut side[..end - at], b.as_slice(), at) }
                self.engine.hear(&main[..end - at], &side[..end - at]);
            }
            let parts = aux.outputs.len();
            let good = match out {
                [l, r, ..] => self.sound(&patch, &now, parts, &mut l[at..end], &mut r[at..end]),
                [m] => {
                    let mut r = [0.0; BLOCK];
                    let (l, r) = (&mut m[at..end], &mut r[..end - at]);
                    let good = self.sound(&patch, &now, parts, l, r);
                    l.iter_mut().zip(r).for_each(|(l, r)| *l = 0.5 * (*l + *r));
                    good
                }
                [] => true,
            };
            for (i, to) in aux.outputs.iter_mut().enumerate() {
                for c in to.as_slice() {
                    // a host may leave one unconnected
                    if c.len() != n { continue }
                    if good { c[at..end].copy_from_slice(&self.engine.part(i)[..end - at]) } else { c[at..end].fill(0.0) }
                }
            }
            self.told.follow(&mut self.engine, &self.shared);
            at = end;
        }
        self.shared.light.store(self.engine.light(), Relaxed);
        self.shared.show_readings(self.engine.readings());
        self.engine.show(&self.shared.screen);
        let [reduction, echo_s] = self.chain.shows();
        self.shared.show_effects(reduction, echo_s);
        self.shared.step.store(self.engine.step().map_or(0xff, |s| s as u8), Relaxed);
        if self.engine.silent() && !self.chain.sounding() { ProcessStatus::Normal } else { ProcessStatus::KeepAlive }
    }
}

impl<I: Instrument> ClapPlugin for Synth<I> {
    const CLAP_ID: &'static str = I::CLAP_ID;
    const CLAP_DESCRIPTION: Option<&'static str> = Some(I::DESCRIPTION);
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = match I::INPUTS {
        Inputs::None => &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Stereo],
        _ => &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono],
    };
    const ADDED_PARAMETERS: &'static [&'static str] = I::ADDED;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manual_names_what_play_and_stop_work_on() {
        let manual = include_str!("../../../docs/using.md");
        let list = manual.split_once("start and stop what a synth runs by itself:").and_then(|(_, x)| x.split_once("If your host")).expect("the list").0;
        let mut named: Vec<&str> = list.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| w.contains('-')).collect();
        let mut all = PLAY_AND_STOP.to_vec();
        named.sort();
        all.sort();
        assert_eq!(named, all);
    }

    /// One voice for the last key, and a pattern of its own that plays key 40.
    #[derive(Default)]
    struct Mono { keys: Vec<u8>, own: Option<Option<f32>>, again: bool }
    impl Engine for Mono {
        type Patch = ();
        fn new(_: f32) -> Self { Self::default() }
        fn note_on(&mut self, note: u8, _: f32, _: &()) { self.keys.push(note) }
        fn note_off(&mut self, note: u8, _: &()) { self.keys.retain(|k| *k != note) }
        fn pedal(&mut self, _: bool, _: &()) {}
        fn bend(&mut self, _: f32) {}
        fn wheel(&mut self, _: f32) {}
        fn all_off(&mut self) { self.keys.clear() }
        fn reset(&mut self) { self.all_off() }
        fn render(&mut self, _: &(), _: &mut [f32], _: &mut [f32]) {}
        fn sounding(&self) -> u128 { if self.own.is_some() { 1 << 40 } else { self.keys.last().map_or(0, |k| 1 << k) } }
        fn struck(&mut self) -> u128 { if std::mem::take(&mut self.again) { 1 << 40 } else { 0 } }
        fn strength(&self, _: u8) -> Option<f32> { self.own.flatten() }
        fn silent(&self) -> bool { true }
    }

    #[test]
    fn the_panel_is_told_who_was_struck_how_hard() {
        let (mut e, mut t, s) = (Mono::default(), Told::default(), Shared::default());
        let hard = |k: usize| { let n = s.strikes()[k]; (n >> 8, ((n & 0xff) as f32 / 255.0 * 100.0).round() as u32) };
        for (k, v) in [(60, 0.2), (64, 0.9)] {
            e.note_on(k, v, &());
            t.on(k, v, &mut e, &s);
        }
        assert!(hard(60) == (1, 20) && hard(64) == (1, 90) && s.sounding() == 1 << 64);
        // the key that is still down comes back as it was struck
        e.note_off(64, &());
        t.off(64, &mut e, &s);
        assert_eq!(hard(60), (2, 20));
        // up and down in one go
        e.note_off(60, &());
        e.note_on(60, 0.6, &());
        t.on(60, 0.6, &mut e, &s);
        assert_eq!(hard(60), (3, 60));
        for _ in 0..9 { t.follow(&mut e, &s) }
        assert_eq!(hard(60), (3, 60), "only strikes count");
        // a pattern takes over: with a strength of its own, and without
        for (own, n, says) in [(Some(0.7), 1, 70), (None, 2, 51)] {
            e.own = Some(own);
            t.follow(&mut e, &s);
            assert_eq!(hard(40), (n, says));
            if n == 2 {
                e.again = true;
                t.follow(&mut e, &s);
                assert_eq!(hard(40), (3, says), "struck again while it sounds");
            }
            e.own = None;
            t.follow(&mut e, &s);
        }
        // a key that is struck but not heard is not shown
        e.own = Some(None);
        t.follow(&mut e, &s);
        e.note_on(70, 1.0, &());
        t.on(70, 1.0, &mut e, &s);
        assert_eq!(hard(70).0, 0);
        s.press(Some(70), 1.0);
        t.off(70, &mut e, &s);
        assert!(s.pressures() == [0.0; 128], "a key that is let go isn't pressed");
        s.press(Some(60), 0.6);
        s.press(None, 0.4);
        assert!((s.pressures()[60] - 0.6).abs() < 0.01 && (s.pressures()[61] - 0.4).abs() < 0.01);
        t.clear(&mut e, &s);
        assert!((s.pressures()[60] - 0.4).abs() < 0.01);
    }
}
