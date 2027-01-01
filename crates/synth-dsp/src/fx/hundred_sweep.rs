//! What lights the sensors of `hundred`: a slow oscillator of one op-amp, which charges and empties a capacitor through the SPEED pot, and the four transistors that make of its volts a current
//! for three LEDs in a row. Solved part by part, a few thousand times a second. The parts are in `circuits/phasemx76/sweep.txt`.
use crate::{circuit::GROUND, made::Made, parts::Parts, solver::{In, Out, Which}, steps::Steps};

/// Ohms of the pot, and turns a second with them: from the fastest to the slowest, as the test `how_fast_it_turns` prints it.
pub(super) const TURNS: [(f32, f32); 13] = [
    (0.0, 8.1744), (1000.0, 6.9444), (2000.0, 6.0241), (4000.0, 4.7847), (7000.0, 3.6585), (12000.0, 2.6339), (20000.0, 1.8248), (35000.0, 1.1596), (60000.0, 0.7229), (100e3, 0.4515), (180e3, 0.2581), (300e3, 0.1571), (500e3, 0.0950),
];
/// The other way round.
pub(super) fn pot(hz: f32) -> f64 {
    let i = TURNS.iter().skip(1).position(|t| t.1 <= hz).unwrap_or(TURNS.len() - 2);
    let ((a, fast), (b, slow)) = (TURNS[i], TURNS[i + 1]);
    // nearly a straight line in what a turn takes
    let share = ((1.0 / hz - 1.0 / fast) / (1.0 / slow - 1.0 / fast)).clamp(0.0, 1.0) as f64;
    a as f64 + share * (b - a) as f64
}

/// Of the switch that makes the sweep narrow: closed, and open.
const CONTACT: [f64; 2] = [1.0, 1e9];

#[derive(Clone)]
pub(super) struct Sweep {
    steps: Steps<1>,
    speed: Which,
    contact: Which,
    /// Ohms between the lower transistor and ground.
    emitter: f64,
    /// The LEDs' current now, and as it was made.
    milliamperes: f32,
    began: f32,
}
impl Sweep {
    /// Turning, as it has been for a while, for so many steps a second.
    pub(super) fn new(rate: f32) -> Self {
        static MADE: Made<Sweep> = Made::new();
        MADE.at(rate, Self::made)
    }
    fn made(rate: f32) -> Self {
        let mut it = Self::still(rate as f64);
        // the slowest setting would take half a minute to get going from an empty capacitor
        for _ in 0..(2.0 * rate) as usize { it.step_at(0.0, false); }
        for _ in 0..(3.0 * rate) as usize { it.step(super::INFO.knobs[0].default, false); }
        it.steps.begins_here();
        it.began = it.milliamperes;
        it
    }
    fn still(rate: f64) -> Self {
        let list = Parts::read(include_str!("../../../../circuits/phasemx76/sweep.txt"));
        let mut b = list.board();
        let (net, volts) = list.supplies()[0];
        let given = In::Volts(b.at(net));
        list.chip(&mut b, "IC1b");
        let (speed, ohms) = list.track(&mut b, "SPEED", "C falls");
        assert!(ohms == TURNS[TURNS.len() - 1].0 as f64);
        let contact = list.contact(&mut b, "SW2a");
        b.stands(contact, 1.0 / CONTACT[1]);
        let r54 = list.part("R54");
        let (emitter, lit) = (r54.number(), Out::Volts(b.at(r54.other("gnd")), GROUND));
        let charged = b.volts("charged");
        list.place(&mut b, &[]);
        // nothing but diodes and transistors holds these
        for net in ["led2", "led1", "lit", "q1-base"] { b.leak(net, "gnd", 1e9) }
        let mut steps = Steps::new(&b.c, &[given], &[lit, charged], rate).expect("every node has a way through fixed parts");
        steps.input(0, 0, volts);
        Self { steps, speed, contact, emitter, milliamperes: 0.0, began: 0.0 }
    }
    /// The LEDs' current a step on, in milliamperes.
    pub(super) fn step(&mut self, hz: f32, narrow: bool) -> f32 {
        self.step_at(pot(hz), narrow)
    }
    /// With so many ohms of the pot.
    pub(super) fn step_at(&mut self, ohms: f64, narrow: bool) -> f32 {
        self.steps.size(self.speed, 0, 1.0 / ohms.max(1.0));
        self.steps.size(self.contact, 0, 1.0 / CONTACT[!narrow as usize]);
        self.steps.process();
        self.milliamperes = (1e3 * self.steps.output(0)[0] / self.emitter) as f32;
        self.milliamperes
    }
    pub(super) fn milliamperes(&self) -> f32 {
        self.milliamperes
    }
    #[cfg(test)]
    pub(super) fn missed(&self) -> usize {
        self.steps.missed as usize
    }
    /// The oscillator's capacitor, in volts.
    #[cfg(test)]
    pub(super) fn charged(&self) -> f64 {
        self.steps.output(1)[0]
    }
    pub(super) fn clear(&mut self) {
        self.steps.reset();
        self.milliamperes = self.began;
    }
}
