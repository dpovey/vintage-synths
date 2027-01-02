//! The jacks, and what reaches an input: what is connected inside, a cable, or for a moment some of both. notes/modular.md has the rules.

use synth_dsp::overload;
use synth_plugin::Plugged;

// Projects save the names and the engine counts the places: new ones go at the end.
synth_plugin::jacks!(
    out osc1 "Osc 1", out sub1 "Osc 1 sub", out osc2 "Osc 2", out sub2 "Osc 2 sub", out ring "Mixer's ring modulator", out noise "Noise",
    out mix "Mixer", out hpf "High-pass", out filter "Filter", out voice "Voice", out env1 "Envelope 1", out env2 "Envelope 2",
    out lfo "LFO", out held "Sample & hold", out key "Key's height", out gate "Gate", out velocity "Velocity", out wheel "Mod wheel",
    out pressure "Pressure", out voices "All voices", out rm "Ring modulator", out amp "Amplifier", out chorus "Chorus",
    input key1 "Osc 1 key", input fm1 "Osc 1 pitch mod", input pw1 "Osc 1 width mod",
    input key2 "Osc 2 key", input fm2 "Osc 2 pitch mod", input pw2 "Osc 2 width mod", input sync2 "Osc 2 sync",
    input ring_a "Mixer's ring modulator A", input ring_b "Mixer's ring modulator B",
    input in1 "Mixer 1 in", input in2 "Mixer 2 in", input in_ring "Mixer ring mod in", input in_noise "Mixer noise in",
    input hpf_in "High-pass in", input filter_in "Filter in", input cut_env "Cutoff envelope", input cut_lfo "Cutoff LFO", input cut_key "Cutoff key",
    input gate1 "Envelope 1 gate", input vca_in "Voice amp in", input vca_add "Voice amp in, added", input vca_cv "Voice amp level",
    input sh_in "Sample & hold in", input sh_trig "Sample & hold trigger",
    input row1 "Matrix row 1", input row2 "Matrix row 2", input row3 "Matrix row 3", input row4 "Matrix row 4", input row5 "Matrix row 5", input row6 "Matrix row 6",
    input rm_in "Ring modulator in", input amp_in "Amplifier in", input chorus_in "Chorus in", input out_in "Output in",
);
pub const ROW: [J; 6] = [J::row1, J::row2, J::row3, J::row4, J::row5, J::row6];
/// What all voices share: the outputs, and the inputs in the order they are worked out.
pub const BUS: [J; 4] = [J::voices, J::rm, J::amp, J::chorus];
pub const SHARED: [J; 4] = [J::rm_in, J::amp_in, J::chorus_in, J::out_in];

/// Its place in `BUS`, for one that is there.
#[inline]
fn bus(jack: u8) -> Option<usize> {
    (J::voices as u8..=J::chorus as u8).contains(&jack).then(|| (jack - J::voices as u8) as usize)
}

/// A high-pass is before the filter or after it, and there is one in each place. The second one's input and output share this number.
pub const AFTER: usize = JACKS.len();
const ALL: usize = JACKS.len() + 1;
const INSIDE: u8 = 0xff;
const FADE_S: f32 = 0.01;
/// Where a loop bends, in oscillators at full level.
const CEILING: f32 = 4.0;

/// What each output of a voice carries now, by the jack's number.
#[derive(Clone, Copy)]
pub struct Outs([f32; ALL]);
impl Default for Outs {
    fn default() -> Self {
        Self([0.0; ALL])
    }
}
impl Outs {
    #[inline]
    pub fn put(&mut self, jack: J, v: f32) -> f32 {
        self.put_at(jack as usize, v)
    }
    #[inline]
    pub fn put_at(&mut self, i: usize, v: f32) -> f32 {
        self.0[i] = if v.is_finite() { v } else { 0.0 };
        self.0[i]
    }
    #[inline]
    pub fn get(&self, i: usize) -> f32 {
        self.0[i]
    }
}

/// The step of the voice in which an output is made or an input read. An output not made before the input is read is one step old.
fn step(jack: usize) -> u8 {
    const LIST: &[(&[J], u8)] = &[
        (&[J::osc1, J::sub1, J::key1, J::fm1, J::pw1], 1),
        (&[J::osc2, J::sub2, J::key2, J::fm2, J::pw2, J::sync2], 2),
        (&[J::noise], 3),
        (&[J::ring, J::ring_a, J::ring_b], 4),
        (&[J::mix, J::in1, J::in2, J::in_ring, J::in_noise], 5),
        (&[J::hpf, J::hpf_in], 6),
        (&[J::filter, J::filter_in, J::cut_env, J::cut_lfo, J::cut_key], 7),
        (&[J::voice, J::vca_in, J::vca_add, J::vca_cv], 9),
    ];
    if jack == AFTER { return 8 }
    LIST.iter().find(|l| l.0.iter().any(|j| *j as usize == jack)).map_or(0, |l| l.1)
}

#[derive(Clone, Copy, PartialEq)]
struct End {
    from: u8,
    /// It goes back in the voice's order, so it may be a loop.
    late: bool,
}
const NONE: End = End { from: INSIDE, late: false };
#[derive(Clone, Copy)]
struct Wire {
    was: End,
    now: End,
    /// How far the change from one to the other is, 0..1.
    t: f32,
    /// And that it is there, as far as has been looked.
    over: bool,
}

/// The cables on their way into the sound: each input fades from its last source to the next.
pub struct Wires {
    all: [Wire; ALL],
    any: bool,
    step: f32,
}

impl Wires {
    pub fn new(sample_rate: f32) -> Self {
        Self { all: [Wire { was: NONE, now: NONE, t: 1.0, over: true }; ALL], any: false, step: 1.0 / (FADE_S * sample_rate) }
    }
    /// Takes up new cables, except where a fade is under way: ask again. `after`: where the high-pass is. `quiet`: no voice sounds, so theirs
    /// change at once. `silent`: neither does what they share. `due`: it is time to look whether a fade is over.
    pub fn follow(&mut self, p: &Plugged, after: bool, quiet: bool, silent: bool, due: bool) {
        for i in JACKS.iter().position(|j| !j.out).unwrap_or(0)..ALL {
            let source = match i {
                AFTER => p.source(J::hpf_in as usize).filter(|_| after),
                _ if i == J::hpf_in as usize => p.source(i).filter(|_| !after),
                _ => p.source(i),
            };
            let source = source.map(|s| if s == J::hpf as usize && after { AFTER } else { s });
            let want = source.map_or(NONE, |s| End { from: s as u8, late: step(s) > 0 && step(s) >= step(i).max(1) });
            let at_once = if SHARED.iter().any(|j| *j as usize == i) { silent } else { quiet };
            let w = &mut self.all[i];
            if due { w.over = w.t >= 1.0 }
            if want != w.now && (w.over || at_once) { *w = Wire { was: w.now, now: want, t: 0.0, over: false } }
            if at_once { (w.t, w.over) = (1.0, true) }
        }
        self.any = self.all.iter().any(|w| w.now != NONE || !w.over);
    }
    /// There is a cable, or the last one is still fading out.
    pub fn any(&self) -> bool {
        self.any
    }
    /// To be called once a sample.
    #[inline]
    pub fn advance(&mut self) {
        for w in &mut self.all { w.t = (w.t + self.step).min(1.0) }
    }
    /// Something listens to this output through a cable.
    pub fn uses(&self, output: J) -> bool {
        self.any && self.all.iter().any(|w| w.now.from == output as u8 || !w.over && w.was.from == output as u8)
    }
    /// A cable is in this input, or on its way out.
    pub fn on(&self, input: J) -> bool {
        let w = &self.all[input as usize];
        w.now != NONE || !w.over
    }
    /// Its sources with their shares.
    #[inline]
    fn ends(&self, input: usize) -> [(End, f32); 2] {
        let w = &self.all[input];
        [(w.now, w.t), (w.was, 1.0 - w.t)]
    }
    /// How much of what is connected inside an input still hears, and what comes by cable.
    #[inline]
    pub fn split(&self, o: &Outs, input: J) -> (f32, f32) {
        self.split_at(o, input as usize)
    }
    #[inline]
    fn split_at(&self, o: &Outs, input: usize) -> (f32, f32) {
        let (mut inside, mut cable) = (0.0, 0.0);
        for (end, share) in self.ends(input) {
            if share == 0.0 { continue }
            if end.from == INSIDE {
                inside += share;
            } else {
                let v = o.0[end.from as usize];
                cable += share * if end.late { CEILING * overload(v / CEILING) } else { v };
            }
        }
        (inside, cable)
    }
    /// What reaches an input that has `inside` connected to it.
    #[inline]
    pub fn at(&self, o: &Outs, input: J, inside: f32) -> f32 {
        self.at_place(o, input as usize, inside)
    }
    #[inline]
    pub fn at_place(&self, o: &Outs, input: usize, inside: f32) -> f32 {
        let (share, cable) = self.split_at(o, input);
        inside * share + cable
    }
    /// The output that is plugged into this input.
    #[inline]
    pub fn source(&self, input: J) -> Option<usize> {
        let now = self.all[input as usize].now.from;
        (now != INSIDE).then_some(now as usize)
    }
    /// What an input that only hears moments gets now, without a fade; none if there is no cable. `gate`: what the gate's jack is then.
    #[inline]
    pub fn moment(&self, o: &Outs, input: J, gate: bool) -> Option<f32> {
        self.source(input).map(|i| if i == J::gate as usize { gate as u8 as f32 } else { o.0[i] })
    }
    /// The cables from this voice into one of the `SHARED` inputs: the source's jack and the share.
    #[inline]
    pub fn from_voice(&self, shared: usize) -> impl Iterator<Item = (usize, f32)> {
        self.ends(SHARED[shared] as usize).into_iter().filter(|(e, share)| *share > 0.0 && e.from != INSIDE && bus(e.from).is_none()).map(|(e, share)| (e.from as usize, share))
    }
    /// And those from the shared outputs, by their place in `BUS`, with the share of what is connected inside.
    #[inline]
    pub fn from_shared(&self, shared: usize) -> (f32, impl Iterator<Item = (usize, f32)>) {
        let ends = self.ends(SHARED[shared] as usize);
        let inside = ends.iter().filter(|(e, _)| e.from == INSIDE).map(|e| e.1).sum();
        (inside, ends.into_iter().filter_map(|(e, share)| Some((bus(e.from)?, share)).filter(|x| x.1 > 0.0)))
    }
}
/// On above a quarter and off again below 0.15, so that noise on a slow signal doesn't make it stutter.
#[inline]
pub fn high(was: bool, v: f32) -> bool {
    v > if was { 0.15 } else { 0.25 }
}
