//! Hardware controllers for a synth whose parameters are numbered 0..n and valued 0..1.
//!
//! The audio thread sees the MIDI; only the host or the editor may change a parameter. So a CC sets an *override*,
//! which the engine uses at once, and an open editor then commits it to the parameter (which records automation and
//! moves the panel). Any other change to the parameter (automation, a preset, the mouse) drops the override.
//! Everything shared is atomic: no locks or allocation on the audio thread.

pub mod cables;
pub mod mirror;
pub mod score;
pub mod screen;
pub mod tape;
pub mod composer;

use mirror::Mirrored;
use std::sync::{Arc, Mutex};
use synth_samples::{Bank, SLOTS, factory};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU16, AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}};

pub const MAX_PARAMS: usize = 512;
/// Where a parameter's number goes: there is none.
pub const NO_PARAM: u16 = u16::MAX;
/// The same for a key or a step.
const NONE: u8 = 0xff;
/// In the map beside a parameter's number: a button that sets it to one step when it is pressed. The step is in the bits from `STEP` on.
const PRESS: u16 = 1 << 14;
const STEP: u32 = 9;
const _: () = assert!(MAX_PARAMS <= 1 << STEP);
/// In the map in place of a parameter: a button for the patch before, and one for the next.
const PATCHES: [u16; 2] = [NO_PARAM - 2, NO_PARAM - 1];
/// What a control is for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Use {
    Turn(usize),
    /// When it is pressed the parameter goes to this step.
    Press(usize, u16),
    /// When it is pressed the patch this many places on is loaded.
    Patch(i32),
}
impl Use {
    fn of(slot: u16) -> Option<Self> {
        let p = (slot & ((1 << STEP) - 1)) as usize;
        match slot {
            NO_PARAM => None,
            _ if slot == PATCHES[0] => Some(Self::Patch(-1)),
            _ if slot == PATCHES[1] => Some(Self::Patch(1)),
            _ if slot & PRESS != 0 => Some(Self::Press(p, (slot & !PRESS) >> STEP)),
            _ => Some(Self::Turn(p)),
        }
    }
    fn param(self) -> Option<usize> {
        match self { Self::Turn(p) | Self::Press(p, _) => Some(p), Self::Patch(_) => None }
    }
}
/// The sustain pedal and channel-mode messages can't be bound.
pub const fn bindable(cc: u8) -> bool {
    cc != 64 && cc < 120
}

/// A set of default bindings: (channel 0-15, first CC, how many consecutive CCs).
pub struct Profile {
    pub name: &'static str,
    pub faders: &'static [(u8, u8, u8)],
    pub knobs: &'static [(u8, u8, u8)],
    /// The buttons of a tape machine: their channel and CCs.
    pub transport: Transport,
}

pub struct Transport {
    pub channel: u8,
    pub back: u8,
    pub on: u8,
    pub stop: u8,
    pub play: u8,
    pub cycle: u8,
}

/// From Novation's programmer's reference guides, DAW-mode controls (channel 16): MK4 faders CC 5-13, MK3 faders
/// CC 53-61, MK3 pots CC 21-28, MK4 encoders CC 85-92 (from the guide's touch-message example, 55h). Custom modes
/// send whatever they were set up to send, so those are learned.
/// MK2 in Basic mode, from its user guide, on the channel it leaves the factory with (1): sliders CC 41-48, pots CC 21-28.
/// Its ninth slider sends CC 7, which songs and hosts send as a channel's volume: a fade in a MIDI file would turn the synth down for good. So that is learned too, except in the app.
/// MK2's transport buttons in Basic mode, 127 when pressed and 0 when let go, as recorded.
pub const LAUNCHKEY_61: Profile = Profile {
    name: "Launchkey 61",
    faders: &[(15, 5, 9), (15, 53, 9), (0, 41, 8)],
    knobs: &[(15, 21, 8), (15, 85, 8), (0, 21, 8)],
    transport: Transport { channel: 0, back: 112, on: 113, stop: 114, play: 115, cycle: 116 },
};

pub struct Shared {
    /// (channel, cc) -> parameter
    map: Vec<AtomicU16>,
    over: Vec<AtomicU32>,
    committed: Vec<AtomicU32>,
    /// The last few values committed, for each parameter: with a long block, or a host that is slow to pass them on, several are on their way at once.
    sent: Vec<[AtomicU32; SENT]>,
    /// The host's value when its override was last known to be the newer of the two.
    beneath: Vec<AtomicU32>,
    /// Where a hardware control is while it waits to be picked up.
    ghost: Vec<AtomicU32>,
    /// Bit n: parameter n was set by `drive`, so a hardware control must pick it up again.
    driven: Bits,
    /// Bit n: and it must be sent to the host even if it equals the value last sent.
    resend: Bits,
    /// Bit n: a hardware control moved parameter n, or waits to pick it up. Only `Surface::cc` says so, for the panel.
    turned: Bits,
    /// The name of a patch set from outside, until an editor has sent its values to the host. Not for the audio thread.
    pub pending_name: Mutex<Option<String>>,
    /// How many patches and projects have been loaded, for a panel that shows what is moved by hand.
    loads: AtomicU32,
    /// How many patches on a keyboard's buttons ask for.
    patch_steps: AtomicI32,
    learning: AtomicU16,
    /// 1<<31 | param<<16 | channel<<8 | cc, for the editor to save
    learned: AtomicU32,
    /// The key the mouse holds on the panel's keyboard.
    pub panel_note: AtomicU8,
    /// How hard it is struck, 0..1, as the bits of an `f32`. Set before the note, by a look whose buttons differ in it.
    pub panel_hard: AtomicU32,
    /// The parameter whose pad the mouse holds: full on until it is let go, whatever the parameter says.
    pub panel_pad: AtomicU16,
    /// One bit per key: which are sounding.
    sounding: [AtomicU64; 2],
    /// For each key how often it was struck and, in the lowest byte, how hard the last time. Only the audio thread writes them.
    strikes: [AtomicU32; KEYS],
    /// How hard each key is pressed, and after them how hard the channel's are.
    pressures: [AtomicU8; KEYS + 1],
    /// The panel's own light, such as an LFO's.
    pub light: AtomicBool,
    /// The step of the engine's pattern that plays, from 0; 0xff if none does.
    pub step: AtomicU8,
    /// What a panel shows besides its parameters, such as where a tape is; what each means is between the engine and its look.
    readings: [AtomicU32; READINGS],
    /// What the effects' board shows of what they do.
    effects: [AtomicU32; 2],
    /// Pitch (-1..1) and modulation (0..1) wheels: where they are, and where the mouse has just put them.
    wheels: [AtomicU32; 2],
    wheel_moved: [AtomicU32; 2],
    /// Where modulation springs back to when the mouse lets the bender go.
    rest: AtomicU32,
    /// Where the mouse is on the panel's ribbon, 0..1, if it is.
    ribbon: AtomicU32,
    /// How hard it presses, for a panel that can tell.
    ribbon_press: AtomicU32,
    /// What the engine's sequencer has recorded, for an engine with one.
    pub score: Arc<score::Score>,
    /// The same, for one whose sequencer has a [`tape::Tape`] instead.
    pub tape: Option<Arc<tape::Tape>>,
    /// The same, for one that composes patterns and songs.
    pub composer: Option<Arc<composer::Composer>>,
    /// The sounds of an engine that plays samples.
    pub bank: Option<Arc<Bank>>,
    pub screen: screen::Screen,
}

/// What a sequencer has recorded, as a patch keeps it.
#[derive(Clone, PartialEq, Debug)]
pub enum Recording {
    /// Where it ends, and its notes.
    Score(f32, Vec<score::Note>),
    Tape(Vec<tape::Event>),
    Plan(Box<composer::Plan>),
}
/// Which kind of sequencer a synth has.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sequencer {
    /// Notes in the order they were played: [`score::Score`].
    #[default]
    Score,
    /// A memory of events: [`tape::Tape`].
    Tape,
    /// Patterns and songs: [`composer::Composer`].
    Composer,
}
impl Recording {
    /// An empty text is an empty sequence.
    pub fn parse(text: &str, kind: Sequencer) -> Result<Self, String> {
        match kind {
            Sequencer::Score => score::Score::parse(text).map(|(end, notes)| Self::Score(end, notes)),
            Sequencer::Tape => tape::Tape::parse(text).map(Self::Tape),
            Sequencer::Composer => composer::Plan::parse(text).map(|p| Self::Plan(Box::new(p))),
        }
    }
}

pub const READINGS: usize = 4;
const SENT: usize = 8;
pub const KEYS: usize = 128;
/// How many numbers `Shared::report` gives.
pub const REPORT: usize = 4 + KEYS + READINGS + 2 + 2 + screen::CELLS + KEYS + 1 + 2;

fn byte(v: f32) -> u8 {
    (v * 255.0).round() as u8
}

/// One bit per parameter.
#[derive(Default)]
struct Bits([AtomicU64; MAX_PARAMS / 64]);
impl Bits {
    fn has(&self, i: usize) -> bool {
        self.0[i / 64].load(Acquire) >> (i % 64) & 1 == 1
    }
    fn add(&self, i: usize) {
        self.0[i / 64].fetch_or(1 << (i % 64), Release);
    }
    fn remove(&self, i: usize) {
        self.0[i / 64].fetch_and(!(1 << (i % 64)), Relaxed);
    }
    fn take(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().enumerate().flat_map(|(k, b)| {
            let bits = b.swap(0, Relaxed);
            (0..64).filter(move |i| bits >> i & 1 == 1).map(move |i| 64 * k + i)
        })
    }
}

fn cells(n: usize) -> Vec<AtomicU32> {
    (0..n).map(|_| AtomicU32::new(f32::NAN.to_bits())).collect()
}
fn get(c: &AtomicU32) -> Option<f32> {
    let v = f32::from_bits(c.load(Relaxed));
    (!v.is_nan()).then_some(v)
}
fn put(c: &AtomicU32, v: Option<f32>) {
    c.store(v.unwrap_or(f32::NAN).to_bits(), Relaxed);
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            map: (0..16 * 128).map(|_| AtomicU16::new(NO_PARAM)).collect(),
            over: cells(MAX_PARAMS),
            committed: cells(MAX_PARAMS),
            sent: (0..MAX_PARAMS).map(|_| std::array::from_fn(|_| AtomicU32::new(f32::NAN.to_bits()))).collect(),
            beneath: cells(MAX_PARAMS),
            ghost: cells(MAX_PARAMS),
            driven: Bits::default(),
            resend: Bits::default(),
            turned: Bits::default(),
            pending_name: Mutex::new(None),
            loads: AtomicU32::new(0),
            patch_steps: AtomicI32::new(0),
            learning: AtomicU16::new(NO_PARAM),
            learned: AtomicU32::new(0),
            panel_note: AtomicU8::new(NONE),
            panel_hard: AtomicU32::new(0.8f32.to_bits()),
            panel_pad: AtomicU16::new(NO_PARAM),
            sounding: Default::default(),
            strikes: std::array::from_fn(|_| AtomicU32::new(0)),
            pressures: std::array::from_fn(|_| AtomicU8::new(0)),
            light: AtomicBool::new(false),
            step: AtomicU8::new(NONE),
            readings: Default::default(),
            effects: Default::default(),
            wheels: Default::default(),
            wheel_moved: [f32::NAN.to_bits(), f32::NAN.to_bits()].map(AtomicU32::new),
            rest: AtomicU32::new(f32::NAN.to_bits()),
            ribbon: AtomicU32::new(f32::NAN.to_bits()),
            ribbon_press: AtomicU32::new(0),
            score: Arc::default(),
            tape: None,
            composer: None,
            bank: None,
            screen: Default::default(),
        }
    }
}

impl Shared {
    /// What a patch that brings no sequence puts in its place. A composer plays with the host's song, so the last patch's patterns must not go on under another;
    /// the other sequencers keep what they have, and so does a sound that is only a part of a patch.
    pub fn empty(&self, partial: bool) -> Option<Recording> {
        (self.composer.is_some() && !partial).then(|| Recording::Plan(Box::default()))
    }
    /// What the sequencer has recorded, as text.
    pub fn recorded(&self) -> String {
        match (&self.tape, &self.composer) { (Some(t), _) => t.text(), (_, Some(c)) => c.text(), _ => self.score.text() }
    }
    /// What the sequencer has recorded, for a panel or an engine whose `Shared` is another one.
    pub fn sequence(&self) -> &dyn Mirrored {
        match (&self.tape, &self.composer) { (Some(t), _) => &**t, (_, Some(c)) => &**c, _ => &*self.score }
    }
    pub fn sequencer(&self) -> Sequencer {
        if self.tape.is_some() { Sequencer::Tape } else if self.composer.is_some() { Sequencer::Composer } else { Sequencer::Score }
    }
    /// Puts this in place of it.
    pub fn play_back(&self, r: &Recording) {
        match (r, &self.tape, &self.composer) {
            (Recording::Tape(events), Some(t), _) => t.load(events),
            (Recording::Plan(p), _, Some(c)) => c.load(p),
            (Recording::Score(end, notes), None, None) => self.score.load(&(*end, notes.clone())),
            _ => {}
        }
    }
    /// Puts these sounds, by the names they are made by, in the bank; the slots after them are empty. Not for the audio thread.
    pub fn take_sounds<S: AsRef<str>>(&self, names: &[S]) {
        if let Some(b) = &self.bank { b.put_all(std::array::from_fn::<_, SLOTS, _>(|i| names.get(i).and_then(|n| factory::get(n.as_ref())).unwrap_or_default())) }
    }
    pub fn set_sounding(&self, keys: u128) {
        self.sounding[0].store(keys as u64, Release);
        self.sounding[1].store((keys >> 64) as u64, Release);
    }
    pub fn sounding(&self) -> u128 {
        self.sounding[0].load(Acquire) as u128 | (self.sounding[1].load(Acquire) as u128) << 64
    }
    /// The audio thread: a key was struck, this hard (0..1).
    pub fn strike(&self, key: u8, velocity: f32) {
        let s = &self.strikes[key as usize % KEYS];
        s.store((s.load(Relaxed) & !0xff).wrapping_add(0x100) | byte(velocity) as u32, Relaxed);
    }
    /// For each key a number that is another after each strike, with how hard that was, 0..255, in its lowest byte. 0: never struck.
    pub fn strikes(&self) -> [u32; KEYS] {
        std::array::from_fn(|i| self.strikes[i].load(Relaxed))
    }
    /// The audio thread: how hard one key is pressed now, or without one the whole channel (0..1).
    pub fn press(&self, key: Option<u8>, pressure: f32) {
        self.pressures[key.map_or(KEYS, |k| k as usize % KEYS)].store(byte(pressure), Relaxed);
    }
    pub fn let_up(&self) {
        self.pressures.iter().for_each(|p| p.store(0, Relaxed));
    }
    /// How hard each key is pressed, by itself or with its channel, 0..1.
    pub fn pressures(&self) -> [f32; KEYS] {
        let channel = self.pressures[KEYS].load(Relaxed);
        std::array::from_fn(|i| self.pressures[i].load(Relaxed).max(channel) as f32 / 255.0)
    }
    /// The audio thread. An open panel draws again when one of them changes.
    pub fn show_readings(&self, r: [f32; READINGS]) {
        for (to, r) in self.readings.iter().zip(r) { to.store(r.to_bits(), Relaxed) }
    }
    pub fn readings(&self) -> [f32; READINGS] {
        [0, 1, 2, 3].map(|i| f32::from_bits(self.readings[i].load(Relaxed)))
    }
    /// The audio thread: by how many dB the compressor turns the sound down, and the echo's time in seconds.
    pub fn show_effects(&self, reduction: f32, echo_s: f32) {
        for (to, v) in self.effects.iter().zip([reduction, echo_s]) { to.store(v.to_bits(), Relaxed) }
    }
    pub fn effects(&self) -> [f32; 2] {
        [0, 1].map(|i| f32::from_bits(self.effects[i].load(Relaxed)))
    }
    pub fn wheel(&self, i: usize) -> f32 {
        f32::from_bits(self.wheels[i].load(Relaxed))
    }
    /// The audio thread: a wheel is now here.
    pub fn show_wheel(&self, i: usize, v: f32) {
        put(&self.wheels[i], Some(v));
    }
    /// The panel: the mouse moved a wheel.
    pub fn move_wheel(&self, i: usize, v: f32) {
        self.show_wheel(i, v);
        put(&self.wheel_moved[i], Some(v));
    }
    pub fn touch_ribbon(&self, at: Option<f32>) {
        put(&self.ribbon, at);
    }
    pub fn ribbon(&self) -> Option<f32> {
        get(&self.ribbon)
    }
    /// Said before the finger is put down or moved.
    pub fn press_ribbon(&self, hard: f32) {
        self.ribbon_press.store(hard.to_bits(), Relaxed);
    }
    pub fn ribbon_press(&self) -> f32 {
        f32::from_bits(self.ribbon_press.load(Relaxed))
    }
    /// The panel: the mouse pushes the bender by this much, on top of where modulation rests.
    pub fn push_modulation(&self, by: f32) {
        let rest = get(&self.rest).unwrap_or_else(|| {
            put(&self.rest, Some(self.wheel(1)));
            self.wheel(1)
        });
        let to = (rest + by).min(1.0);
        if to != self.wheel(1) { self.move_wheel(1, to) }
    }
    /// The audio thread: a hardware wheel set modulation. True if the bender is pushed: then this is where it will rest,
    /// and the push goes on.
    pub fn rest_modulation(&self, v: f32) -> bool {
        let pushed = get(&self.rest).is_some();
        if pushed { put(&self.rest, Some(v)) }
        pushed
    }
    /// The bender was let go, or the panel closed under it.
    pub fn release_modulation(&self) {
        let v = f32::from_bits(self.rest.swap(f32::NAN.to_bits(), Relaxed));
        if !v.is_nan() { self.move_wheel(1, v) }
    }
    /// The audio thread: where the mouse put a wheel. Returned once.
    pub fn take_wheel(&self, i: usize) -> Option<f32> {
        let v = f32::from_bits(self.wheel_moved[i].swap(f32::NAN.to_bits(), Relaxed));
        (!v.is_nan()).then_some(v)
    }
    /// All that the audio thread shows a panel, as numbers, for a panel whose `Shared` is another one.
    pub fn report(&self, to: &mut [u32; REPORT]) {
        for (to, from) in to.iter_mut().zip(self.shown()) { *to = from }
    }
    fn shown(&self) -> impl Iterator<Item = u32> + '_ {
        let halves = |a: &AtomicU64| { let v = a.load(Acquire); [v as u32, (v >> 32) as u32] };
        let words = |a: &AtomicU32| a.load(Relaxed);
        self.sounding.iter().flat_map(halves)
            .chain(self.strikes.iter().chain(&self.readings).chain(&self.effects).chain(&self.wheels).map(words))
            .chain((0..screen::CELLS).map(|i| self.screen.get(i).to_bits()))
            .chain(self.pressures.iter().map(|p| p.load(Relaxed) as u32))
            .chain([self.light.load(Relaxed) as u32, self.step.load(Relaxed) as u32])
    }
    /// Takes over what `report` gave. `wheels`: also where those are, which the mouse may be moving here meanwhile.
    pub fn follow(&self, from: &[u32; REPORT], wheels: bool) {
        let mut next = from.iter().copied();
        let mut take = || next.next().unwrap_or(0);
        for s in &self.sounding { s.store(take() as u64 | (take() as u64) << 32, Release) }
        for to in self.strikes.iter().chain(&self.readings).chain(&self.effects) { to.store(take(), Relaxed) }
        for to in &self.wheels {
            let v = take();
            if wheels { to.store(v, Relaxed) }
        }
        for i in 0..screen::CELLS { self.screen.put(i, f32::from_bits(take())) }
        for p in &self.pressures { p.store(take() as u8, Relaxed) }
        self.light.store(take() != 0, Relaxed);
        self.step.store(take() as u8, Relaxed);
    }
    fn slot(&self, ch: u8, cc: u8) -> &AtomicU16 {
        &self.map[(ch as usize & 15) * 128 + (cc as usize & 127)]
    }
    pub fn clear_bindings(&self) {
        self.map.iter().for_each(|m| m.store(NO_PARAM, Relaxed));
    }
    pub fn bind(&self, ch: u8, cc: u8, param: usize) {
        if bindable(cc) && param < MAX_PARAMS {
            self.slot(ch, cc).store(param as u16, Relaxed);
        }
    }
    pub fn unbind(&self, param: usize) {
        self.map.iter().filter(|m| Use::of(m.load(Relaxed)).and_then(Use::param) == Some(param)).for_each(|m| m.store(NO_PARAM, Relaxed));
    }
    pub fn bind_profile(&self, p: &Profile, faders: &[usize], knobs: &[usize]) {
        for (ranges, params) in [(p.faders, faders), (p.knobs, knobs)] {
            for &(ch, first, n) in ranges {
                params.iter().take(n as usize).enumerate().for_each(|(i, &q)| self.bind(ch, first + i as u8, q));
            }
        }
    }
    /// STOP and PLAY put this parameter at its first and its second step. Letting them go does nothing.
    pub fn bind_transport(&self, p: &Profile, run: usize) {
        let t = &p.transport;
        for (step, cc) in [t.stop, t.play].into_iter().enumerate() { self.slot(t.channel, cc).store(PRESS | (step as u16) << STEP | run as u16, Relaxed) }
    }
    /// The loop button is this pad, down while it is held, and REWIND and FAST FORWARD step through the patches.
    pub fn bind_drum_buttons(&self, p: &Profile, fill: usize) {
        let t = &p.transport;
        self.bind(t.channel, t.cycle, fill);
        for (cc, by) in [t.back, t.on].into_iter().zip(PATCHES) { self.slot(t.channel, cc).store(by, Relaxed) }
    }
    /// How many patches on the buttons have asked for since this was last asked. An open editor loads it; without one nothing does.
    pub fn take_patch_steps(&self) -> i32 {
        self.patch_steps.swap(0, Relaxed)
    }
    /// The parameter that this control moves now, if it is not a button for one step.
    pub fn binds(&self, ch: u8, cc: u8) -> Option<usize> {
        match Use::of(self.slot(ch, cc).load(Relaxed)) { Some(Use::Turn(p)) => Some(p), _ => None }
    }
    pub fn bound(&self, param: usize) -> bool {
        self.map.iter().any(|m| m.load(Relaxed) == param as u16)
    }

    // --- editor side
    pub fn learn(&self, param: Option<usize>) {
        self.learning.store(param.map_or(NO_PARAM, |p| p as u16), Relaxed);
    }
    pub fn learning(&self) -> Option<usize> {
        let p = self.learning.load(Relaxed);
        (p != NO_PARAM).then_some(p as usize)
    }
    /// A binding just learned: (channel, cc, param). Returned once.
    pub fn take_learned(&self) -> Option<(u8, u8, usize)> {
        let v = self.learned.swap(0, Relaxed);
        (v != 0).then_some(((v >> 8) as u8, v as u8, (v >> 16) as usize & 0x7fff))
    }
    /// A hardware change the parameter does not have yet, unless the host has moved it since from this other value. Call `committed` when it is sent to the host.
    pub fn to_commit(&self, param: usize, host: f32) -> Option<f32> {
        self.uncommitted(param).filter(|_| self.still(param, host))
    }
    fn uncommitted(&self, param: usize) -> Option<f32> {
        let v = get(&self.over[param])?;
        (get(&self.committed[param]) != Some(v) || self.resend.has(param)).then_some(v)
    }
    pub fn committed(&self, param: usize, v: f32) {
        self.resend.remove(param);
        let sent = &self.sent[param];
        for i in (1..SENT).rev() { sent[i].store(sent[i - 1].load(Relaxed), Relaxed) }
        put(&sent[0], Some(v));
        put(&self.committed[param], Some(v));
    }
    /// Whether this value of the host's is one that was committed, coming back.
    fn echo(&self, param: usize, host: f32) -> bool {
        self.sent[param].iter().any(|c| get(c).is_some_and(|c| near(c, host)))
    }
    /// Nothing is on its way any more, or it doesn't matter.
    fn forget_sent(&self, param: usize) {
        self.sent[param].iter().for_each(|c| put(c, None));
    }
    /// Sets a parameter from outside the host and the panel, as if a control had moved: heard at once, and passed on to
    /// the host by an open editor. `host` is the value the host has now.
    pub fn drive(&self, param: usize, v: f32, host: f32) {
        // `committed` stays: the host may still be about to echo it, and that must not cancel this
        put(&self.beneath[param], Some(host));
        put(&self.over[param], Some(v));
        put(&self.ghost[param], None);
        self.resend.add(param);
        self.driven.add(param);
    }
    /// The value being played, given the host's.
    pub fn playing(&self, param: usize, host: f32) -> f32 {
        get(&self.over[param]).unwrap_or(host)
    }
    /// The value that is played in place of the host's, for a project that is saved before an editor has passed it on. None if the host's has moved since:
    /// the audio thread, which drops an override then, may not have run.
    pub fn unsent(&self, param: usize, host: f32) -> Option<f32> {
        // a drum pattern's steps are nearer to each other than `near` tells apart
        get(&self.over[param]).filter(|v| *v != host && self.still(param, host))
    }
    /// Whether this is the host's value from when the override was set, or one that an editor sent it since, and not a later change of the host's own.
    fn still(&self, param: usize, host: f32) -> bool {
        get(&self.beneath[param]).is_some_and(|b| near(b, host)) || self.echo(param, host)
    }
    /// The editor, after `committed`: the host has the override now, so the parameter is played again. The audio thread sees to that too, if it runs.
    pub fn arrived(&self, param: usize, host: f32) {
        let was = self.over[param].load(Relaxed);
        let v = f32::from_bits(was);
        if near(v, host) && get(&self.committed[param]) == Some(v) && !self.resend.has(param) {
            if self.over[param].compare_exchange(was, f32::NAN.to_bits(), Relaxed, Relaxed).is_ok() { self.forget_sent(param) }
        }
    }
    /// Tells the panel that the parameters change because something is loaded, not because somebody turns them.
    pub fn loaded(&self) { self.loads.fetch_add(1, Relaxed); }
    /// Changes with each load.
    pub fn loads(&self) -> u32 { self.loads.load(Relaxed) }
    /// A project was loaded: its values are played, whatever was moved before.
    pub fn forget_moves(&self) {
        self.loaded();
        for i in 0..MAX_PARAMS {
            put(&self.over[i], None);
            put(&self.committed[i], None);
            self.forget_sent(i);
            self.resend.remove(i);
            self.driven.add(i);
        }
    }
    pub fn ghost(&self, param: usize) -> Option<f32> {
        get(&self.ghost[param])
    }
    /// The parameters whose hardware control was moved since this was last asked, whether or not it has hold of them yet.
    pub fn take_turned(&self) -> impl Iterator<Item = usize> + '_ {
        self.turned.take()
    }
}

/// The audio thread's side.
pub struct Surface {
    /// The parameter's own value when last looked at.
    seen: [f32; MAX_PARAMS],
    /// The hardware control's last position, and whether it has hold of the parameter.
    phys: [f32; MAX_PARAMS],
    held: [bool; MAX_PARAMS],
}

impl Default for Surface {
    fn default() -> Self {
        Self { seen: [f32::NAN; MAX_PARAMS], phys: [f32::NAN; MAX_PARAMS], held: [false; MAX_PARAMS] }
    }
}

/// Close enough to take hold without an audible jump: about two CC steps.
const PICKUP: f32 = 0.016;
/// From this many steps on, a parameter is a scale and not a switch.
const SCALE: usize = 90;

impl Surface {
    /// The value to play for a parameter whose host value is `param`.
    pub fn value(&mut self, sh: &Shared, i: usize, param: f32) -> f32 {
        let driven = sh.driven.has(i);
        if driven {
            sh.driven.remove(i);
            self.held[i] = false;
            self.seen[i] = param;
            // the host has moved it since, before this block could see the drive
            if get(&sh.over[i]).is_some() && !sh.still(i, param) {
                put(&sh.over[i], None);
                put(&sh.committed[i], None);
                sh.forget_sent(i);
            }
        }
        let over = get(&sh.over[i]);
        if param != self.seen[i] {
            let first = self.seen[i].is_nan();
            self.seen[i] = param;
            // our own commit coming back must not cancel a newer hardware move
            let echo = sh.echo(i, param);
            if !echo && !first {
                put(&sh.over[i], None);
                // or a later move to the value last committed would not be sent on
                put(&sh.committed[i], None);
                sh.forget_sent(i);
                self.held[i] = false;
                return param;
            }
        }
        match over {
            // one that is still to be sent to the host stays, though it changes nothing: it is to say that the project has changed
            // nor does one that is back where the host still is, while another is on its way there
            Some(v) if near(v, param) && !sh.resend.has(i) && get(&sh.committed[i]).is_none_or(|c| near(c, v)) => {
                put(&sh.over[i], None);
                sh.forget_sent(i);
                param
            }
            Some(v) => {
                put(&sh.beneath[i], Some(param));
                v
            }
            None => param,
        }
    }

    /// Handles a CC (value 0..1). `current` gives a parameter's playing value; `steps` is how many steps a switch has: it
    /// follows the hardware at once, to the nearest. Returns false if nothing is bound to this CC.
    pub fn cc(
        &mut self,
        sh: &Shared,
        ch: u8,
        cc: u8,
        v: f32,
        current: impl Fn(usize) -> f32,
        steps: impl Fn(usize) -> Option<usize>,
    ) -> bool {
        if !bindable(cc) {
            return false;
        }
        let used = || Use::of(sh.slot(ch, cc).load(Relaxed));
        // PLAY and STOP stay what they are when somebody wants to teach the run switch one of them
        if sh.learning().is_some_and(|p| matches!(used(), Some(Use::Press(q, _)) if p == q)) {
            sh.learn(None);
        } else if let Some(p) = sh.learning() {
            sh.unbind(p);
            sh.bind(ch, cc, p);
            sh.learn(None);
            sh.learned.store(1 << 31 | (p as u32) << 16 | (ch as u32) << 8 | cc as u32, Relaxed);
            self.held[p] = false;
            self.phys[p] = f32::NAN;
        }
        let (p, press) = match used() {
            None => return false,
            Some(Use::Press(..) | Use::Patch(_)) if v == 0.0 => return true,
            Some(Use::Patch(by)) => {
                sh.patch_steps.fetch_add(by, Relaxed);
                return true;
            }
            Some(Use::Press(p, step)) => (p, Some(step)),
            Some(Use::Turn(p)) => (p, None),
        };
        sh.turned.add(p);
        let cur = get(&sh.over[p]).unwrap_or_else(|| current(p));
        let was = std::mem::replace(&mut self.phys[p], v);
        let steps = steps(p).filter(|n| *n > 0);
        let v = press.map_or(v, |step| step as f32 / steps.unwrap_or(1) as f32);
        let crossed = (was - cur) * (v - cur) <= 0.0; // false when `was` is NaN
        if steps.is_some_and(|n| n < SCALE) || self.held[p] || crossed || (v - cur).abs() <= PICKUP {
            self.held[p] = true;
            put(&sh.beneath[p], Some(current(p)));
            // the value the parameter will really have, or its echo would pass for automation
            put(&sh.over[p], Some(steps.map_or(v, |n| (v * n as f32).round() / n as f32)));
            put(&sh.ghost[p], None);
        } else {
            put(&sh.ghost[p], Some(v));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_panel_shows_what_this_one_would() {
        let (from, to) = (Shared::default(), Shared::default());
        from.set_sounding(1 << 100 | 1 << 40 | 1);
        from.strike(100, 0.7);
        from.press(None, 0.3);
        from.show_readings([1.0, -2.0, 3.0, 4.0]);
        from.show_effects(-6.0, 0.4);
        from.show_wheel(0, -0.5);
        from.screen.put(screen::CELLS - 1, 9.0);
        from.light.store(true, Relaxed);
        from.step.store(7, Relaxed);
        assert_eq!(from.shown().count(), REPORT);
        let mut r = [0; REPORT];
        from.report(&mut r);
        to.follow(&r, true);
        assert!(to.shown().eq(from.shown()));
        assert_eq!((to.sounding(), to.wheel(0), to.effects()), (from.sounding(), -0.5, [-6.0, 0.4]));
        to.move_wheel(0, 0.25);
        to.follow(&r, false);
        assert_eq!(to.wheel(0), 0.25);
    }

    #[test]
    fn a_pushed_bender_springs_back_to_where_the_hardware_wheel_is() {
        let sh = Shared::default();
        sh.show_wheel(1, 0.5);
        assert!(!sh.rest_modulation(0.5), "nothing is pushed");
        sh.push_modulation(0.3);
        assert_eq!(sh.take_wheel(1), Some(0.8));
        assert!(sh.rest_modulation(0.0), "the wheel is pulled down meanwhile");
        sh.push_modulation(0.3);
        assert_eq!(sh.take_wheel(1), Some(0.3));
        sh.release_modulation();
        assert_eq!(sh.take_wheel(1), Some(0.0));
        sh.release_modulation();
        assert_eq!(sh.take_wheel(1), None, "released once");
    }

    #[test]
    fn parameters_past_the_64th_are_driven_on_their_own() {
        let (mut s, sh) = (Surface::default(), Shared::default());
        for i in [3, 67] { s.value(&sh, i, 0.0); }
        sh.drive(67, 0.5, 0.0);
        assert_eq!((sh.uncommitted(67), sh.uncommitted(3)), (Some(0.5), None));
        assert_eq!((s.value(&sh, 67, 0.0), s.value(&sh, 3, 0.0)), (0.5, 0.0));
        sh.committed(67, 0.5);
        assert_eq!(sh.uncommitted(67), None);
    }

    #[test]
    fn parameters_past_the_255th_are_bound_and_learned_like_the_others() {
        let (mut s, sh) = (Surface::default(), Shared::default());
        assert!(sh.panel_pad.load(Relaxed) as usize >= MAX_PARAMS, "with no pad held no parameter is");
        for i in [255, 256, 300, MAX_PARAMS - 1] {
            sh.learn(Some(i));
            assert_eq!(sh.learning(), Some(i));
            assert!(s.cc(&sh, 15, 7, 0.5, |_| 0.5, |_| None));
            assert_eq!((sh.take_learned(), sh.learning()), (Some((15, 7, i)), None));
            assert!(sh.bound(i) && (0..MAX_PARAMS).filter(|n| sh.bound(*n)).eq([i]));
            sh.unbind(i);
            assert!(!sh.bound(i));
        }
    }

    fn cc(s: &mut Surface, sh: &Shared, v: f32, param: f32) {
        s.cc(sh, 15, 5, v, |_| param, |_| None);
    }

    #[test]
    fn a_fader_waits_until_it_reaches_the_value() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        assert_eq!(s.value(&sh, 3, 0.5), 0.5);
        cc(&mut s, &sh, 0.1, 0.5);
        assert_eq!(s.value(&sh, 3, 0.5), 0.5, "must not jump");
        assert_eq!(sh.ghost(3), Some(0.1));
        cc(&mut s, &sh, 0.6, 0.5); // crossed it
        assert_eq!(s.value(&sh, 3, 0.5), 0.6);
        cc(&mut s, &sh, 0.9, 0.5);
        assert_eq!(s.value(&sh, 3, 0.5), 0.9);
        assert_eq!(sh.ghost(3), None);
    }

    #[test]
    fn only_hardware_marks_a_control_as_turned() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 2);
        s.value(&sh, 2, 0.7);
        sh.drive(2, 0.4, 0.7);
        s.value(&sh, 2, 0.4);
        s.cc(&sh, 0, 1, 0.5, |_| 0.4, |_| None);
        assert_eq!(sh.take_turned().next(), None);
        // it hasn't reached the value yet, and is being turned all the same
        s.cc(&sh, 15, 5, 0.9, |_| 0.4, |_| None);
        assert_eq!(sh.take_turned().chain(sh.take_turned()).collect::<Vec<_>>(), [2]);
    }

    #[test]
    fn a_commit_coming_back_does_not_undo_a_newer_move() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        s.value(&sh, 3, 0.5);
        cc(&mut s, &sh, 0.5, 0.5);
        cc(&mut s, &sh, 0.6, 0.5);
        let v = sh.uncommitted(3).unwrap();
        sh.committed(3, v);
        assert_eq!(sh.uncommitted(3), None);
        cc(&mut s, &sh, 0.7, 0.5);
        assert_eq!(s.value(&sh, 3, 0.6), 0.7);
        assert_eq!(sh.uncommitted(3), Some(0.7));
        sh.committed(3, 0.7);
        assert_eq!(s.value(&sh, 3, 0.7), 0.7);
        assert_eq!(s.value(&sh, 3, 0.2), 0.2, "automation takes over");
        cc(&mut s, &sh, 0.8, 0.2);
        assert_eq!(s.value(&sh, 3, 0.2), 0.2, "and the fader must be picked up again");
    }

    #[test]
    fn a_project_saved_before_a_move_is_sent_on_takes_what_is_played() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        s.value(&sh, 3, 0.5);
        assert_eq!(sh.unsent(3, 0.5), None);
        cc(&mut s, &sh, 0.1, 0.5);
        assert_eq!(sh.unsent(3, 0.5), None, "it waits, and isn't heard");
        cc(&mut s, &sh, 0.6, 0.5);
        assert_eq!(sh.unsent(3, 0.5), Some(0.6), "before the next block");
        assert_eq!((s.value(&sh, 3, 0.5), sh.unsent(3, 0.5)), (0.6, Some(0.6)));
        assert_eq!(sh.unsent(3, 0.2), None, "automation has moved it while nothing is rendered");
        sh.committed(3, 0.6);
        cc(&mut s, &sh, 0.7, 0.5);
        assert_eq!((sh.unsent(3, 0.6), sh.unsent(3, 0.7)), (Some(0.7), None), "its last move but one, and its last, come back");
        assert_eq!((s.value(&sh, 3, 0.2), sh.unsent(3, 0.2)), (0.2, None));
        // hold is taken again at another value
        cc(&mut s, &sh, 0.2, 0.2);
        cc(&mut s, &sh, 0.3, 0.2);
        assert_eq!(sh.unsent(3, 0.2), Some(0.3));
        sh.drive(3, 0.9, 0.2);
        assert_eq!((sh.unsent(3, 0.2), sh.unsent(3, 0.4)), (Some(0.9), None));
    }

    #[test]
    fn a_control_driven_to_where_it_is_is_sent_on_all_the_same() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        s.value(&sh, 0, 0.5);
        sh.drive(0, 0.5, 0.5);
        for _ in 0..2 { assert_eq!((s.value(&sh, 0, 0.5), sh.uncommitted(0), sh.unsent(0, 0.5)), (0.5, Some(0.5), None)) }
        sh.committed(0, 0.5);
        assert_eq!((s.value(&sh, 0, 0.5), sh.uncommitted(0)), (0.5, None));
        assert_eq!(s.value(&sh, 0, 0.1), 0.1);
    }

    #[test]
    fn a_change_by_the_host_right_after_a_drive_wins() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        s.value(&sh, 0, 0.5);
        sh.drive(0, 0.5, 0.5);
        assert_eq!((s.value(&sh, 0, 0.9), sh.unsent(0, 0.9), sh.uncommitted(0)), (0.9, None, None));
        // but not its own last move coming back
        sh.drive(0, 0.3, 0.9);
        sh.committed(0, 0.3);
        sh.drive(0, 0.8, 0.9);
        assert_eq!((s.value(&sh, 0, 0.3), sh.uncommitted(0)), (0.8, Some(0.8)));
    }

    #[test]
    fn nothing_is_left_of_a_move_when_no_audio_runs() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        s.value(&sh, 0, 0.5);
        sh.drive(0, 0.8, 0.5);
        assert_eq!(sh.to_commit(0, 0.5), Some(0.8));
        sh.committed(0, 0.8);
        sh.arrived(0, 0.5);
        assert_eq!((sh.playing(0, 0.5), sh.unsent(0, 0.5)), (0.8, Some(0.8)), "it is on its way");
        sh.arrived(0, 0.8);
        assert_eq!((sh.playing(0, 0.5), sh.unsent(0, 0.5)), (0.5, None), "it was there, and then undone");
        sh.drive(0, 0.8, 0.5);
        assert_eq!((sh.to_commit(0, 0.3), s.value(&sh, 0, 0.3)), (None, 0.3), "the host has moved it before the window opens");
    }

    #[test]
    fn a_fast_turn_outruns_its_echoes() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        s.value(&sh, 3, 0.5);
        cc(&mut s, &sh, 0.5, 0.5);
        let sent = [0.6, 0.65, 0.7, 0.75];
        for v in sent {
            cc(&mut s, &sh, v, 0.5);
            assert_eq!(sh.to_commit(3, 0.5), Some(v));
            sh.committed(3, v);
        }
        cc(&mut s, &sh, 0.8, 0.5);
        for v in sent { assert_eq!((s.value(&sh, 3, v), sh.to_commit(3, v)), (0.8, Some(0.8)), "{v} comes back") }
        // a script's move meets one of them in the same block
        sh.drive(3, 0.2, 0.7);
        assert_eq!((s.value(&sh, 3, 0.75), sh.to_commit(3, 0.75)), (0.2, Some(0.2)));
        sh.committed(3, 0.2);
        assert_eq!(s.value(&sh, 3, 0.2), 0.2);
        // all have come back: a value from before is now somebody else's
        cc(&mut s, &sh, 0.2, 0.2);
        s.value(&sh, 3, 0.7);
        cc(&mut s, &sh, 0.3, 0.7);
        assert_eq!(s.value(&sh, 3, 0.7), 0.7, "the fader waits to be picked up");
    }

    #[test]
    fn a_move_there_and_back_ends_where_the_fader_is() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        s.value(&sh, 3, 0.6);
        cc(&mut s, &sh, 0.6, 0.6);
        cc(&mut s, &sh, 0.61, 0.6);
        sh.committed(3, 0.61);
        cc(&mut s, &sh, 0.6, 0.6);
        assert_eq!(s.value(&sh, 3, 0.6), 0.6);
        assert_eq!((s.value(&sh, 3, 0.61), sh.to_commit(3, 0.61)), (0.6, Some(0.6)), "0.61 arrives late");
        sh.committed(3, 0.6);
        assert_eq!((s.value(&sh, 3, 0.6), sh.unsent(3, 0.6)), (0.6, None));
        cc(&mut s, &sh, 0.9, 0.6);
        assert_eq!(s.value(&sh, 3, 0.6), 0.9, "it still has hold");
    }

    #[test]
    fn a_step_of_a_drum_pattern_is_saved() {
        let (sh, one) = (Shared::default(), 1.0 / 65535.0);
        sh.drive(0, one, 0.0);
        assert_eq!((Surface::default().value(&sh, 0, 0.0), sh.unsent(0, 0.0)), (one, Some(one)));
    }

    #[test]
    fn a_loaded_project_ends_every_move() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        s.value(&sh, 3, 0.5);
        cc(&mut s, &sh, 0.5, 0.5);
        cc(&mut s, &sh, 0.8, 0.5);
        sh.forget_moves(); // it has the same value as before the move
        assert_eq!((s.value(&sh, 3, 0.5), sh.uncommitted(3), sh.unsent(3, 0.5)), (0.5, None, None));
        cc(&mut s, &sh, 0.9, 0.5);
        assert_eq!(s.value(&sh, 3, 0.5), 0.5, "the fader must be picked up again");
    }

    #[test]
    fn every_launchkey_moves_its_faders_and_knobs() {
        let sh = Shared::default();
        let (faders, knobs) = ([0, 1, 2, 3, 4, 5, 6, 7, 8], [10, 11, 12, 13, 14, 15, 16, 17]);
        sh.bind_profile(&LAUNCHKEY_61, &faders, &knobs);
        for (n, f) in faders.iter().enumerate() {
            let n = n as u8;
            // MK4 and MK3
            assert_eq!([sh.binds(15, 5 + n), sh.binds(15, 53 + n)], [Some(*f); 2]);
            // MK2, whose ninth is the channel's volume
            assert_eq!(sh.binds(0, 41 + n), (n < 8).then_some(*f));
        }
        for (n, k) in knobs.iter().enumerate() {
            let n = n as u8;
            assert_eq!([sh.binds(15, 85 + n), sh.binds(15, 21 + n), sh.binds(0, 21 + n)], [Some(*k); 3]);
        }
        assert_eq!([7, 20, 29, 40, 49].map(|c| sh.binds(0, c)), [None; 5]);
    }

    #[test]
    fn play_and_stop_act_when_they_are_pressed_and_not_when_they_are_let_go() {
        // a switch, and one with a step more, as for running backwards
        for steps in [1, 2] {
            let (sh, mut s) = (Shared::default(), Surface::default());
            sh.bind_transport(&LAUNCHKEY_61, MAX_PARAMS - 1);
            let run = MAX_PARAMS - 1;
            let mut press = |sh: &Shared, ch, cc, v| {
                assert!(s.cc(sh, ch, cc, v, |_| 0.0, |_| Some(steps)));
                sh.playing(run, 0.0) * steps as f32
            };
            assert_eq!([(115, 1.0), (115, 0.0), (115, 1.0), (115, 0.0), (114, 1.0), (114, 0.0)].map(|(cc, v)| press(&sh, 0, cc, v)), [1.0, 1.0, 1.0, 1.0, 0.0, 0.0]);
            // taught the button it already has, it keeps both
            sh.learn(Some(run));
            assert_eq!((press(&sh, 0, 115, 1.0), press(&sh, 0, 115, 0.0), press(&sh, 0, 114, 1.0)), (1.0, 1.0, 0.0));
            assert_eq!((sh.learning(), sh.take_learned()), (None, None));
            // another parameter can have the button
            sh.learn(Some(3));
            assert!(s.cc(&sh, 0, 115, 1.0, |_| 0.0, |_| Some(1)));
            assert_eq!((sh.binds(0, 115), sh.playing(3, 0.0), sh.playing(run, 0.0)), (Some(3), 1.0, 0.0));
            sh.unbind(run);
            assert!(!s.cc(&sh, 0, 114, 1.0, |_| 0.0, |_| Some(steps)));
        }
    }

    #[test]
    fn the_arrows_ask_for_patches_and_the_loop_button_is_a_pad() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind_drum_buttons(&LAUNCHKEY_61, 4);
        let mut send = |cc, v| assert!(s.cc(&sh, 0, cc, v, |_| 0.0, |_| Some(1)));
        for v in [1.0, 0.0] {
            send(116, v);
            assert_eq!(sh.playing(4, 0.0), v, "down only while it is held");
        }
        for cc in [113, 113, 113, 112] { for v in [1.0, 0.0] { send(cc, v) } }
        assert_eq!((sh.take_patch_steps(), sh.take_patch_steps()), (2, 0));
        // an arrow can be taught something else
        sh.learn(Some(5));
        assert!(s.cc(&sh, 0, 112, 1.0, |_| 0.0, |_| Some(1)));
        assert_eq!((sh.binds(0, 112), sh.take_patch_steps()), (Some(5), 0));
    }

    #[test]
    fn a_driven_value_plays_is_sent_on_and_lets_go_of_the_hardware() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        s.value(&sh, 3, 0.5);
        cc(&mut s, &sh, 0.5, 0.5); // the fader has hold
        for _ in 0..2 {
            sh.drive(3, 0.2, 0.5);
            assert_eq!((s.value(&sh, 3, 0.5), sh.uncommitted(3)), (0.2, Some(0.2)));
            cc(&mut s, &sh, 0.6, 0.5);
            assert_eq!(s.value(&sh, 3, 0.5), 0.2, "the fader waits again");
            sh.committed(3, 0.2);
            assert_eq!(s.value(&sh, 3, 0.2), 0.2);
            assert_eq!(s.value(&sh, 3, 0.5), 0.5, "the mouse moves it; the same drive must work a second time");
        }
    }

    #[test]
    fn an_older_commit_coming_back_does_not_undo_a_newer_drive() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        s.value(&sh, 3, 0.5);
        sh.drive(3, 0.3, 0.5);
        sh.committed(3, 0.3);
        sh.drive(3, 0.8, 0.5);
        assert_eq!(s.value(&sh, 3, 0.5), 0.8);
        assert_eq!(s.value(&sh, 3, 0.3), 0.8, "0.3 arrives late");
        assert_eq!(sh.uncommitted(3), Some(0.8));
    }

    #[test]
    fn a_quick_turn_of_a_stepped_control_keeps_its_last_step() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        s.value(&sh, 3, 0.0);
        let turn = |s: &mut Surface, v| s.cc(&sh, 15, 5, v, |_| 0.0, |_| Some(5));
        turn(&mut s, 0.47);
        let sent = sh.uncommitted(3).unwrap();
        sh.committed(3, sent);
        turn(&mut s, 0.62);
        assert!(near(s.value(&sh, 3, 0.4), 0.6), "0.4 is the first move coming back");
        assert!(near(sh.uncommitted(3).unwrap(), 0.6));
    }

    #[test]
    fn a_long_scale_waits_to_be_picked_up() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 200);
        s.value(&sh, 200, 0.0);
        let turn = |s: &mut Surface, v| s.cc(&sh, 15, 5, v, |_| 0.0, |_| Some(99));
        turn(&mut s, 0.5);
        assert_eq!((s.value(&sh, 200, 0.0), sh.ghost(200)), (0.0, Some(0.5)));
        turn(&mut s, 0.0);
        turn(&mut s, 0.5);
        assert!(near(s.value(&sh, 200, 0.0), 50.0 / 99.0));
    }

    #[test]
    fn learn_binds_the_next_control_and_replaces_the_old_one() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        sh.learn(Some(3));
        assert!(!s.cc(&sh, 0, 64, 1.0, |_| 0.0, |_| None), "the sustain pedal is not learnable");
        assert!(s.cc(&sh, 0, 1, 0.0, |_| 0.0, |_| None));
        assert_eq!(sh.take_learned(), Some((0, 1, 3)));
        assert_eq!(sh.take_learned(), None);
        assert!(!s.cc(&sh, 15, 5, 0.5, |_| 0.0, |_| None));
        assert!(sh.learning().is_none());
    }
}
