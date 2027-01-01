//! A plate reverb, after the EMT 140: a steel sheet of two square metres in springs, shaken by a coil and heard by two pickups, with a porous sheet beside it that
//! is moved nearer for a shorter sound. All 26,500 of the plate's modes up to 20 kHz are played (`modal`), each with the loss that the steel, the air and the sheet
//! give it (`plate_steel`), and the valve amplifier's curve in their levels.
//!
//! Treble runs faster through steel than bass and comes first, and the modes lie as close together at the bottom as at the top: both follow from the modes' frequencies.
use super::{plate_steel as steel, *};
use crate::modal::{Bank, Head, Laid};
use std::sync::{Arc, Mutex};

pub const INFO: Info = Info {
    id: "plate",
    name: "Plate",
    knobs: &[
        Knob { id: "decay", name: "Decay", min: SHORTEST_S, max: LONGEST_S, default: 2.0, power: 1.0, unit: Unit::Seconds },
        Knob { id: "before", name: "Pre-delay", min: 0.0, max: BEFORE_S, default: 0.0, power: 2.0, unit: Unit::Seconds },
        Knob { id: "cut", name: "Bass cut", min: 0.0, max: 3.0, default: 0.0, power: 1.0, unit: Unit::Step },
        Knob { id: "steel", name: "Plate", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 0.25, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Plate::new(sr)),
};

/// Decay times at 500 Hz. At the longest the sheet is as far away as it goes, whatever the plate then does: 4.6 s, and 3.9 for the second.
pub const SHORTEST_S: f32 = 0.8;
pub const LONGEST_S: f32 = 4.5;
pub const BEFORE_S: f32 = 0.25;
/// No setting's tail is longer. Once it has run it says itself how long the slowest sound rings; a plug-in runs it on a little silence before its first block.
pub const TAIL_S: f32 = 33.0;

/// Distances of the porous sheet for which its loss is worked out beforehand, and every how many of them has a head of its own.
const PLACES: usize = 65;
const HEADS: usize = 16;

/// All that a sample rate needs worked out, once for all plates that play at it.
struct Steel {
    laid: Arc<Laid>,
    /// What each group of modes loses: by itself, for either plate, and to the sheet at each of its places.
    bare: [Vec<f32>; 2],
    damped: Vec<Vec<f32>>,
    heads: [Vec<Head>; 2],
}
static WORKED_OUT: Mutex<Vec<(u32, Arc<Steel>)>> = Mutex::new(Vec::new());

impl Steel {
    fn at(rate: f32) -> Arc<Self> {
        let mut done = WORKED_OUT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, s)) = done.iter().find(|(r, _)| *r == rate as u32) { return s.clone() }
        let new = Arc::new(Self::new(rate as f64));
        done.push((rate as u32, new.clone()));
        new
    }
    fn new(rate: f64) -> Self {
        let laid = Arc::new(Laid::new(rate, &steel::heard(rate)));
        let bare = [0, 1].map(|which| laid.hz().iter().map(|hz| steel::bare(*hz as f64, which) as f32).collect::<Vec<_>>());
        let damped: Vec<Vec<f32>> = (0..PLACES).map(|i| {
            let gap = steel::GAP_M[0] * (steel::GAP_M[1] / steel::GAP_M[0]).powf(i as f64 / (PLACES - 1) as f64);
            laid.hz().iter().map(|hz| steel::damped(*hz as f64, gap) as f32).collect()
        }).collect();
        let heads = [0, 1].map(|plate| damped.iter().step_by(HEADS).map(|d| laid.head(&d.iter().zip(&bare[plate]).map(|(d, b)| d + b).collect::<Vec<_>>())).collect());
        Self { laid, bare, damped, heads }
    }
    /// The losses and the head with the sheet at `place` of 0..1 and a share `which` of the second plate.
    fn set(&self, place: f32, which: f32, losses: &mut [f32], head: &mut Head) {
        let between = |x: f32, n: usize| { let x = x.clamp(0.0, 1.0) * (n - 1) as f32; let i = (x as usize).min(n - 2); (i, x - i as f32) };
        let (i, share) = between(place, PLACES);
        let (near, far) = (&self.damped[i], &self.damped[i + 1]);
        for ((loss, (a, b)), (near, far)) in losses.iter_mut().zip(self.bare[0].iter().zip(&self.bare[1])).zip(near.iter().zip(far)) {
            *loss = a + (b - a) * which + near + (far - near) * share;
        }
        let (i, share) = between(place, self.heads[0].len());
        head.between(&self.heads[0][i], &self.heads[0][i + 1], share);
        if which > 0.0 {
            head.add(&self.heads[0][i], &self.heads[1][i], which * (1.0 - share));
            head.add(&self.heads[0][i + 1], &self.heads[1][i + 1], which * share);
        }
    }
}

pub struct Plate {
    steel: Arc<Steel>,
    bank: Bank,
    head: Head,
    losses: Vec<f32>,
    /// The sheet's place and which plate, as they are and as they will be.
    now: [f32; 2],
    goal: [f32; 2],
    /// The knobs that `goal` is for.
    knobs: [f32; 2],
    /// How long the plate rings with them, and with the delay before.
    rings_s: f32,
    tail_s: f32,
    fresh: bool,
    before: Line,
    /// The delay before, in samples: from which to which, and how far on the way.
    delays: [usize; 2],
    faded: f32,
    low: f32,
    cut: f32,
    /// Shares per step and per sample.
    slow: f32,
    k: f32,
    sr: f32,
}

impl Plate {
    fn new(sr: f32) -> Self {
        let steel = Steel::at(sr);
        let bank = Bank::new(steel.laid.clone());
        Self {
            head: steel.heads[0][0].clone(), losses: vec![0.0; steel.laid.hz().len()], bank, steel, now: [0.0; 2], goal: [0.0; 2], knobs: [f32::NAN; 2], rings_s: TAIL_S, tail_s: TAIL_S, fresh: true,
            before: Line::new((BEFORE_S * sr) as usize + 1), delays: [0; 2], faded: 1.0, low: 0.0, cut: 0.0,
            slow: 1.0 - (-crate::modal::STEP_S as f32 / 0.03).exp(), k: 1.0 - (-1.0 / (0.01 * sr)).exp(), sr,
        }
    }
    /// How far the sheet is for this knob, in metres.
    fn gap(decay: f32, which: f32) -> f64 {
        let which = (which > 0.5) as usize;
        if decay >= LONGEST_S { steel::FAR_M[which] } else { steel::gap_for(decay as f64, which) }
    }
    /// The same from 0 (nearest) to 1, by its logarithm.
    fn place(gap: f64) -> f32 {
        ((gap / steel::GAP_M[0]).ln() / (steel::GAP_M[1] / steel::GAP_M[0]).ln()) as f32
    }
    fn move_on(&mut self) {
        if self.now == self.goal { return }
        for (now, goal) in self.now.iter_mut().zip(self.goal) {
            *now += (goal - *now) * self.slow;
            if (*now - goal).abs() < 1e-4 { *now = goal }
        }
        self.lay();
    }
    /// Where the knobs send the sheet, and how long it then rings.
    fn turn(&mut self, v: &[f32]) {
        let (decay, which) = (v[0].clamp(SHORTEST_S, LONGEST_S), v[3].round().clamp(0.0, 1.0));
        if self.knobs != [decay, which] {
            let gap = Self::gap(decay, which);
            (self.knobs, self.goal, self.rings_s) = ([decay, which], [Self::place(gap), which], steel::tail_s(gap, which as usize) as f32);
        }
        self.tail_s = self.rings_s + v[1];
    }
    fn lay(&mut self) {
        self.steel.set(self.now[0], self.now[1], &mut self.losses, &mut self.head);
        self.bank.set_losses(&self.losses);
    }
}

impl Effect for Plate {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        self.turn(v);
        let delay = (v[1].clamp(0.0, BEFORE_S) * self.sr).round() as usize;
        let cut = pole(steel::CUTS_HZ[v[2].round().clamp(0.0, 3.0) as usize], self.sr);
        if std::mem::take(&mut self.fresh) {
            (self.now, self.delays, self.faded, self.cut) = (self.goal, [delay; 2], 1.0, cut);
            self.lay();
        }
        for (l, r) in left.iter_mut().zip(right.iter()) {
            self.before.push(0.5 * (*l + *r));
            if self.faded >= 1.0 && self.delays[1] != delay { (self.delays, self.faded) = ([self.delays[1], delay], 0.0) }
            let mut x = self.before.read(self.delays[1] + 1);
            if self.faded < 1.0 {
                self.faded += self.k;
                let was = self.before.read(self.delays[0] + 1);
                x = was + (x - was) * self.faded.min(1.0);
            }
            self.cut += (cut - self.cut) * self.k;
            self.low += (x - self.low) * self.cut;
            *l = x - self.low;
        }
        let mut at = 0;
        while at < left.len() {
            let mut n = self.bank.until_step();
            if n == 0 {
                self.move_on();
                n = self.steel.laid.step();
            }
            let to = (at + n).min(left.len());
            self.bank.run(&self.head, &mut left[at..to], &mut right[at..to]);
            at = to;
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        blend(v[4], 1.0)
    }
    fn gap_s(&self, v: &[f32]) -> f32 {
        v[1] + 0.5
    }
    fn tail_s(&self) -> Option<f32> {
        Some(self.tail_s)
    }
    fn clear(&mut self) {
        self.bank.clear();
        self.before.clear();
        (self.low, self.fresh) = (0.0, true);
    }
    fn rest(&mut self, v: &[f32], _: usize) {
        // the host is to hear of another tail in a pause too
        self.turn(v);
    }
    fn wake(&mut self) {
        // it stopped at -120 dB: what it still holds belongs to a time long past
        self.clear();
    }
}

#[cfg(test)]
#[path = "plate_tests.rs"]
mod tests;
