//! The String-A74 sound: a clock and dividers that always run, one gate for each key, the registers' fixed filters, a bass that plays
//! the lowest key, a fade-in for the strings, and the ensemble. No key ever takes another's place.

use crate::Patch;
use crate::voicing::{Eight, GROUPS, four};
use std::{f32::consts::TAU, sync::LazyLock};
use synth_dsp::around::{Pace, Turn};
use synth_dsp::Smooth;
use synth_dsp::circuit::Filter;
use synth_dsp::divider::{Divider, Spikes};
use synth_dsp::ensemble::{Ensemble, Sweeps};
use synth_dsp::filter::LowPass;
use synth_dsp::highpass::HighPass;
use synth_dsp::parts::Parts;
use crate::swell::Swell;
use synth_dsp::oversample::Decimate2;
use synth_plugin::{BLOCK, Engine};

/// The lowest of the original's 49 keys; notes beyond either end use the nearest group's filter.
const LOWEST: u8 = 36;
/// Ten keys to a group, but the lowest has nine.
const GROUP_KEYS: u8 = 10;
/// The bass listens to the lowest 20 keys.
const BASS_END: u8 = LOWEST + 20;

/// The current that a tone's spike could take over from a gate at its height, in amperes: 10.2 V behind 100k, less what the parts beside it take.
const SPIKE_A: f32 = 99.2e-6;
/// What a key draws through its gate while it is down, as a share of that. The spike is cut off flat there.
const HELD: f32 = 0.61;
/// The two gates' 100k empty each key's memory, to a little beyond where they shut.
const GATES_S: f32 = 0.876;
const GATES_TO: f32 = -0.087;
/// How far it is from a gate shut to one held, in volts, and where shut is.
const HELD_V: f32 = 6.17;
const SHUT_V: f32 = -11.69;
/// What the key's list of parts has for it.
struct Key {
    /// Its memory in farads, and the seconds in which the key fills it.
    memory: f32,
    opens_s: f32,
    /// Besides the gates, SUSTAIN LENGTH empties it through a diode, two resistors and the slider, which goes from -15 V to one more resistor at ground. The first is each key's own.
    own: f32,
    shared: f32,
    slider: f32,
    below: f32,
}
impl Key {
    /// Read once, by the first `Strings`, which isn't made while sound plays.
    fn shared() -> &'static Self {
        static KEY: LazyLock<Key> = LazyLock::new(|| {
            let [list] = Parts::read(include_str!("../../../circuits/stringa74/key.txt")).cut(["C279 R296 R394 R435 SUS R3K3"], &[
                ("C8 R18a D8 R22a R5a C4 R18b D4 R22b R5b", "the spikes are `Spikes`, all with one share of the cycle"),
                ("R99 R81 Q8 C404 Q4 C403 R198 R180", "the gates: `SPIKE_A` and `HELD` are what they come to, and `GATES_S` is what R198 and R180 do with C279, so it changes with C279 too"),
                ("KEY R431 D434", "what a new key does to the others: `CUT_S` and `CUT_V`"),
                ("D345", "the diode is `DIODE_V`"),
            ]);
            let of = |name| list.part(name).number();
            // `Wire::at` has the slider's ohms go evenly along it
            assert_eq!(list.part("SUS").taper(), "B");
            Key { memory: of("C279") as f32, opens_s: (of("R296") * of("C279")) as f32, own: of("R394") as f32, shared: of("R435") as f32, slider: of("SUS") as f32, below: of("R3K3") as f32 }
        });
        &KEY
    }
}
const DIODE_V: f32 = 0.6;
/// A new key lifts that wire for so long, and to this: old notes are cut.
const CUT_S: f32 = 0.0145;
const CUT_V: f32 = -1.4;

/// The bass's own envelope, 22 uF, which SUSTAIN LENGTH leaves alone. Shut, it goes on for a way beyond nothing.
const BASS_IN_S: f32 = 0.166;
const BASS_OUT_S: f32 = 0.417;
const BASS_OUT_TO: f32 = -0.17;
/// The bass's spikes, contrabass and cello, and the filter after them.
const BASS_SPIKE_S: [f32; 2] = [188e-6, 128e-6];
const BASS_FILTER: (f32, f32) = (216.0, 1.06);
/// The coupling capacitors' two ends, as one.
const BASS_LOW_CUT_HZ: f32 = 55.0;

/// Volts of the spikes before the filter, with the slider at its top, for either.
const BASS: [f32; 2] = [0.167, 0.2];
/// With viola and violin on, each loads the other: what is left of either. In the drawing the viola's overtones lose a little more.
const BOTH: [f32; 2] = [0.87, 0.914];
const OUTPUT: f32 = 0.113;
/// Without the ensemble: as loud on either side as its lines are.
const PLAIN: f32 = 1.12;

const BEND: f32 = 2.0;
const VIBRATO_HZ: f32 = 5.8;
const VIBRATO: f32 = 0.35;
/// So long after the last key has closed nothing is calculated any more.
const REST_S: f32 = 0.25;

/// How long a key sounds after it is let go.
pub fn tail_s(sustain: f32) -> f32 {
    let (dt, wire) = (1e-4, Wire::at(sustain));
    let mut g = 1.0;
    (0..).take_while(|_| { g = wire.falls(g, dt); g > 0.0 }).count() as f32 * dt
}
/// Where the wire that empties the keys' memories stands, as a gate would be, and how fast it pulls.
#[derive(Clone, Copy)]
struct Wire {
    to: f32,
    per_s: f32,
}
impl Wire {
    fn new(volts: f32, ohms: f32) -> Self { Self { to: (SHUT_V - volts + DIODE_V) / HELD_V, per_s: 1.0 / (ohms * Key::shared().memory) } }
    /// SUSTAIN LENGTH from 0 to 1.
    fn at(sustain: f32) -> Self {
        let k = Key::shared();
        let (above, below) = (k.slider * (1.0 - sustain), k.below + k.slider * sustain);
        Self::new(-15.0 * below / (above + below), k.own + k.shared + above * below / (above + below))
    }
    /// The gate after `dt` seconds.
    #[inline]
    fn falls(self, g: f32, dt: f32) -> f32 {
        (g - dt * ((g - GATES_TO) / GATES_S + (g - self.to).max(0.0) * self.per_s)).max(0.0)
    }
}

/// The tone filters of the original's second output: the bottom, a little of everything and more of its top, and the very top. The original
/// is 10 dB below its first output there, for an input that wants less; here the two are alike.
#[derive(Clone)]
struct LowOutput {
    sr: f32,
    bottom: [LowPass; 2],
    /// 56k with 820 pF across it, and 33k.
    some: HighPass,
    /// Two 220 pF with 27k and 60k.
    top: [f32; 2],
}
/// The very top's corner and Q.
const TOP: (f32, f32) = (17_970.0, 0.745);
/// What comes through of everything, below and above this corner.
const SOME: [f32; 2] = [0.112, 0.303];
const SOME_HZ: f32 = 9360.0;

impl LowOutput {
    fn new(sr: f32) -> Self {
        Self { sr, bottom: [LowPass::new(1137.0, 2.12, sr), LowPass::new(801.0, 0.66, sr)], some: Default::default(), top: [0.0; 2] }
    }
    #[inline]
    fn next(&mut self, x: f32, g: f32) -> f32 {
        let bottom = self.bottom.iter_mut().fold(x, |x, f| f.next(x));
        let some = SOME[0] * x + (SOME[1] - SOME[0]) * self.some.process(x, SOME_HZ, self.sr);
        // two integrators around the high-pass, solved together
        let k = 1.0 / TOP.1;
        let top = (x - (g + k) * self.top[0] - self.top[1]) / (1.0 + g * (g + k));
        let band = g * top + self.top[0];
        let low = g * band + self.top[1];
        self.top = [g * top + band, g * band + low];
        bottom + top + some
    }
}

pub struct Strings {
    sr: f32,
    key: &'static Key,
    clock: Divider,
    spikes: &'static Spikes,
    /// Every key's gate, 0..1.
    gate: [f32; 128],
    /// Keys whose gate is not shut, down or not.
    open: u128,
    down: u128,
    /// Keys let go while the pedal is down.
    pedalled: u128,
    pedal: bool,
    cut: u32,
    swell: Swell,
    /// Keys that are to end now, whatever the slider says, and the same for the bass.
    hush: u128,
    hush_bass: bool,
    /// Levels of the 8' and 4' registers now, to skip what can't be heard.
    levels: [f32; 2],
    /// Those, and the viola, as far as has been looked: switched off and faded out.
    off: [bool; 3],
    bass_note: u8,
    bass_env: f32,
    bass_spike: [f32; 2],
    bass_filter: LowPass,
    bass_low: HighPass,
    /// The 8' filters without and with the horn's parts, then both again with the viola's tab off. One of them runs.
    eight: [Eight; 4],
    now: usize,
    viola: f32,
    four: Filter<GROUPS, 1>,
    ensemble: Ensemble,
    dec: [Decimate2; 2],
    low_out: [LowOutput; 2],
    smooth: Smooth<11>,
    bend: f32,
    wheel: f32,
    vibrato: f32,
    tune: f32,
    idle_s: f32,
    pace: Pace,
    /// Silent samples the ensemble's sweeps haven't been told of: many short rests would be rounded otherwise than one.
    rested: usize,
}

impl Strings {
    fn held(&self) -> u128 {
        self.down | self.pedalled
    }
}

impl Engine for Strings {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        let sr2 = 2.0 * sr;
        Self {
            pace: Pace::default(),
            rested: 0,
            sr,
            key: Key::shared(),
            clock: Divider::default(),
            spikes: Spikes::shared(),
            gate: [0.0; 128],
            open: 0,
            down: 0,
            pedalled: 0,
            pedal: false,
            cut: 0,
            swell: Default::default(),
            hush: 0,
            hush_bass: false,
            levels: [0.0; 2],
            off: [false; 3],
            bass_note: LOWEST,
            bass_env: BASS_OUT_TO,
            bass_spike: [0.0; 2],
            bass_filter: LowPass::new(BASS_FILTER.0, BASS_FILTER.1, sr2),
            bass_low: Default::default(),
            eight: [0, 1, 2, 3].map(|i| Eight::new(i & 1 == 1, i & 2 == 2, sr2)),
            now: 0,
            viola: 0.0,
            four: four(sr2),
            ensemble: Ensemble::new(sr2),
            dec: Default::default(),
            low_out: [LowOutput::new(sr2), LowOutput::new(sr2)],
            smooth: Smooth::new(sr),
            bend: 0.0,
            wheel: 0.0,
            vibrato: 0.0,
            tune: f32::NAN,
            idle_s: f32::MAX,
        }
    }

    fn note_on(&mut self, note: u8, _velocity: f32, _: &Patch) {
        let key = 1u128 << (note & 127);
        if self.held() == 0 { self.swell.start() }
        self.hush &= !key;
        if self.held() & key == 0 { self.cut = (CUT_S * self.sr).ceil() as u32 }
        self.down |= key;
        self.pedalled &= !key;
        self.open |= key;
    }
    fn note_off(&mut self, note: u8, _: &Patch) {
        let key = 1u128 << (note & 127);
        if self.pedal { self.pedalled |= self.down & key }
        self.down &= !key;
    }
    fn pedal(&mut self, on: bool, _: &Patch) {
        self.pedal = on;
        if !on { self.pedalled = 0 }
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        (self.down, self.pedalled, self.pedal) = (0, 0, false);
        (self.hush, self.hush_bass) = (self.open, true);
    }
    fn reset(&mut self) {
        (self.pace, self.rested) = (Pace::default(), 0);
        (self.clock, self.gate, self.open, self.down, self.pedalled) = (Divider::default(), [0.0; 128], 0, 0, 0);
        (self.cut, self.swell, self.hush, self.hush_bass, self.levels) = (0, Default::default(), 0, false, [0.0; 2]);
        (self.bass_note, self.bass_env, self.bass_spike, self.bass_low) = (LOWEST, BASS_OUT_TO, [0.0; 2], Default::default());
        self.bass_filter.reset();
        self.eight.iter_mut().for_each(Eight::settle);
        (self.now, self.viola) = (0, 0.0);
        self.four.reset();
        self.ensemble.renew();
        (self.dec, self.low_out) = (Default::default(), [LowOutput::new(2.0 * self.sr), LowOutput::new(2.0 * self.sr)]);
        (self.smooth, self.vibrato, self.tune, self.idle_s) = (Smooth::new(self.sr), 0.0, f32::NAN, f32::MAX);
    }
    fn sounding(&self) -> u128 {
        self.held()
    }
    fn silent(&self) -> bool {
        self.idle_s > REST_S
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(left.len()) { self.stretch(p, t, &mut left[t.at()], &mut right[t.at()]) }
    }
}

impl Strings {
    fn stretch(&mut self, p: &Patch, t: Turn, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let (sr, sr2) = (self.sr, 2.0 * self.sr);
        let dt = if t.due { Pace::EVERY as f32 / sr } else { 0.0 };
        let on = |b: bool, x: f32| if b { x } else { 0.0 };

        self.vibrato = (self.vibrato + VIBRATO_HZ * dt).fract();
        let tune = 0.01 * p.tune.0 + BEND * self.bend + VIBRATO * self.wheel * (TAU * self.vibrato).sin();
        if t.due && tune != self.tune {
            // over a few blocks, so that a wheel's steps don't show
            self.tune = if self.tune.is_nan() || (tune - self.tune).abs() < 1e-4 { tune } else { self.tune + (tune - self.tune) * (1.0 - (-dt / 0.004).exp()) };
            self.clock.tune(self.tune, sr2);
        }

        let held = self.held();
        let low = held & ((1 << BASS_END) - 1);
        if low != 0 { (self.bass_note, self.hush_bass) = (low.trailing_zeros() as u8, false) }
        let bass_to = if low != 0 { (1.0, BASS_IN_S) } else if self.hush_bass { (BASS_OUT_TO, 0.04) } else { (BASS_OUT_TO, BASS_OUT_S) };
        self.idle_s = if self.open != 0 || self.bass_env > 0.0 { 0.0 } else { self.idle_s + dt };
        let resting = self.silent();
        // Many keys leave the brass's large capacitors off their rest, for seconds. Unheard, but it must not end in a step.
        let brass = on(self.idle_s <= 0.1 && (p.horn || p.trumpet), 1.0);
        let strings = if p.viola && p.violin { BOTH } else { [1.0; 2] };
        let goal = [
            on(p.viola, strings[0]), on(p.violin, strings[1]), brass, on(p.contrabass, BASS[0]), on(p.cello, BASS[1]), p.bass * p.bass, p.crescendo,
            OUTPUT * p.volume * p.volume, on(!p.modulation, PLAIN), on(p.modulation, 1.0), on(p.output, 1.0),
        ];
        if resting {
            // the clock and the sweeps run on; there is nothing else to hear
            if t.whole() { self.clock.advance(2 * Pace::EVERY) }
            if t.due && self.idle_s - dt <= REST_S { self.eight.iter_mut().for_each(Eight::settle) }
            self.smooth = Smooth::new(sr);
            self.bass_env = BASS_OUT_TO;
            left.fill(0.0);
            right.fill(0.0);
            self.rested += n;
            if t.whole() { self.ensemble.rest(2 * std::mem::take(&mut self.rested), &Sweeps::CLASSIC) }
            return;
        }
        if self.rested > 0 { self.ensemble.rest(2 * std::mem::take(&mut self.rested), &Sweeps::CLASSIC) }

        // the keys, into their groups
        let mut buses = [[[0.0f32; GROUPS]; 2 * BLOCK]; 2];
        let (slider, lifted) = (Wire::at(p.sustain), Wire::new(CUT_V, self.key.own));
        let shortest = Wire::at(0.0);
        let rate = |tau: f32| 1.0 - (-1.0 / (tau * sr)).exp();
        let opens = rate(self.key.opens_s);
        // the clock stays where it was when it was last time, or what is rounded in a step would come out otherwise with each run
        let gone = 2 * (Pace::EVERY - t.left) as u32;
        let clock = self.clock.clone();
        let from = |note: u8| { let step = clock.step(note); (clock.phase(note).wrapping_add(step.wrapping_mul(gone)), step) };
        // that a register has faded out is found out when it is time
        for ((off, wanted), level) in self.off.iter_mut().zip([p.viola || p.trumpet || p.horn, p.violin, p.viola]).zip([self.levels[0], self.levels[1], self.viola]) {
            *off = !wanted && if t.due { level < 1e-6 } else { *off };
        }
        let mut keys = self.open;
        while keys != 0 {
            let key = keys.trailing_zeros() as u8;
            keys &= keys - 1;
            let (down, hushed) = (held >> key & 1 == 1, self.hush >> key & 1 == 1);
            let mut gate = [0.0f32; BLOCK];
            let mut g = self.gate[key as usize];
            for (i, x) in gate[..n].iter_mut().enumerate() {
                g = if down { g + (1.0 - g) * opens } else {
                    let wire = if self.cut > i as u32 { lifted } else if hushed { shortest } else { slider };
                    wire.falls(g, 1.0 / sr)
                };
                *x = HELD * g;
            }
            if t.whole() && down && g > 0.9999 { g = 1.0 }
            if g <= 0.0 { (self.open, self.hush) = (self.open & !(1 << key), self.hush & !(1 << key)) }
            let steady = self.gate[key as usize] >= 1.0 && g >= 1.0;
            self.gate[key as usize] = g;
            let group = (key.saturating_sub(LOWEST - 1) / GROUP_KEYS).min(GROUPS as u8 - 1) as usize;
            for (bus, note) in buses.iter_mut().zip([key, key + 12]) {
                // a register just switched off fades out first. The gates' steady current flows whether it is heard or not: else switching it on would thump
                let heard = !self.off[(note != key) as usize];
                let Some(band) = Spikes::band(self.clock.rate(note)).filter(|_| heard) else {
                    for (i, b) in bus[..2 * n].iter_mut().enumerate() { b[group] += Spikes::mean(gate[i / 2]) - gate[i / 2] }
                    continue;
                };
                let (mut at, step) = from(note);
                for (i, b) in bus[..2 * n].iter_mut().enumerate() {
                    let level = if steady { HELD } else { gate[i / 2] };
                    // the gate's steady current, less what the spike takes over
                    b[group] += self.spikes.at(band, at, level) + Spikes::mean(level) - level;
                    at = at.wrapping_add(step);
                }
            }
        }

        // a viola just switched off fades out first
        let now = p.horn as usize + if self.off[2] { 2 } else { 0 };
        if now != self.now {
            let was = self.eight[self.now].clone();
            self.eight[now].take_over(&was);
            self.now = now;
        }
        self.cut = self.cut.saturating_sub(n as u32);
        // the bass, an octave apart, both from the lowest key; there is no octave below the lowest twelve notes
        let bass = [self.bass_note.checked_sub(12), Some(self.bass_note)].map(|b| b.map_or((0, 0), &from));
        if t.whole() { self.clock.advance(2 * Pace::EVERY) }
        let spike_fall = BASS_SPIKE_S.map(|s| (-1.0 / (s * sr2)).exp());
        let bass_k = rate(bass_to.1);
        // below 20 kHz the corner would lie beyond half the rate, where the tangent is negative and the filter grows without end
        let top_g = (0.5 * TAU * TOP.0.min(0.45 * sr2) / sr2).tan();

        for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let [viola, violin, brass, contrabass, cello, bass_level, crescendo, volume, plain, wet, low_output] = self.smooth.next(&goal);
            self.bass_env += (bass_to.0 - self.bass_env) * bass_k;
            self.swell.swell(crescendo, 1.0 / sr);
            (self.levels, self.viola) = ([viola + brass, violin], viola);
            let mut out = [[0.0f32; 2]; 2];
            for (j, out) in out.iter_mut().enumerate() {
                let at = 2 * i + j;
                let mut round = [0.0f32; 2];
                for (((spike, spike_fall), (start, step)), round) in self.bass_spike.iter_mut().zip(spike_fall).zip(bass).zip(&mut round) {
                    *spike *= spike_fall;
                    let now = start.wrapping_add(step.wrapping_mul(at as u32 + 1));
                    // the jump falls between two samples, and is rounded over both: else it would alias down into the notes
                    if now < step {
                        let past = now as f32 / step as f32;
                        *spike += spike_fall.powf(past);
                        *round = -0.5 * (1.0 - past) * (1.0 - past);
                    } else if now > step.wrapping_neg() {
                        let past = 1.0 - now.wrapping_neg() as f32 / step as f32;
                        *round = 0.5 * past * past;
                    }
                }
                let spikes = contrabass * (self.bass_spike[0] + round[0]) + cello * (self.bass_spike[1] + round[1]);
                let bass = self.bass_low.process(self.bass_filter.next(spikes), BASS_LOW_CUT_HZ, sr2) * self.bass_env.max(0.0) * bass_level;
                let [va, br] = self.eight[self.now].process(buses[0][at].map(|x| SPIKE_A * x));
                let [vi] = self.four.process(buses[1][at].map(|x| SPIKE_A * x));
                let x = self.swell.process(viola * va + violin * vi + bass, brass * br, 1.0 / sr2);
                let (a, b) = self.ensemble.next(x, &Sweeps::CLASSIC);
                // the filter before the lines stands in both ways
                let x = self.ensemble.direct();
                *out = [wet * a + plain * x, wet * b + plain * x];
                for (x, tone) in out.iter_mut().zip(&mut self.low_out) { *x += low_output * (tone.next(*x, top_g) - *x) }
            }
            for (k, side) in [l, r].into_iter().enumerate() {
                *side = volume * self.dec[k].process(out[0][k], out[1][k]);
            }
        }
    }
}

#[cfg(test)]
mod tests;
