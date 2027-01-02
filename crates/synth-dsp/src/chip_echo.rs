//! Echo-Eh78: an echo from two delay chips in a row, with a compander round them and a chorus or vibrato that moves their clock, after the Electro-Harmonix Deluxe Memory Man of 1978
//! (EH-7850). `chip_echo/circuits.rs` has its amplifiers and `chip_echo/clock.rs` what moves the clock; the chips are `bucket` and `compander`. `notes/echo-eh78.md` has the sources,
//! and says what is assumed.
//!
//! It is one machine with one input, so a stereo sound goes in as the sum of its sides.
use crate::{
    bucket::{Buckets, Chip},
    circuit::Filter,
    compander::{Compressor, Expander},
    oversample::Doubled,
    taper::audio_taper,
};
use circuits::{BESIDE, Input, Jack, LOUDER, RAIL, SPREAD, SQUEEZE};
use clock::Slow;

mod circuits;
mod clock;

/// Volts at the jack for a full-scale host sample: a track with its tops at -12 dBFS then just lights the overload lamp with LEVEL at 0 dB.
pub const VOLTS: f32 = 2.0;
/// One of the two MN3005. Both stand in a row, each trimmed to give what it gets; they are one row of buckets here, which leave behind as much as both.
const ONE: Chip = Chip::MN3005;
const BOTH: Chip = Chip { stages: 2 * ONE.stages, gain: 1.0, spill: [2.0 * ONE.spill[0], 0.0], ..ONE };
/// Clock periods on the way through both.
const PERIODS: f64 = ONE.stages as f64;
/// Seconds of delay at either end of the knob.
pub const TIMES: [f64; 2] = [0.040, 0.520];
/// The time nearest to so many `seconds` that the knob has: that, or half or double it and so on, which still is in time. It reaches every length so.
pub fn in_time(seconds: f64) -> f64 {
    let mut time = seconds.clamp(1e-3, 1e3);
    while time > TIMES[1] { time /= 2.0 }
    while time < TIMES[0] { time *= 2.0 }
    time
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// LEVEL: times the sound that comes in, 0.22 to 10.
    pub level: f32,
    /// How far BLEND and FEEDBACK are turned.
    pub blend: f32,
    pub feedback: f32,
    /// DELAY in seconds; with the chorus on, that in the middle of its swing.
    pub time: f64,
    /// CHORUS/VIBRATO, and which of the two its switch has.
    pub depth: f32,
    pub vibrato: bool,
    /// The foot switch. Off, only the first amplifier's sound is heard; the echo goes on unheard.
    pub on: bool,
    /// A plug in each output: that sound left, and BLEND's right.
    pub split: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self { level: 1.0, blend: 0.5, feedback: 0.4, time: 0.35, depth: 0.0, vibrato: false, on: true, split: false }
    }
}

/// Samples of the machine's own rate from one look at what moves slowly to the next.
const KNOT: usize = 16;
/// Seconds that a knob takes to get where it is turned to, DELAY a little longer, and that a switch fades.
const KNOB_S: f64 = 8e-3;
const DELAY_S: f64 = 20e-3;
const FADE_S: f64 = 20e-3;
/// Volts below which nothing is heard any more, and for how many seconds that has to last until the machine rests: longer than a sound can be on its way.
const HUSH: f32 = 2e-6;
const PATIENCE_S: f64 = 0.7;
/// FEEDBACK's share of its resistance from which the echo may go on by itself.
const ONSET: f32 = 0.70;

/// The knobs as they are now, on their way to where they are turned.
#[derive(Clone, Copy)]
struct Now {
    level: f32,
    blend: f32,
    back: f32,
    ohms: f64,
    depth: f64,
}

pub struct ChipEcho {
    rate: f64,
    /// For a host at 44.1 or 48 kHz: the way up, and two ways down.
    doubled: Option<Box<[Doubled; 3]>>,
    settings: Settings,
    /// Nothing played yet, or not for a while: everything is at once where the settings want it.
    fresh: bool,
    resting: bool,
    quiet: usize,
    input: Input,
    /// Up once more for all that comes before the chips, where two amplifiers and the compressor cut a loud sound off. What goes into the chips has no treble left, so it needs no way
    /// down.
    sharp: Doubled,
    /// The volts at FEEDBACK's wiper a sample ago, what the 10 uF before BLEND holds, and what the expander and the compressor give in silence, which their offset makes.
    wiper: f32,
    held: f32,
    rest: [f32; 2],
    joined: Filter<2, 1>,
    squeezed: Filter<1, 1>,
    compressor: Compressor,
    before: Filter<1, 1>,
    chips: Buckets<1>,
    after: Filter<1, 1>,
    expander: Expander,
    back: Filter<1, 1>,
    last: Filter<1, 1>,
    jack: Jack,
    slow: Slow,
    now: Now,
    /// How much of BLEND's sound and of both jacks apart is heard.
    fades: [f32; 2],
    /// Seconds of the clock, and by how much more in the next sample.
    period: [f64; 2],
    at: usize,
    /// Volts after the compressor, as the lamp follows them.
    peak: f32,
    /// Volts after each stage, as the script's tables have them.
    #[cfg(test)]
    seen: [f32; 7],
}

impl ChipEcho {
    pub fn new(sample_rate: f32) -> Self {
        let twice = sample_rate < 80e3;
        let rate = sample_rate as f64 * if twice { 2.0 } else { 1.0 };
        let mut compressor = Compressor::new(&SQUEEZE, 2.0 * rate);
        compressor.rest();
        let rest = [Expander::new(&SPREAD, rate).process(0.0), compressor.clone().process(0.0)];
        Self {
            rate,
            doubled: twice.then(Default::default),
            settings: Settings::default(),
            fresh: true,
            resting: true,
            quiet: 0,
            input: Input::default(),
            sharp: Default::default(),
            wiper: 0.0,
            held: 0.0,
            rest,
            joined: circuits::joined(2.0 * rate),
            squeezed: circuits::squeezed(2.0 * rate),
            compressor,
            before: circuits::before(2.0 * rate),
            chips: Buckets::new(&BOTH, rate),
            after: circuits::after(rate),
            expander: Expander::new(&SPREAD, rate),
            back: circuits::back(rate),
            last: circuits::last(rate),
            jack: Jack::default(),
            slow: Slow::new(0.0),
            now: Now { level: 1.0, blend: 0.5, back: 0.0, ohms: 50e3, depth: 0.0 },
            fades: [1.0, 0.0],
            period: [50e-6, 0.0],
            at: 0,
            peak: 0.0,
            #[cfg(test)]
            seen: [0.0; 7],
        }
    }
    /// As a new one, without taking memory: it rests until a sound comes, wherever FEEDBACK stands. The knobs are at once where the next settings want them.
    pub fn clear(&mut self) {
        self.silence();
        self.slow = Slow::new(0.0);
        self.resting = true;
    }
    /// Forgets all sound; the slow oscillator goes on.
    fn silence(&mut self) {
        if let Some(d) = &mut self.doubled { d.iter_mut().for_each(Doubled::clear) }
        self.sharp.clear();
        (self.wiper, self.held) = (0.0, 0.0);
        self.input = Input::default();
        self.jack = Jack::default();
        self.joined.reset();
        for f in [&mut self.squeezed, &mut self.before, &mut self.after, &mut self.back, &mut self.last] { f.reset() }
        self.compressor.rest();
        self.expander.clear();
        self.chips.renew();
        (self.fresh, self.quiet, self.at, self.peak) = (true, 0, 0, 0.0);
    }
    fn goal(&self) -> Now {
        let s = &self.settings;
        let depth = s.depth.clamp(0.0, 1.0) as f64;
        Now {
            level: s.level.clamp(Input::GAINS[0], Input::GAINS[1]),
            blend: s.blend.clamp(0.0, 1.0),
            back: circuits::wiper(audio_taper(s.feedback)),
            ohms: clock::ohms(s.time.clamp(TIMES[0], TIMES[1]) / PERIODS, clock::middle(depth)),
            depth,
        }
    }
    fn begin(&mut self) {
        let s = self.settings;
        self.now = self.goal();
        self.fades = [s.on as u8 as f32, s.split as u8 as f32];
        self.slow.skip(self.now.depth, s.vibrato, 0.0);
        self.period = [clock::period(self.now.ohms, clock::middle(self.now.depth)), 0.0];
        self.fresh = false;
    }
    /// Once in sixteen samples: all that moves slowly.
    fn knot(&mut self) {
        let (goal, seconds) = (self.goal(), KNOT as f64 / self.rate);
        let ease = |x: f64, to: f64, s: f64, near: f64| if (x - to).abs() < near { to } else { x + (to - x) * (1.0 - (-seconds / s).exp()) };
        let n = &mut self.now;
        n.ohms = ease(n.ohms, goal.ohms, DELAY_S, 1.0);
        n.depth = ease(n.depth, goal.depth, KNOB_S, 1e-5);
        let volts = self.slow.next(n.depth, self.settings.vibrato, seconds);
        self.period[1] = (clock::period(n.ohms, volts) - self.period[0]) / KNOT as f64;
        self.peak *= 1.0 - (seconds / 0.1) as f32;
    }

    /// One sample of the machine's own rate: what the two jacks give, in volts, the same way up as what came in.
    #[inline]
    fn step(&mut self, volts: f32, goal: &Now, ease: f32, fade: f32) -> [f32; 2] {
        if self.at == 0 { self.knot() }
        self.at = (self.at + 1) % KNOT;
        let n = &mut self.now;
        n.level += (goal.level - n.level) * ease;
        n.blend += (goal.blend - n.blend) * ease;
        n.back += (goal.back - n.back) * ease;
        let (level, seconds) = (n.level, (0.5 / self.rate) as f32);
        // what comes out of the chips now went in long ago, so nothing here waits for itself
        self.period[0] += self.period[1];
        let [late] = self.chips.out(1.0 / self.period[0]);
        // the trimmers after both chips take back what the second gives more, so its gain is counted in `after`
        let [late] = self.after.process([ONE.gain * late]);
        let big = LOUDER * (self.expander.process(late) - self.rest[0]);
        let [top] = self.back.process([big]);
        let out = self.last.process([big])[0].clamp(-RAIL, RAIL);
        self.held += (out - self.held) * (1.0 / (circuits::TO_BLEND_S * self.rate)) as f32;
        let wet = out - self.held;

        let wiper = top * self.now.back;
        // nothing that comes back lies above 5 kHz, so a straight line will do between its samples
        let back = [0.5 * (self.wiper + wiper), wiper];
        self.wiper = wiper;
        let dry = self.sharp.up(volts).map(|x| self.input.next(x, level, seconds));
        let mut into = 0.0;
        for (dry, back) in dry.into_iter().zip(back) {
            let [up] = self.joined.process([dry, back]);
            let [x] = self.squeezed.process([up.clamp(-RAIL, RAIL)]);
            let small = self.compressor.process(BESIDE * x) - self.rest[1];
            [into] = self.before.process([small]);
            self.peak = self.peak.max(small.abs());
            #[cfg(test)]
            { (self.seen[1], self.seen[2]) = (x, small) }
        }
        let dry = self.sharp.down(dry);
        // the first chip, and the amplifier between both that turns the sound over; `put` has the second
        self.chips.put([-ONE.bend(into)]);

        #[cfg(test)]
        { self.seen = [dry, self.seen[1], self.seen[2], into, late, big, wet] }

        self.quiet = if volts.abs().max(dry.abs()).max(wet.abs()) > HUSH { 0 } else { self.quiet + 1 };
        for (x, on) in self.fades.iter_mut().zip([self.settings.on, self.settings.split]) { *x = (*x + if on { fade } else { -fade }).clamp(0.0, 1.0) }
        let [on, split] = self.fades;
        // off, the foot switch has the dry sound here in place of the wiper
        let blend = on * self.now.blend;
        let main = -self.jack.next(dry + blend * (wet - dry), blend, self.rate as f32);
        [main + split * (-dry - main), main]
    }

    pub fn process(&mut self, settings: &Settings, left: &mut [f32], right: &mut [f32]) {
        self.settings = *settings;
        let (goal, patience) = (self.goal(), (PATIENCE_S * self.rate) as usize);
        let (ease, fade) = ((1.0 - (-1.0 / (KNOB_S * self.rate)).exp()) as f32, (1.0 / (FADE_S * self.rate)) as f32);
        let seconds = if self.doubled.is_some() { 2.0 } else { 1.0 } / self.rate;
        // whether it rests is asked at every sample, as the host's blocks mustn't decide where the chips' clock starts
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let x = 0.5 * VOLTS * (*l + *r);
            if self.resting {
                if x.abs() <= HUSH {
                    self.slow.skip(goal.depth, settings.vibrato, seconds);
                    (*l, *r) = (0.0, 0.0);
                    continue;
                }
                self.resting = false;
            }
            if self.fresh { self.begin() }
            let y = match self.doubled.take() {
                Some(mut d) => {
                    let [a, b] = d[0].up(x).map(|x| self.step(x, &goal, ease, fade));
                    let y = [d[1].down([a[0], b[0]]), d[2].down([a[1], b[1]])];
                    self.doubled = Some(d);
                    y
                }
                None => self.step(x, &goal, ease, fade),
            };
            [*l, *r] = y.map(|y| y / VOLTS);
            if self.quiet > patience {
                self.silence();
                self.resting = true;
            }
        }
    }

    /// How many seconds the sound goes on after the input ends; none if it doesn't end by itself.
    pub fn tail_s(&self) -> Option<f32> {
        let s = &self.settings;
        let again = circuits::wiper(audio_taper(s.feedback)) / circuits::wiper(ONSET);
        if again > 0.97 { return None }
        // until it is 72 dB softer; what the amplifiers' capacitors still hold; and the slow oscillator makes it a little longer at times
        Some(1.5 + 1.1 * s.time.clamp(TIMES[0], TIMES[1]) as f32 * (1.0 + if again > 0.01 { -8.3 / again.ln() } else { 0.0 }))
    }
    /// How bright the overload lamp is, 0 to 1: it begins at 1.4 V from top to bottom behind the compressor and is full at 2.3. And the delay as the clock runs now, in seconds.
    pub fn reading(&self) -> [f32; 2] {
        [((self.peak - 0.7) / 0.45).clamp(0.0, 1.0), if self.fresh { self.settings.time as f32 } else { (PERIODS * self.period[0]) as f32 }]
    }
}

#[cfg(test)]
#[path = "chip_echo/tests.rs"]
mod tests;
