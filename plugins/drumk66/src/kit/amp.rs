//! Where all voices meet: BALANCE, PRE GAIN and the preamplifier's two transistors, VOLUME and the jack; and the amplifier of the noise.

use super::{code, drawn::*};
use synth_dsp::{board::{Board, halves}, parts::Parts, solver::In, taper::audio_taper};

/// The knobs of these, from end to end.
const BALANCE: f64 = 50e3;
const GAIN: f64 = 10e3;
const VOLUME: f64 = 50e3;
const SLIDER: f64 = 50e3;
/// Every voice's end as the bus sees it: its last resistor, where that goes, what its other end is called here, and the capacitors from there to what stands still or has far fewer ohms than the
/// resistor. Without a capacitor that end is a coil's or an emitter's.
const HANGS: [(&str, &str, &str, &str, &str); 11] = [
    ("hi-hat", "RHH9", "CT", "hat-end", "CHH6"), ("bass", "RBD7", "BT", "bass-end-behind", "CBD4"), ("conga", "RCO6", "PRE-IN", "", ""), ("small-bongo", "RSB4", "PRE-IN", "small-bongo-end", "CSB5"),
    ("large-bongo", "RLB5", "PRE-IN", "large-bongo-end", "CLB5 CLB6"), ("claves", "RCL4", "PRE-IN", "claves-end", "CCL5 CCL6"), ("rim", "RRS5", "PRE-IN", "rim-end", "CRS3 CRS4"),
    ("cow-bell", "RCB6", "PRE-IN", "", ""), ("cow-bell", "RCB7", "PRE-IN", "cow-bell-end", "CCB10 CCB11"), ("snare-1", "RSD17", "PRE-IN", "snare-1-end", "CSD16"), ("snare-2", "RSD27", "PRE-IN", "snare-2-end", "CSD26"),
];
/// Quijada, guiro, tambourine: a pot, and the capacitor that the voice comes through.
const SLIDERS: [(&str, &str, &str, &str); 3] = [("VRVQ", "QUI-OUT", "quijada", "CQUI8"), ("VRVG", "GUI-OUT", "guiro", "CGUI4"), ("VRVT", "TAM-OUT", "tambourine", "CTAM8")];
fn hang(list: &Parts, b: &mut Board) {
    for (name, resistor, to, end, capacitors) in HANGS {
        let (l, to) = (listed(name), list.edge(to));
        if end.is_empty() {
            b.r(to, "gnd", l.part(resistor).number());
            continue;
        }
        b.r(to, end, l.part(resistor).number());
        for c in capacitors.split(' ') { b.c(end, "gnd", l.part(c).number()); }
    }
    // the bass drum's is also behind 47 k, and then a capacitor that is a wire to this
    b.r("bass-end-behind", "gnd", listed("bass").part("RBD6").number());
}
pub(super) fn amplifier(sr: f64) -> Drawn<11> {
    let list = listed("amplifier").with(listed("cymbals-coil"));
    let mut b = list.board();
    let inputs = ["CT", "BT", "PRE-IN"].map(|n| (In::Amps(b.at(list.edge(n))), 0.0));
    hang(&list, &mut b);
    coil(&list, &mut b, "LCT1", "CCT1", sr);
    let sliders = SLIDERS.map(|(pot, top, voice, c)| {
        b.c(list.edge(top), "gnd", listed(voice).part(c).number());
        divider(&list, &mut b, pot, SLIDER)
    });
    let [above, below] = divider(&list, &mut b, "VRBAL", BALANCE);
    let [over, under] = divider(&list, &mut b, "VRPRE", GAIN);
    let load = b.moving("out", "gnd");
    b.c.goes(load, [0.9 / VOLUME, 1.1 * volume(1.0)[0]]);
    list.place(&mut b, &[("VRVOL RVOL1 RVOL2", "nothing in them bends: `volume`")]);
    let ([a, z], [o, u], h) = (halves(BALANCE, 0.5), halves(GAIN, 0.1), halves(SLIDER, 0.5));
    Drawn::new(b, code::amplifier::WRITTEN, &inputs, &["out"], [(above, a), (below, z), (over, o), (under, u), (load, volume(1.0)[0]),
        (sliders[0][0], h[0]), (sliders[0][1], h[1]), (sliders[1][0], h[0]), (sliders[1][1], h[1]), (sliders[2][0], h[0]), (sliders[2][1], h[1])], sr)
}
/// VOLUME at this place, with nothing plugged in that counts: the siemens that the preamplifier sees, and the share of its volts at the jack HIGH. LOW has an eleventh of that.
pub fn volume(at: f64) -> [f64; 2] {
    let at = audio_taper(at.clamp(0.0, 1.0) as f32) as f64;
    let below = 1.0 / (1.0 / (VOLUME * at + synth_dsp::board::END) + 1.0 / JACKS);
    let all = VOLUME * (1.0 - at) + below;
    [1.0 / all, below / all]
}
/// RVOL1 and RVOL2.
const JACKS: f64 = 51.7e3;

#[derive(Clone)]
pub struct Amp(Drawn<11>);
impl Amp {
    pub fn new(sr: f64) -> Self { Self(amplifier(sr)) }
    /// Volts at the jack. `treble`, `bass` and `bus`: amperes into CT, BT and PRE-IN. `balance`: its two halves, as `balance` gives them. `gain`: PRE GAIN. `volume`: as `volume` gives it. `sliders`: quijada, guiro and tambourine, which load the bus too.
    #[inline]
    pub fn next(&mut self, [treble, bass, bus]: [f64; 3], balance: [f64; 2], gain: [f64; 2], volume: [f64; 2], sliders: &[[f64; 2]; 3]) -> f64 {
        let [q, g, t] = sliders;
        self.0.turn([balance[0], balance[1], gain[0], gain[1], volume[0], q[0], q[1], g[0], g[1], t[0], t[1]]);
        let [y] = self.0.next([treble, bass, bus]);
        y * volume[1]
    }
    pub fn settle(&mut self) { self.0.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.steps.missed }
}
/// Siemens from CT to the bus and from there to BT.
pub fn balance(at: f64) -> [f64; 2] { halves(BALANCE, at.clamp(0.0, 1.0)) }
pub fn slider(at: f64) -> [f64; 2] { halves(SLIDER, at.clamp(0.0, 1.0)) }
pub fn gain(at: f64) -> [f64; 2] { halves(GAIN, at.clamp(0.0, 1.0)) }

pub(super) fn hiss(sr: f64) -> Drawn<2> {
    let list = listed("noise");
    let mut b = list.board();
    let junction = In::Volts(b.source("junction"));
    let trimmer = divider(&list, &mut b, "VRNO", GAIN);
    // everything else at the wiper moves or bends
    b.leak("wiper", "gnd", 1e9);
    list.place(&mut b, &[("RNO1 QNO1", "a junction that hisses, which no circuit says how loud: `Hiss` is in its place")]);
    let h = halves(GAIN, 0.5);
    Drawn::new(b, code::hiss::WRITTEN, &[(junction, 0.0)], &["hiss"], [(trimmer[0], h[0]), (trimmer[1], h[1])], sr)
}
/// How loud the junction hisses, in volts for the square root of a hertz. The sheet doesn't say. This makes some 45 mV over what can be heard with the trimmer in the middle, where the
/// transistors that it goes to begin to bend (F-1851).
const DENSITY: f64 = 3.4e-5;
/// How far up it goes, in hertz. Of a junction behind tens of kilohms and a transistor with a few picofarads from collector to base no more gets through. Without this it would be the wider the
/// finer the steps are, and overload what it goes to.
const WIDE: f64 = 20e3;
const SEED: u32 = 66;
#[derive(Clone)]
pub struct Hiss {
    white: synth_dsp::Noise,
    size: f64,
    turn: f64,
    low: f64,
    amplifier: Drawn<2>,
    /// Where the trimmer is, as its halves, and the volts that stand at the output there, which the capacitors after it keep out.
    at: f64,
    halves: [f64; 2],
    rest: f64,
    rests: [f64; RESTS_AT + 1],
}
/// So many places of the trimmer, evenly spread, have what stands there worked out; between them it goes straight.
const RESTS_AT: usize = 32;
/// Steps a second that bring the amplifier to rest in a few of them.
const SLOW_HZ: f64 = 20.0;
impl Hiss {
    pub fn new(sr: f64) -> Self {
        let mut still = hiss(SLOW_HZ);
        let rests = std::array::from_fn(|i| {
            still.turn(gain(i as f64 / RESTS_AT as f64));
            (0..60).fold(0.0, |_, _| { let [y] = still.next([0.0]); y })
        });
        // evenly spread from -1 to 1 it has a power of a third, over half the rate
        Self { white: synth_dsp::Noise::new(SEED), size: DENSITY * (1.5 * sr).sqrt(), turn: 1.0 - (-std::f64::consts::TAU * WIDE / sr).exp(), low: 0.0, amplifier: hiss(sr), at: 0.5, halves: gain(0.5), rest: rests[RESTS_AT / 2], rests }
    }
    pub fn renew(&mut self) {
        (self.white, self.low) = (synth_dsp::Noise::new(SEED), 0.0);
        self.amplifier.settle();
    }
    /// Volts at WHITE NOISE OUT, without what stands there. `trimmer`: how far up it is.
    #[inline]
    pub fn next(&mut self, trimmer: f64) -> f64 {
        if trimmer != self.at {
            let place = trimmer.clamp(0.0, 1.0) * RESTS_AT as f64;
            let (i, on) = ((place as usize).min(RESTS_AT - 1), place.fract() + (place == RESTS_AT as f64) as u8 as f64);
            (self.at, self.halves, self.rest) = (trimmer, gain(trimmer), self.rests[i] + (self.rests[i + 1] - self.rests[i]) * on);
        }
        self.low += (self.white.next() as f64 * self.size - self.low) * self.turn;
        self.amplifier.turn(self.halves);
        let [y] = self.amplifier.next([self.low]);
        y - self.rest
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.amplifier.steps.missed }
    /// Its noise from so many samples after the beginning on, with the amplifier as it is.
    #[cfg(test)]
    pub fn skip(&mut self, samples: usize) {
        self.white = synth_dsp::Noise::new(SEED);
        for _ in 0..samples { self.white.next(); }
    }
}
