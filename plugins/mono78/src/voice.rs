//! Mono-78's sound: two oscillators, a high-pass and a low-pass that both oscillate, two envelopes, a modulation generator, and a
//! patch panel with a sample-and-hold, a modulation amplifier and noise. Every jack carries the volts printed on the original's
//! panel. An outside sound comes in at SIGNAL IN, and can play all of it. notes/findings.md says which ranges are sourced and which are only plausible; notes/cables.md how the jacks work.

use synth_dsp::{
    Noise, Pink, Smooth, overload,
    env::{Adsr, Ar, Delay, Env, Hold},
    external::{External, Jacks, Knobs, Set},
    lfo::Skewed,
    notes::NoteStack,
    oversample::Decimate2,
    ring::ring,
    sallen_key::SallenKey,
    sample_hold::SampleHold,
    vco::Vco,
};
use synth_plugin::{BLOCK, Engine, Plugged, READINGS};

synth_plugin::jacks!(
    out mg_tri "MG triangle", out mg_rect "MG rectangle", out eg1 "EG 1", out eg1_rev "EG 1 reversed", out eg2_rev "EG 2 reversed",
    out kbd_cv "Keyboard CV", out kbd_trig "Keyboard trigger", out sh "S & H", out vca "Modulation VCA", out pink "Pink noise",
    out white "White noise", out wheel "Control wheel", out button "Momentary switch", out signal "Signal out",
    input total "Total modulation in", input freq "Frequency in", input ext "External signal in", input hp_freq "High-pass cutoff in",
    input lp_freq "Low-pass cutoff in", input gain "Initial gain in", input vco2_cv "VCO 2 CV in", input vco_cv "VCO 1+2 CV in",
    input clock "S & H clock in", input eg1_trig "EG 1 trigger in", input trig "Trigger in", input sh_in "S & H in",
    input vca_in "Modulation VCA in", input control "Modulation VCA control in",
    // the external signal processor
    input esp_in "Signal in", out esp_amp "Amplifier out", out esp_filter "Band-pass out", out esp_cv "Pitch CV out",
    out esp_env "Envelope out", out esp_trig "Trigger out",
);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave1 {
    Triangle,
    Saw,
    Pulse,
    Noise,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave2 {
    Saw,
    Square,
    Narrow,
    Ring,
}

/// Everything the panel sets, in plain units. Unlabelled amounts are a knob's travel, 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub wave1: Wave1,
    pub width: f32,
    /// Octaves from 8'.
    pub octave: [f32; 2],
    pub wave2: Wave2,
    /// Semitones.
    pub pitch2: f32,
    pub portamento: f32,
    /// Semitones.
    pub tune: f32,
    pub level: [f32; 2],
    /// Into the pitch: from TOTAL and from FREQ.
    pub fm: [f32; 2],
    pub high: FilterKnobs,
    pub low: FilterKnobs,
    pub lean: f32,
    pub mg_hz: f32,
    pub eg1: [f32; 3],
    pub hold_s: f32,
    pub eg2: Adsr,
    pub volume: f32,
    /// The later filter circuit.
    pub late: bool,
    pub button: bool,
    pub external: Knobs,
}
#[derive(Clone, Copy, Debug)]
pub struct FilterKnobs {
    pub cutoff: f32,
    pub peak: f32,
    /// From TOTAL, and from the filter's own cutoff jack.
    pub modulation: [f32; 2],
}

/// The top key: 8 V at the keyboard's output, and this many hertz from an oscillator at 8'.
const TOP_KEY: f32 = 84.0;
const TOP_HZ: f32 = 1046.502;
/// Most the keyboard gives. Keys beyond the original's 37 go on past its 8 V.
const CV_MOST: f32 = 64.0;
/// A trigger input is on below this, a clock input above it.
const GROUND: f32 = 1.0;
/// Octaves for each volt that reaches a filter, and an oscillator.
const CUTOFF_PER_VOLT: f32 = 2.0;
/// Volts at the mixer that make one oscillator's full level.
const UNIT: f32 = 1.25;
/// Oscillators at full level that together reach the diodes: of the early filter, and of the late one.
const LIMIT: [f32; 2] = [2.4, 1.9];
/// Hiss of each filter, against its diodes' limit. It also starts the oscillation.
const HISS: [f32; 2] = [3e-4, 1e-4];
/// The early filter oscillates a little below its cutoff; the service manual tunes it as it oscillates.
const TRIM: [f32; 2] = [1.04, 1.0];
/// The narrow pulse of oscillator 2, measured.
const NARROW: f32 = 0.07;
/// The pulse and the ring modulator against the saw.
const PULSE: f32 = 0.66;
const RING: f32 = 0.55;
/// Time constant of the portamento at 10.
const GLIDE_S: f32 = 0.44;
/// Going down, the portamento is no faster than from this many volts above the key, measured: it falls evenly, then settles.
const FALL: f32 = 1.9;
/// Semitones the pitch wheel bends while no cable is in its jack, and the vibrato the mod wheel adds.
const BEND: f32 = 2.0;
const VIBRATO: f32 = 1.0;
const LOUDNESS: f32 = 0.5;
/// Where the amplifier clips, in oscillators at full level. Ours: a feedback loop would otherwise come out at 12 dB over full scale.
const CEILING: f32 = 4.0;
/// Of a track, what counts as sound, and how long after its end the sound may stop.
const FAINT: f32 = 1e-4;
const REST_S: f32 = 0.5;
const OPEN_S: f32 = 0.02;

/// Octaves from 500 Hz for a cutoff knob: 50 Hz at 0, 500 Hz in the middle, 15 kHz at 10.
fn cutoff_octaves(knob: f32) -> f32 {
    let u = 2.0 * knob - 1.0;
    4.114 * u + 0.793 * u * u
}
/// Feedback, against its most, for a peak knob: the potentiometers' curves as measured by Stinchcombe.
fn peak(knob: f32, late: bool) -> f32 {
    let points: [(f32, f32); 5] = if late { [(0.0, 0.0), (0.25, 0.37), (0.5, 0.62), (0.75, 0.82), (1.0, 1.0)] }
        else { [(0.0, 0.0), (0.1, 0.36), (0.25, 0.60), (0.5, 0.77), (1.0, 1.0)] };
    let i = points.iter().position(|p| knob <= p.0).unwrap_or(4).max(1);
    let ((x0, y0), (x1, y1)) = (points[i - 1], points[i]);
    y0 + (y1 - y0) * ((knob - x0) / (x1 - x0)).clamp(0.0, 1.0)
}
/// Volts at the keyboard's output for a MIDI note.
fn key_volts(note: u8) -> f32 {
    (8.0 * ((note as f32 - TOP_KEY) / 12.0).exp2()).min(CV_MOST)
}
/// The triangle as measured: its upper tip is rounded off, and it has a trace of the saw.
#[inline]
fn blunt(tri: f32, saw: f32) -> f32 {
    let over = tri - 0.78;
    1.06 * (tri - 0.5 * (over + (over * over + 0.02).sqrt())) + 0.06 * saw
}
/// What a modulation knob lets through: an audio-taper potentiometer.
fn taper(knob: f32) -> f32 {
    knob * knob
}

/// The two filters in one circuit.
#[derive(Clone)]
struct Pair {
    high: SallenKey,
    low: SallenKey,
}

pub struct Voice {
    sr: f32,
    vco: [Vco; 2],
    noise: Noise,
    pink: Pink,
    mg: Skewed,
    sh: SampleHold,
    delay: Delay,
    eg1: Ar,
    hold: Hold,
    eg2: Env,
    /// EG 2's trigger was on in the last step.
    was_on: bool,
    /// Early, late.
    filters: [Pair; 2],
    /// Which one plays, and how far the change to the other one has faded it: 1 is not at all.
    late: bool,
    fade: f32,
    dec: Decimate2,
    notes: NoteStack,
    /// Of the keyboard, in volts: now, and where it glides to. A slow glide's last steps are too small for f32.
    key: f64,
    target: f32,
    /// The MIDI note of `target`.
    note: u8,
    /// Not played yet, so there is nothing to glide from.
    fresh: bool,
    gate: bool,
    /// Steps for which the keyboard's trigger lets go, so that a new key pressed as the last one is let go of is heard as one.
    gap: u32,
    /// A key has been played since the start or the last "all off". Until then no cable can make a sound.
    awake: bool,
    bend: f32,
    wheel: f32,
    plugged: Plugged,
    /// What each output carries, in volts.
    volts: [f32; JACKS.len()],
    external: External,
    /// It processes a track, whose sound this is, at one volt for full scale. Then no keys come from the host.
    insert: bool,
    track: [f32; BLOCK],
    /// Its last sample.
    was: f32,
    quiet_s: f32,
    /// A key of the panel gives the pitch, not the track: from when it is pressed until its note has died away or the track starts another.
    keyed: bool,
    /// How far the insert's amplifier has opened after `awake`, so that a drone doesn't end with a click.
    open: f32,
    /// The external signal processor was in use in the last block.
    listened: bool,
    smooth: Smooth<20>,
    dc: (f32, f32),
}

/// The smoothed knobs of one sample.
struct Now {
    width: f32,
    pitch: [f32; 2],
    level: [f32; 2],
    fm: [f32; 2],
    /// High-pass, low-pass: cutoff, feedback, modulation.
    filter: [(f32, f32, [f32; 2]); 2],
    lean: f32,
    volume: f32,
    sustain: f32,
    /// Octaves from the wheels: a bend, and vibrato for each volt.
    bend: f32,
    vibrato: f32,
}

impl Voice {
    fn follow(&mut self) {
        match self.notes.current() {
            None => self.gate = false,
            Some(h) => {
                (self.note, self.target) = (h.note, key_volts(h.note));
                if std::mem::take(&mut self.fresh) { self.key = self.target as f64 }
                if !self.gate { self.gap = 2 }
                self.gate = true;
            }
        }
    }
    /// What reaches an input: its cable's volts, or what is connected inside. A source that comes later in `step` is one step old.
    #[inline]
    fn at(&self, jack: J, inside: f32) -> f32 {
        self.plugged.source(jack as usize).map_or(inside, |o| self.volts[o])
    }
    #[inline]
    fn put(&mut self, jack: J, volts: f32) {
        self.volts[jack as usize] = if volts.is_finite() { volts.clamp(-5.0, 5.0) } else { 0.0 };
    }
    fn uses(&self, output: J) -> bool {
        (0..JACKS.len()).any(|i| self.plugged.source(i) == Some(output as usize))
    }
    /// A cable may be holding the amplifier open.
    fn held_open(&self) -> bool {
        self.awake && [J::trig, J::gain].iter().any(|j| self.plugged.source(*j as usize).is_some())
    }

    fn show(&mut self, j: Jacks) {
        for (jack, v) in [(J::esp_amp, j.amp), (J::esp_filter, j.filter), (J::esp_cv, j.pitch), (J::esp_env, j.envelope), (J::esp_trig, j.trigger)] {
            self.volts[jack as usize] = v;
        }
    }

    /// One step at twice the host's rate: the modules in a fixed order. `outside` is what the external signal processor hears without a
    /// cable, and its knobs, if anything can reach it. Returns the signal after the amplifier.
    #[inline]
    fn step(&mut self, p: &Patch, k: &Now, outside: Option<(f32, &Set)>, sr: f32) -> f32 {
        if let Some((sound, set)) = outside {
            let jacks = self.external.next(self.at(J::esp_in, sound), set);
            self.show(jacks);
        }
        // the keyboard, the wheel, the switch and the noise. On a track, which has no keys, the outside sound takes the keyboard's place
        // until one is pressed on the panel
        let key_down = self.gate && self.gap == 0;
        self.gap = self.gap.saturating_sub(1);
        self.keyed = self.gate || self.keyed && self.eg2.active() && !self.external.on();
        self.volts[J::kbd_cv as usize] = if self.insert && !self.keyed { self.volts[J::esp_cv as usize] }
            else { self.key as f32 };
        let down = key_down || self.insert && !self.gate && self.external.on();
        self.put(J::kbd_trig, if down { 0.0 } else { 5.0 });
        self.put(J::wheel, 5.0 * self.bend);
        self.put(J::button, if p.button { 0.0 } else { 5.0 });
        let white = self.noise.next();
        self.put(J::white, 2.5 * white);
        let pink = self.pink.next(white);
        self.put(J::pink, 2.2 * pink);

        let (tri, high) = self.mg.next(p.mg_hz, k.lean, sr);
        self.put(J::mg_tri, 2.5 * tri);
        self.put(J::mg_rect, if high { 5.0 } else { 0.0 });

        // follows its input while the clock is high, and holds while it is at ground
        let held = self.sh.next(self.at(J::sh_in, 0.0), self.at(J::clock, 0.0) >= GROUND, 0.0, sr);
        self.put(J::sh, held);

        let trig = self.at(J::trig, self.volts[J::kbd_trig as usize]);
        let on2 = self.awake && trig < GROUND;
        let on1 = self.awake && self.at(J::eg1_trig, trig) < GROUND;
        let e1 = {
            let gate = self.delay.next(on1, p.eg1[0], sr);
            self.eg1.next(gate, p.eg1[1], p.eg1[2], sr)
        };
        self.put(J::eg1, 5.0 * e1);
        self.put(J::eg1_rev, 5.0 - 5.0 * e1);
        if on2 && !self.was_on { self.eg2.trigger() }
        self.was_on = on2;
        if !self.hold.next(on2, p.hold_s, sr) { self.eg2.release() }
        let e2 = self.eg2.next(&p.eg2, sr);
        self.put(J::eg2_rev, 5.0 * (k.sustain - e2));

        let control = self.at(J::control, 5.0 * e1).clamp(0.0, 5.0) / 5.0;
        self.put(J::vca, self.at(J::vca_in, 0.0) * control);

        // the oscillators: volts of the keyboard are hertz, volts of modulation octaves
        let total = self.at(J::total, self.volts[J::mg_tri as usize]);
        let freq = self.at(J::freq, 5.0 * (e1 - 1.0));
        let bent = (total * (k.fm[0] + k.vibrato) + freq * k.fm[1] + k.bend).clamp(-10.0, 10.0).exp2();
        let cv = self.at(J::vco_cv, self.volts[J::kbd_cv as usize]);
        let cv = [cv, self.at(J::vco2_cv, cv)];
        let step = |i: usize| cv[i].max(0.0) / 8.0 * TOP_HZ * k.pitch[i] * bent / sr;
        let one = self.vco[0].next(step(0), k.width, None);
        let width2 = if p.wave2 == Wave2::Narrow { NARROW } else { 0.5 };
        let two = self.vco[1].next(step(1), width2, None);
        // the pulse gets so narrow that it goes away
        let there = (k.width / 0.02).min(1.0);
        let one_out = match p.wave1 {
            Wave1::Triangle => blunt(one.tri, one.saw),
            Wave1::Saw => one.saw,
            Wave1::Pulse => PULSE * there * one.pulse,
            Wave1::Noise => white,
        };
        let two_out = match p.wave2 {
            Wave2::Saw => two.saw,
            Wave2::Square | Wave2::Narrow => PULSE * two.pulse,
            // both pulses with their means left in, as the gates get them
            Wave2::Ring => RING * ring(there * (one.pulse + 2.0 * k.width.max(0.02) - 1.0) - (1.0 - there), two.pulse),
        };
        let mix = one_out * k.level[0] + two_out * k.level[1] + self.at(J::ext, 0.0) / UNIT;

        // the filters
        let i = self.late as usize;
        let steady = 5.0 * (e2 - k.sustain);
        let hz = |v: &Self, (knob, _, m): (f32, f32, [f32; 2]), jack: J| {
            let volts = total * m[0] + v.at(jack, steady) * m[1];
            500.0 * TRIM[i] * (cutoff_octaves(knob) + CUTOFF_PER_VOLT * volts).clamp(-6.0, 5.6).exp2()
        };
        let cut = [hz(self, k.filter[0], J::hp_freq), hz(self, k.filter[1], J::lp_freq)];
        let hiss = [self.noise.next(), self.noise.next()].map(|n| HISS[i] * n);
        let f = &mut self.filters[i];
        let x = f.high.high(mix / LIMIT[i] + hiss[0], cut[0], k.filter[0].1, sr);
        let x = f.low.low(x + hiss[1], cut[1], k.filter[1].1, sr) * LIMIT[i] * self.fade;

        self.open = if self.insert { (self.open + if self.awake { 1.0 } else { -1.0 } / (OPEN_S * sr)).clamp(0.0, 1.0) } else { self.awake as u8 as f32 };
        let gain = self.open * self.at(J::gain, 0.0).max(0.0) / 5.0;
        let y = CEILING * overload(x / CEILING * (e2 + gain).min(1.0));
        self.put(J::signal, UNIT * y * k.volume);
        y
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        let mut new = Self {
            sr,
            vco: [0.13, 0.57].map(Vco::at_phase),
            noise: Noise::new(0x2f6e_2b1d),
            pink: Pink::default(),
            mg: Skewed::default(),
            sh: SampleHold::default(),
            delay: Delay::default(),
            eg1: Ar::default(),
            hold: Hold::default(),
            eg2: Env::default(),
            was_on: false,
            filters: [SallenKey::early, SallenKey::late].map(|f| Pair { high: f(), low: f() }),
            late: false,
            fade: 1.0,
            dec: Decimate2::default(),
            notes: NoteStack::highest_first(),
            key: key_volts(60) as f64,
            target: key_volts(60),
            note: 60,
            fresh: true,
            gate: false,
            gap: 0,
            awake: false,
            bend: 0.0,
            wheel: 0.0,
            plugged: Plugged::default(),
            volts: [0.0; JACKS.len()],
            external: External::new(2.0 * sr),
            insert: false,
            track: [0.0; BLOCK],
            was: 0.0,
            quiet_s: 0.0,
            keyed: false,
            open: 0.0,
            listened: false,
            smooth: Smooth::new(sr),
            dc: (0.0, 0.0),
        };
        new.show(Jacks::REST);
        new
    }

    // the original's keys have no velocity
    fn note_on(&mut self, note: u8, velocity: f32, _: &Patch) {
        // a note the pedal holds is no key: the next one starts the envelopes
        self.gate &= self.notes.key_down();
        self.notes.on(note, velocity);
        self.awake = true;
        self.follow();
    }
    fn note_off(&mut self, note: u8, _: &Patch) {
        self.notes.off(note);
        self.follow();
    }
    fn pedal(&mut self, on: bool, _: &Patch) {
        self.notes.pedal(on);
        self.follow();
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.notes.clear();
        self.follow();
        self.hold.cut();
        self.awake = false;
    }
    fn reset(&mut self) {
        self.all_off();
        self.external.reset();
        self.show(Jacks::REST);
        (self.track, self.was, self.quiet_s, self.keyed, self.open) = ([0.0; BLOCK], 0.0, 0.0, false, 0.0);
    }
    /// The host only calls this for the plug-in that goes on a track. Sound wakes it, as a key does the other one.
    fn hear(&mut self, main: &[f32], _: &[f32]) {
        self.insert = true;
        for (t, x) in self.track.iter_mut().zip(main) { *t = if x.is_finite() { x.clamp(-14.0, 14.0) } else { 0.0 } }
        let loud = main.iter().any(|x| x.abs() > FAINT);
        self.awake |= loud;
        self.quiet_s = if loud { 0.0 } else { self.quiet_s + main.len() as f32 / self.sr };
        // no cable keeps it going once the track has ended
        if self.quiet_s > REST_S && !self.gate && !self.keyed { self.awake = false }
    }
    fn cables(&mut self, c: &Plugged) {
        // a patch, or a plug, must not start a drone by itself: that takes a key
        let opened = |j: J| { let now = c.source(j as usize); now.is_some() && now != self.plugged.source(j as usize) };
        if !self.gate && (opened(J::trig) || opened(J::gain)) { self.awake = false }
        self.plugged = *c;
    }
    fn readings(&self) -> [f32; READINGS] {
        // the modulation generator's lamp and the trigger's, then the external signal processor's two
        [self.volts[J::mg_rect as usize] > GROUND, self.was_on, self.external.peak(), self.external.on()].map(|on| on as u8 as f32)
    }
    fn sounding(&self) -> u128 {
        if self.gate { return 1 << self.note }
        // the key nearest to what the track plays
        let hz = self.volts[J::kbd_cv as usize];
        if self.insert && self.was_on && hz > 0.0 { 1 << (TOP_KEY + 12.0 * (hz / 8.0).log2()).round().clamp(0.0, 127.0) as u8 } else { 0 }
    }
    fn silent(&self) -> bool {
        !self.eg2.active() && !self.gate && !self.held_open() && (!self.insert || self.quiet_s > REST_S && self.open <= 0.0)
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        let sr = self.sr;
        let semis = |s: f32| (s / 12.0).exp2();
        // a cable in the wheel's jack takes the wheel away from the pitch
        let bend = if self.uses(J::wheel) { 0.0 } else { self.bend * BEND / 12.0 };
        let goal = [
            // the width: half at 0, nothing at 10
            0.5 * (1.0 - p.width), semis(p.tune) * p.octave[0].exp2(), semis(p.tune + p.pitch2) * p.octave[1].exp2(),
            taper(p.level[0]), taper(p.level[1]), taper(p.fm[0]), taper(p.fm[1]),
            p.high.cutoff, peak(p.high.peak, self.late), taper(p.high.modulation[0]), taper(p.high.modulation[1]),
            p.low.cutoff, peak(p.low.peak, self.late), taper(p.low.modulation[0]), taper(p.low.modulation[1]),
            p.lean, taper(p.volume), bend, self.wheel * self.wheel * VIBRATO / 12.0 / 2.5, p.eg2.sustain,
        ];
        let glide = p.portamento * p.portamento * GLIDE_S;
        let glide = if glide * sr < 1.0 { 1.0 } else { 1.0 - (-1.0 / (glide * sr)).exp() };
        let fade = 1.0 / (0.003 * sr);

        let listens = self.insert || self.plugged.source(J::esp_in as usize).is_some();
        let set = self.external.set(&p.external);
        if !listens && self.listened {
            self.external.reset();
            self.show(Jacks::REST);
        }
        self.listened = listens;

        for (i, o) in out.iter_mut().enumerate() {
            // the other circuit comes in once this one is faded out
            if p.late != self.late {
                self.fade -= fade;
                if self.fade <= 0.0 {
                    (self.fade, self.late) = (0.0, p.late);
                    self.filters[p.late as usize].high.reset();
                    self.filters[p.late as usize].low.reset();
                }
            } else {
                self.fade = (self.fade + fade).min(1.0);
            }
            let g = self.smooth.next(&goal);
            let k = Now {
                width: g[0], pitch: [g[1], g[2]], level: [g[3], g[4]], fm: [g[5], g[6]],
                filter: [(g[7], g[8], [g[9], g[10]]), (g[11], g[12], [g[13], g[14]])],
                lean: g[15], volume: g[16], bend: g[17], vibrato: g[18], sustain: g[19],
            };
            // above the original's 8 V, which nobody could measure, it falls in proportion
            let left = self.target as f64 - self.key;
            let most = (FALL * (self.key as f32 / 8.0).max(1.0)) as f64;
            self.key = if glide == 1.0 || left.abs() < 1e-5 { self.target as f64 } else { self.key + left.max(-most) * glide as f64 };
            let now = if self.insert { self.track[i] } else { 0.0 };
            let half = 0.5 * (self.was + now);
            self.was = now;
            let y = [half, now].map(|x| self.step(p, &k, listens.then_some((x, &set)), 2.0 * sr));
            let x = self.dec.process(y[0], y[1]);
            // output coupling capacitor: 5 Hz high-pass
            let hp = x - self.dc.0 + (1.0 - std::f32::consts::TAU * 5.0 / sr) * self.dc.1;
            self.dc = (x, hp);
            *o = LOUDNESS * hp * k.volume;
        }
        right.copy_from_slice(out);
    }
}

#[cfg(test)]
mod tests;
