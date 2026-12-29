//! Hardware controllers for a synth whose parameters are numbered 0..n and valued 0..1.
//!
//! The audio thread sees the MIDI; only the host or the editor may change a parameter. So a CC sets an *override*,
//! which the engine uses at once, and an open editor then commits it to the parameter (which records automation and
//! moves the panel). Any other change to the parameter (automation, a preset, the mouse) drops the override.
//! Everything shared is atomic: no locks or allocation on the audio thread.

pub mod cables;
pub mod score;
pub mod screen;
pub mod tape;
pub mod composer;

use std::sync::{Arc, Mutex};
use synth_samples::{Bank, SLOTS, factory};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}};

pub const MAX_PARAMS: usize = 512;
/// Where a parameter's number goes: there is none.
pub const NO_PARAM: u16 = u16::MAX;
/// The same for a key or a step.
const NONE: u8 = 0xff;
/// The sustain pedal and channel-mode messages can't be bound.
pub const fn bindable(cc: u8) -> bool {
    cc != 64 && cc < 120
}

/// A set of default bindings: (channel 0-15, first CC, how many consecutive CCs).
pub struct Profile {
    pub name: &'static str,
    pub faders: &'static [(u8, u8, u8)],
    pub knobs: &'static [(u8, u8, u8)],
}

/// From Novation's programmer's reference guides, DAW-mode controls (channel 16): MK4 faders CC 5-13, MK3 faders
/// CC 53-61, MK3 pots CC 21-28, MK4 encoders CC 85-92 (from the guide's touch-message example, 55h). Custom modes
/// send whatever they were set up to send, so those are learned.
pub const LAUNCHKEY_61: Profile = Profile {
    name: "Launchkey 61",
    faders: &[(15, 5, 9), (15, 53, 9)],
    knobs: &[(15, 21, 8), (15, 85, 8)],
};

pub struct Shared {
    /// (channel, cc) -> parameter
    map: Vec<AtomicU16>,
    over: Vec<AtomicU32>,
    committed: Vec<AtomicU32>,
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
pub const KEYS: usize = 128;

fn byte(v: f32) -> u8 {
    (v * 255.0).round() as u8
}

/// One bit per parameter.
#[derive(Default)]
struct Bits([AtomicU64; MAX_PARAMS / 64]);
impl Bits {
    fn has(&self, i: usize) -> bool {
        self.0[i / 64].load(Relaxed) >> (i % 64) & 1 == 1
    }
    fn add(&self, i: usize) {
        self.0[i / 64].fetch_or(1 << (i % 64), Relaxed);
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
            ghost: cells(MAX_PARAMS),
            driven: Bits::default(),
            resend: Bits::default(),
            turned: Bits::default(),
            pending_name: Mutex::new(None),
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
        self.map.iter().filter(|m| m.load(Relaxed) == param as u16).for_each(|m| m.store(NO_PARAM, Relaxed));
    }
    pub fn bind_profile(&self, p: &Profile, faders: &[usize], knobs: &[usize]) {
        for (ranges, params) in [(p.faders, faders), (p.knobs, knobs)] {
            for &(ch, first, n) in ranges {
                params.iter().take(n as usize).enumerate().for_each(|(i, &q)| self.bind(ch, first + i as u8, q));
            }
        }
    }
    /// The parameter that this control moves now.
    pub fn binds(&self, ch: u8, cc: u8) -> Option<usize> {
        let p = self.slot(ch, cc).load(Relaxed);
        (p != NO_PARAM).then_some(p as usize)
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
    /// A hardware change the parameter does not have yet. Call `committed` when it is sent to the host.
    pub fn uncommitted(&self, param: usize) -> Option<f32> {
        let v = get(&self.over[param])?;
        (get(&self.committed[param]) != Some(v) || self.resend.has(param)).then_some(v)
    }
    pub fn committed(&self, param: usize, v: f32) {
        self.resend.remove(param);
        put(&self.committed[param], Some(v));
    }
    /// Sets a parameter from outside the host and the panel, as if a control had moved: heard at once, and passed on to
    /// the host by an open editor.
    pub fn drive(&self, param: usize, v: f32) {
        // `committed` stays: the host may still be about to echo it, and that must not cancel this
        put(&self.over[param], Some(v));
        put(&self.ghost[param], None);
        self.resend.add(param);
        self.driven.add(param);
    }
    /// The value being played, given the host's.
    pub fn playing(&self, param: usize, host: f32) -> f32 {
        get(&self.over[param]).unwrap_or(host)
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
        }
        let over = get(&sh.over[i]);
        if param != self.seen[i] {
            let first = self.seen[i].is_nan();
            self.seen[i] = param;
            // our own commit coming back must not cancel a newer hardware move
            let echo = get(&sh.committed[i]).is_some_and(|c| near(c, param));
            if !echo && !first {
                put(&sh.over[i], None);
                // or a later move to the value last committed would not be sent on
                put(&sh.committed[i], None);
                self.held[i] = false;
                return param;
            }
        }
        match over {
            Some(v) if near(v, param) => {
                put(&sh.over[i], None);
                param
            }
            Some(v) => v,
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
        if let Some(p) = sh.learning() {
            sh.unbind(p);
            sh.bind(ch, cc, p);
            sh.learn(None);
            sh.learned.store(1 << 31 | (p as u32) << 16 | (ch as u32) << 8 | cc as u32, Relaxed);
            self.held[p] = false;
            self.phys[p] = f32::NAN;
        }
        let p = sh.slot(ch, cc).load(Relaxed);
        if p == NO_PARAM {
            return false;
        }
        let p = p as usize;
        sh.turned.add(p);
        let cur = get(&sh.over[p]).unwrap_or_else(|| current(p));
        let was = std::mem::replace(&mut self.phys[p], v);
        let steps = steps(p).filter(|n| *n > 0);
        let crossed = (was - cur) * (v - cur) <= 0.0; // false when `was` is NaN
        if steps.is_some_and(|n| n < SCALE) || self.held[p] || crossed || (v - cur).abs() <= PICKUP {
            self.held[p] = true;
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
        sh.drive(67, 0.5);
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
        sh.drive(2, 0.4);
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
    fn a_driven_value_plays_is_sent_on_and_lets_go_of_the_hardware() {
        let (sh, mut s) = (Shared::default(), Surface::default());
        sh.bind(15, 5, 3);
        s.value(&sh, 3, 0.5);
        cc(&mut s, &sh, 0.5, 0.5); // the fader has hold
        for _ in 0..2 {
            sh.drive(3, 0.2);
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
        sh.drive(3, 0.3);
        sh.committed(3, 0.3);
        sh.drive(3, 0.8);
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
