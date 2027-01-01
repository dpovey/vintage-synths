//! The current that is the whole mix's gain. An accent adds to it for a tenth of a second; the capacitor that START charges and STOP empties fades it in and out.

use super::{code, drawn::*};
use synth_dsp::{board::{Board, VT, halves}, solver::In};

/// C119 charges C126 through R126 when Q8 lets go, and ACCENT gives a share of what Q9 then has. `after`: volts behind Q7.
pub(super) fn accent(sr: f64) -> Drawn<3> {
    let mut b = Board::new(&[("+15", SUPPLY), ("half", SUPPLY / 2.0)]);
    let after = In::Volts(b.source("after"));
    b.r("after", "k8", 10e3); // R126
    let q8 = b.moving("k8", "gnd");
    b.c("k8", "d", 0.18e-6); // C119
    b.r("d", "gnd", 100e3); // R127
    b.d("d", "h"); // D108
    b.c("h", "gnd", 33e-9); // C126
    b.r("h", "b9", 1e3); // R128
    amplifies(&mut b, "+15", "b9", "e9", SWITCHES); // Q9
    b.r("e9", "top", 470.0); // R233
    let [above, below] = b.pot("top", "w", "gnd"); // VR104
    for n in ["top", "w"] { b.r(n, "gnd", 10e6) } // not there: the solver wants ways that no knob moves
    b.r("w", "b10", 1e3); // R129
    amplifies(&mut b, "+15", "b10", "e10", SWITCHES); // Q10
    b.r("e10", "gnd", 10e3); // R198
    b.r("e10", "half", 120e3); // R133 into IC117B
    Drawn::new(b, code::accent::WRITTEN, 2, &[(after, AFTER)], &["e10"], [(q8, SHUT), (above, 1.0 / 5e3), (below, 1.0 / 5e3)], sr)
}
/// Q8 down and open, in siemens.
const SHUT: f64 = 1.0 / 20.0;
const LETS_GO: f64 = 1e-9;
/// Volts at Q7's emitter with C118 full.
const AFTER: f64 = FULL - JUNCTION;
/// Q6's emitter when it is up; a junction; C118 full.
const UP: f64 = 13.83;
const JUNCTION: f64 = 0.67;
const FULL: f64 = UP - 0.37;
const C118: f64 = 33e-6;
/// Where VR103 puts the gain without an accent: its wiper's volts, in the middle.
const VR103: f64 = 8.75;
/// Below this nothing is heard.
const SILENT_A: f64 = 3e-8;

/// The switches FADE IN and FADE OUT: off, short or long, in ohms (R261 to R264).
pub const IN: [f64; 3] = [1.0, 27e3, 54e3];
pub const OUT: [f64; 3] = [1.0, 82e3, 202e3];

#[derive(Clone)]
pub struct Swell {
    accent: Paced<3, 1>,
    /// C118's volts.
    held: f64,
    /// Of Q534: volts from its base to its emitter.
    junction: f64,
    gain: f64,
    /// What `gain` changes by with each sample until it is worked out again, and for how many samples after an accent's start that is each time.
    slope: f64,
    quick: u32,
    each: u32,
    at: u32,
    dt: f64,
    was: bool,
    /// Samples since an accent; after so many its circuit has come to rest.
    since: u32,
    settled: u32,
    /// `gain` wasn't worked out, because nobody heard it.
    stale: bool,
}
/// How long its start takes.
const QUICK_S: f64 = 0.003;
/// How long an accent can still be told from none.
const GONE_S: f64 = 3.0;
impl Swell {
    pub fn new(sr: f64) -> Self {
        let mut s = Self { accent: Paced::new(accent, sr), held: FULL, junction: 0.0, gain: 0.0, slope: 0.0, quick: 0, each: (sr / 12e3).round().max(1.0) as u32, at: 0, dt: 0.0, was: false, since: 0, settled: (GONE_S * sr) as u32, stale: false };
        s.since = s.settled;
        s.dt = s.each as f64 / sr;
        s.rest();
        s
    }
    /// What the gain is with nothing going on.
    fn rest(&mut self) {
        self.junction = 0.55;
        for _ in 0..64 { self.gain = self.current(0.6) }
        (self.slope, self.quick) = (0.0, 0);
        self.stale = false;
    }
    /// Amperes. `struck`: the accent's trigger is on; `knob`: ACCENT; `up`: not stopped; `fades`: ohms of both switches; `heard`: whether anybody asks for it. If not, it gives what it gave before.
    #[inline]
    pub fn next(&mut self, struck: bool, knob: f64, up: bool, fades: [f64; 2], heard: bool) -> f64 {
        if struck && !self.was {
            self.accent.strike();
            self.quick = (QUICK_S / self.dt) as u32 * self.each;
        }
        self.was = struck;
        self.since = if struck { 0 } else { self.since.saturating_add(1) };
        if !heard && self.since > self.settled {
            if self.at == 0 { self.charge(up, fades) }
            self.at = (self.at + 1) % self.each;
            self.stale = true;
            return self.gain;
        }
        let [above, below] = halves(10e3, knob);
        let [e10] = self.accent.next([self.held - JUNCTION], [if struck { LETS_GO } else { SHUT }, above, below]);
        let due = self.at == 0;
        if due { self.charge(up, fades) }
        self.at = (self.at + 1) % self.each;
        if std::mem::take(&mut self.stale) {
            for _ in 0..64 { self.gain = self.current(e10) }
            self.slope = 0.0;
        }
        // three exponentials, so as rarely as the capacitor: what moves the gain is slow, but for an accent's start
        if self.quick > 0 {
            self.quick -= 1;
            (self.gain, self.slope) = (self.current(e10), 0.0);
        } else if due {
            self.slope = (self.current(e10) - self.gain) / self.each as f64;
        }
        self.gain += self.slope;
        self.gain
    }
    /// C118 over `each` samples, towards where its diodes let it go.
    fn charge(&mut self, up: bool, [fade_in, fade_out]: [f64; 2]) {
        let (held, dt) = (self.held, self.dt);
        let goes = |to: f64, ohms: f64| (to - held) * (1.0 - (-dt / (ohms * C118)).exp());
        // R123, R124 and D107 bring it up to half, whatever the switch says
        let half = UP / 2.0 - JUNCTION;
        self.held += if !up { goes(JUNCTION.min(held), fade_out + 1120.0) /* D351 */ } else if held < half { goes(half, 280.0) + goes(FULL, fade_in + 100.0) } else { goes(FULL, fade_in + 100.0) /* D350 */ };
        self.held = self.held.min(FULL);
    }
    /// IC117B adds the accent, the fade and VR103; Q534 turns its volts into a current.
    #[inline]
    fn current(&mut self, e10: f64) -> f64 {
        let fc = sum(self.held - JUNCTION, e10);
        // R661 and R662 as one source; R660 at the base
        let (volts, ohms) = (SUPPLY * 150.0 / 189.0, 150e3 * 39e3 / 189e3);
        let all = ohms * (1.0 + 1.0 / PNP) + 100e3 / PNP;
        let over = volts - fc;
        for _ in 0..3 {
            let i = 1e-14 * (self.junction / VT).exp();
            // in the junction's volts while little flows, in the resistors' while much does
            self.junction += (over - self.junction - i * all) / (1.0 + i * all / VT);
            self.junction = self.junction.min(0.75);
        }
        1e-14 * (self.junction / VT).exp()
    }
    /// It has faded so far that not even an accent is heard; those come through for longer than the rest, because they are added before the gain's bend.
    pub fn silent(&self) -> bool {
        let after = self.held - JUNCTION;
        SUPPLY * 150.0 / 189.0 - sum(after, REST.max(0.68 * (after - 1.9))) < VT * (SILENT_A / 1e-14f64).ln()
    }
    /// The capacitor is so full that nothing is missing from the sound.
    pub fn full(&self) -> bool { self.held > FULL - 0.02 }
    /// Empty, as after a stop, or full.
    pub fn set(&mut self, full: bool) { self.held = if full { FULL } else { JUNCTION } }
    pub fn settle(&mut self) {
        self.accent.settle();
        self.set(true);
        (self.was, self.at, self.since) = (false, 0, self.settled);
        self.rest();
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.accent.missed() }
}
/// IC117B's volts from Q7's and Q10's emitters, and Q10's at rest.
fn sum(after: f64, e10: f64) -> f64 {
    let half = SUPPLY / 2.0;
    (half - 68e3 * ((e10 - half) / 120e3 + (after - half) / 470e3 + (VR103 - half) / 470e3)).clamp(0.1, 13.7)
}
const REST: f64 = 0.58;
/// 2SA1015-Y.
const PNP: f64 = 180.0;
