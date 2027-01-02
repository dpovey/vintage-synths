//! Mono-Ob74's sound: one module of two oscillators, two envelopes, an LFO, a filter and an amplifier, or four of them. The filter is solved from its
//! circuit (`synth_dsp::state_filter`); the rest are formulas in the circuit's own volts, each fitted to ngspice (`scripts/sem_circuit.py`).
//! notes/mono-ob74.md says how far each is from it.

mod parts;

use parts::{Amplifier, Envelope, Lfo, sent, taken, width};
pub use parts::{Contour, TOP, curve};
use synth_dsp::{
    Noise,
    around::{Coupling, Glide, Pace, Wander},
    highpass::HighPass,
    notes::{Allocator, NoteStack},
    oversample::Decimate2,
    smoothed,
    smoothed::Smoothed,
    state_filter::{StateFilter, Volts},
    unit::{Host, Hz, Octaves, Rate, Secs, Semis},
    vco::Vco,
};
use synth_plugin::Engine;

/// Where a modulation comes from: the LFO, the outside, or the envelope that belongs there.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Lfo,
    Ext,
    Env,
}
/// What is plugged into the EXT inputs of the modulations.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ext {
    Wheel,
    Velocity,
    Pressure,
    Two,
    Noise,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Keys {
    Newest,
    Lowest,
    Highest,
}

/// Everything the panel sets, in plain units. Amounts are 0..1, or -1..1 for a knob whose middle is off.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub freq: [Semis; 2],
    /// To the left the pitch, to the right the width.
    pub modulation: [f32; 2],
    pub from: [Source; 2],
    pub width: [f32; 2],
    pub sync: bool,
    pub env: [Contour; 2],
    pub lfo: Hz,
    pub restart: bool,
    pub cutoff: f32,
    pub resonance: f32,
    pub filter_mod: f32,
    pub filter_from: Source,
    /// Low-pass, notch in the middle, high-pass.
    pub mode: f32,
    pub band: bool,
    /// The mixer: saw to the left and pulse to the right for each oscillator, then noise and sub.
    pub level: [f32; 3],
    /// The amplifier stays open.
    pub open: bool,
    pub ext: Ext,
    pub follow: f32,
    pub glide: Secs,
    pub keys: Keys,
    /// The envelopes start again at every key.
    pub every: bool,
    pub bend: Semis,
    pub vibrato: f32,
    pub velocity: f32,
    pub tune: Semis,
    pub drift: f32,
    pub volume: f32,
    /// One, or as many modules as there are.
    pub many: bool,
}

smoothed! {
    /// What goes to where the panel and the wheels have it sample by sample. The places of the switches are shares of each source.
    struct Knobs {
        freq: [Semis; 2], pitch: [f32; 2], pwm: [f32; 2], width: [f32; 2], from: [[f32; 3]; 2], cutoff: f32, resonance: f32,
        filter: [f32; 3], mode: [f32; 3], level: [[f32; 2]; 3], follow: f32, bend: Semis, tune: Semis, vibrato: f32, volume: f32, wheel: f32,
        pressure: f32,
    }
}

impl Knobs {
    /// What the MODE knob makes of the filter's three outputs.
    #[inline]
    fn mixed(&self, v: Volts) -> f32 {
        self.mode[0] * v.low + self.mode[1] * v.high + self.mode[2] * v.band
    }
}

/// Volts at the outputs: a saw's peak, and a pulse's, about its middle.
const SAW: f32 = 4.86;
const PULSE: f32 = 4.315;
/// A full wheel, key or press at an EXT input, and what is plugged into the mixer's.
const HAND: f32 = 5.0;
const HISS: f32 = 3.0;
/// The amplifier's switch at ON: as much current as the envelope would give with these volts.
const ON: f32 = 10.35;
/// From the last op-amp to the plug-in's own level.
const OUT: f32 = 0.55;
const VOICES: usize = 4;
/// Octaves either way for a full wheel, when it is the wheel's own vibrato.
const VIBRATO: f32 = 0.12;
/// A module that isn't played makes no sound below these volts of its envelope.
const SHUT: f32 = 0.25;
/// How long its filter then rings on unheard, for the next note to find it so, before it is stopped and emptied.
const RING: Secs = Secs(1.0);

/// What all modules share during one sample.
struct Now<'a> {
    k: &'a Knobs,
    p: &'a Patch,
    env: [parts::Shares; 2],
    glide: f32,
    rate: Rate<Host>,
}

/// One module.
struct Module {
    osc: [Vco; 2],
    sub: Vco,
    wander: Wander<2>,
    noise: Noise,
    env: [Envelope; 2],
    lfo: Lfo,
    /// The second oscillator's last volts, for the EXT inputs.
    two: f32,
    mixed: HighPass,
    filter: StateFilter,
    amplifier: Amplifier,
    into: HighPass,
    /// Where the filter was last, and for how many more samples it rings.
    at: Hz,
    rings: u32,
    pitch: Glide,
    gate: bool,
    velocity: f32,
    /// It has been played since all was silent, so its amplifier may stay open.
    woken: bool,
    /// Whether it is heard: that it has ended is found out when it is time.
    busy: bool,
}

impl Module {
    fn new(sr: f32, n: usize) -> Self {
        Self {
            osc: Self::oscillators(n),
            sub: Self::oscillators(n)[0].clone(),
            wander: Wander::default(),
            noise: Self::noise(n),
            env: Default::default(),
            lfo: Lfo::default(),
            two: 0.0,
            mixed: HighPass::default(),
            filter: StateFilter::new(2.0 * sr),
            amplifier: Amplifier::new(),
            into: HighPass::default(),
            at: Hz(1000.0),
            rings: 0,
            pitch: Glide::default(),
            gate: false,
            velocity: 0.0,
            woken: false,
            busy: false,
        }
    }
    fn oscillators(n: usize) -> [Vco; 2] {
        [0.13, 0.57].map(|x| Vco::at_phase((x + 0.31 * n as f32).fract()))
    }
    fn noise(n: usize) -> Noise {
        Noise::new(0x2f6e_2b1d ^ (n as u32).wrapping_mul(0x9e37_79b9))
    }
    /// As it was new, without taking memory.
    fn reset(&mut self, n: usize) {
        self.osc = Self::oscillators(n);
        self.sub = self.osc[0].clone();
        (self.wander, self.noise) = (Wander::default(), Self::noise(n));
        (self.env, self.lfo, self.two) = (Default::default(), Lfo::default(), 0.0);
        (self.pitch, self.gate, self.velocity, self.woken, self.busy) = (Glide::default(), false, 0.0, false, false);
        self.empty();
    }
    /// The filter and the capacitors either side of it, as new.
    fn empty(&mut self) {
        self.filter.reset();
        (self.mixed, self.into, self.rings) = (HighPass::default(), HighPass::default(), 0);
    }
    /// `again`: the envelopes start over although a key is held.
    fn play(&mut self, note: u8, velocity: f32, again: bool, p: &Patch) {
        self.pitch.to(note);
        if again || !self.gate {
            self.velocity = velocity;
            self.env.iter_mut().for_each(Envelope::trigger);
            if p.restart { self.lfo.restart() }
        }
        (self.gate, self.woken) = (true, true);
    }
    fn let_go(&mut self) {
        self.gate = false;
        self.env.iter_mut().for_each(Envelope::release);
    }
    fn quiet(&self, p: &Patch) -> bool {
        !self.gate && self.env[0].volts() < SHUT && !(p.open && self.woken)
    }

    /// A sample in which it isn't heard: only what goes on by itself.
    #[inline]
    fn rest(&mut self, now: &Now) {
        for (e, s) in self.env.iter_mut().zip(&now.env) { e.next(s); }
        self.lfo.next(now.p.lfo, now.rate);
        self.pitch.next(now.glide);
        if self.rings == 0 { return }
        self.rings -= 1;
        if self.rings == 0 { return self.empty() }
        now.rate.twice(|fast, _| {
            let x = self.mixed.process(0.0, 4.8, fast.hz());
            let v = self.filter.next(x, self.at.0, now.k.resonance);
            self.into.process(now.k.mixed(v), 10.6, fast.hz())
        });
    }
    /// Both halves of a sample, in volts at the amplifier's output.
    #[inline]
    fn next(&mut self, now: &Now) -> synth_dsp::unit::Pair {
        let (k, p, rate) = (now.k, now.p, now.rate);
        let env = [self.env[0].next(&now.env[0]), self.env[1].next(&now.env[1])];
        let lfo = self.lfo.next(p.lfo, rate);
        let note = self.pitch.next(now.glide) + k.tune + k.bend;
        let hiss = [self.noise.next(), self.noise.next()].map(|x| HISS * x);
        let hand = match p.ext {
            Ext::Wheel => HAND * k.wheel,
            Ext::Velocity => HAND * self.velocity,
            Ext::Pressure => HAND * k.pressure,
            Ext::Two | Ext::Noise => 0.0,
        };
        let drift = self.wander.0.map(|w| Semis(0.05) * p.drift * w);
        let vibrato = Octaves(VIBRATO / parts::LFO * k.vibrato * k.wheel * lfo);
        // both oscillators' frequencies and widths and the filter's frequency, for the volts at the EXT inputs
        let set = |ext: f32| {
            let of = |share: &[f32; 3], e: f32| share[0] * lfo + share[1] * ext + share[2] * e;
            let osc = |i: usize| {
                let m = of(&k.from[i], env[i]);
                let hz = (note + k.freq[i] + drift[i]).hz().up(Octaves(k.pitch[i] * m) + vibrato);
                (hz, width(k.width[i], k.pwm[i] * m, hz))
            };
            let at = k.cutoff + k.follow * (note.0 - 60.0) / 12.0 + of(&k.filter, env[1]);
            (osc(0), osc(1), curve(at))
        };
        let steady = set(hand);
        let volts = if p.open && self.woken { ON } else { env[0] };
        let gain = self.amplifier.gain(volts);
        self.rings = (RING.0 * rate.hz()) as u32;
        // the input's capacitors: 0.15 uF into 220 k and into 100 k
        rate.twice(|fast, half| {
            let (one, two, cutoff) = match p.ext {
                Ext::Two => set(self.two),
                Ext::Noise => set(hiss[half]),
                _ => steady,
            };
            let a = self.osc[0].run(one.0 / fast, one.1.0, None);
            let b = self.osc[1].run(two.0 / fast, two.1.0, a.wrap.filter(|_| p.sync));
            let sub = self.sub.run(0.5 * one.0 / fast, 0.5, None);
            self.two = SAW * b.saw;
            let mix = k.level[0][0] * SAW * a.saw + k.level[0][1] * PULSE * one.1.1 * a.pulse
                + k.level[1][0] * SAW * b.saw + k.level[1][1] * PULSE * two.1.1 * b.pulse
                + k.level[2][0] * hiss[half] + k.level[2][1] * PULSE * sub.pulse
                + Noise::TRACE * hiss[half];
            let x = self.mixed.process(mix, 4.8, fast.hz());
            let v = self.filter.next(x, cutoff.0, k.resonance);
            self.at = cutoff;
            gain * Amplifier::bent(self.into.process(k.mixed(v), 10.6, fast.hz()))
        })
    }
}

pub struct Voice {
    rate: Rate<Host>,
    modules: Vec<Module>,
    notes: NoteStack,
    keys: Keys,
    shared: Allocator,
    many: bool,
    /// A change of KEY PRIORITY and a reset keep the pedal where the foot has it.
    pedal: bool,
    dec: Decimate2,
    coupling: Coupling,
    knobs: Smoothed<Knobs>,
    bend: f32,
    wheel: f32,
    pressure: f32,
    pace: Pace,
}

impl Voice {
    fn follow(&mut self, again: bool, p: &Patch) {
        match self.notes.current() {
            None => self.modules[0].let_go(),
            Some(h) => self.modules[0].play(h.note, h.velocity, again, p),
        }
    }
    /// The keys go to one module or to all; what was held is let go when that changes.
    fn arrange(&mut self, p: &Patch) {
        if p.many != self.many {
            self.many = p.many;
            self.let_go();
        }
        if p.keys != self.keys {
            self.keys = p.keys;
            self.notes = stack(p.keys);
            self.notes.pedal(self.pedal);
            if !self.many { self.modules[0].let_go() }
        }
    }
    fn let_go(&mut self) {
        self.notes.clear();
        self.shared.clear();
        for m in &mut self.modules {
            m.let_go();
            m.woken = false;
        }
    }
    fn free(&mut self, gone: u32) {
        for (i, m) in self.modules.iter_mut().enumerate() { if gone >> i & 1 == 1 { m.let_go() } }
    }
    /// What the filters did not solve.
    #[cfg(test)]
    fn missed(&self) -> usize {
        self.modules.iter().map(|m| m.filter.missed()).sum()
    }
}
fn stack(keys: Keys) -> NoteStack {
    match keys {
        Keys::Newest => NoteStack::default(),
        Keys::Lowest => NoteStack::lowest_first(),
        Keys::Highest => NoteStack::highest_first(),
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            pace: Pace::default(),
            rate: Rate::host(sr),
            modules: (0..VOICES).map(|i| Module::new(sr, i)).collect(),
            notes: stack(Keys::Newest),
            keys: Keys::Newest,
            shared: Allocator::new(VOICES),
            many: false,
            pedal: false,
            dec: Decimate2::default(),
            coupling: Coupling::default(),
            knobs: Smoothed::new(sr),
            bend: 0.0,
            wheel: 0.0,
            pressure: 0.0,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.arrange(p);
        if self.many {
            let i = self.shared.on(note);
            self.modules[i].play(note, velocity, true, p);
        } else {
            // a note the pedal holds is no key: the next one starts the envelopes
            let first = !self.notes.key_down();
            self.notes.on(note, velocity);
            self.follow(first || p.every, p);
        }
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.arrange(p);
        if self.many {
            let gone = self.shared.off(note);
            self.free(gone);
        } else {
            self.notes.off(note);
            self.follow(false, p);
        }
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.arrange(p);
        self.pedal = on;
        let gone = self.shared.pedal(on);
        self.notes.pedal(on);
        if self.many { self.free(gone) } else { self.follow(false, p) }
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn express(&mut self, by: synth_plugin::Expression, v: f32) {
        if by == synth_plugin::Expression::Pressure { self.pressure = v }
    }
    fn all_off(&mut self) {
        self.let_go();
    }
    fn reset(&mut self) {
        self.pace = Pace::default();
        self.notes.clear();
        self.shared.clear();
        for (i, m) in self.modules.iter_mut().enumerate() { m.reset(i) }
        (self.dec, self.coupling, self.knobs) = (Decimate2::default(), Coupling::default(), Smoothed::new(self.rate.hz()));
    }
    fn sounding(&self) -> u128 {
        self.modules.iter().filter(|m| m.gate).fold(0, |all, m| all | 1 << m.pitch.key())
    }
    fn silent(&self) -> bool {
        self.modules.iter().all(|m| !m.gate && !m.woken && m.env[0].volts() < SHUT && m.rings == 0)
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(out.len()) { self.stretch(p, t.due, &mut out[t.at()], &mut right[t.at()]) }
    }
}

impl Voice {
    fn stretch(&mut self, p: &Patch, due: bool, out: &mut [f32], right: &mut [f32]) {
        self.arrange(p);
        let rate = self.rate;
        let on = |b: bool| b as u8 as f32;
        let one_of = |f: Source| [on(f == Source::Lfo), on(f == Source::Ext), on(f == Source::Env)];
        // a knob whose middle is off: what it lets through on either side
        let sides = |v: f32| [taken((-v).max(0.0)), taken(v.max(0.0))];
        let goal = Knobs {
            freq: p.freq,
            pitch: p.modulation.map(|m| sent((-m).max(0.0), 1e6) * parts::PITCH),
            pwm: p.modulation.map(|m| sent(m.max(0.0), 47e3) * parts::WIDTH),
            width: p.width,
            from: p.from.map(one_of),
            cutoff: parts::TOP - 10.0 * (1.0 - p.cutoff),
            resonance: p.resonance,
            filter: one_of(p.filter_from).map(|s| s * p.filter_mod.signum() * parts::filter_depth(p.filter_mod.abs(), p.filter_from == Source::Lfo)),
            mode: if p.band { [0.0, 0.0, 1.0] } else { [1.0 - p.mode, p.mode, 0.0] },
            level: p.level.map(sides),
            follow: p.follow,
            bend: self.bend * p.bend,
            tune: p.tune,
            vibrato: p.vibrato,
            volume: p.volume,
            wheel: self.wheel,
            pressure: self.pressure,
        };
        let env = p.env.map(|e| e.shares(rate));
        let glide = Glide::share(p.glide, 4.0, rate);
        if due { for m in &mut self.modules { m.wander.step(rate.length(Pace::EVERY), &mut m.noise) } }
        let playing = if self.many { VOICES } else { 1 };
        // the first module goes on after a change to one, the others until they have died away
        for (i, m) in self.modules.iter_mut().enumerate() {
            if due {
                if !p.open && !m.gate && m.env[0].volts() < SHUT { m.woken = false }
                m.busy = !m.quiet(p) && (i < playing || m.env[0].volts() >= SHUT);
            }
            m.busy |= m.gate && i < playing;
        }
        for o in out.iter_mut() {
            let k = self.knobs.next(&goal);
            let now = Now { k: &k, p, env, glide, rate };
            let mut sum = synth_dsp::unit::Pair::default();
            for m in &mut self.modules {
                if m.busy { sum += m.next(&now) * (1.0 + p.velocity * (m.velocity - 1.0)) } else { m.rest(&now) }
            }
            *o = OUT * k.volume * k.volume * self.coupling.next(self.dec.halve(sum), rate);
        }
        right.copy_from_slice(out);
    }
}

#[cfg(test)]
mod tests;
