//! A transformer's iron: the current that it takes beyond what its henries say, by its flux.
//!
//! Soft sounds already bend it, because iron doesn't go back the way it came. In Rayleigh's law the third harmonic then grows as the sound does, and so its share of the sound is ten
//! times larger 20 dB further up; where iron runs out it would be a thousand times larger or more. CineMag's two figures for the CM-S217D, 0.1 % at 0 dBu and +20 dBm at most, say the first.
//! Here it is made of stops: each follows the flux until it gives way, and then slips. Evenly spread they give Rayleigh's law, at any speed of the sound. Above them comes the end of the iron.
//!
//! The shape is one for all, fitted to that sheet (`scripts/iron_fit.py`), and each transformer's `full` to one distortion of its own. How many times easier the iron gets
//! before it runs out, and how sharply it does, are assumed.

const STOPS: usize = 8;
/// How much a stop loses for each unit of flux at which it gives way.
const LOSS: f64 = 2.922;
/// All stops together take this share of the stiffness that it starts with.
const SOFTENS: f64 = 0.8;
/// The end of the iron: half of what the henries take, at `full`.
const END: f64 = 0.5;
/// Nobody drives it further than this many times `full`.
const MOST: f64 = 1.5;

#[derive(Clone)]
pub struct Iron {
    /// Shares of `full` for a volt-second, and amperes for what the shape gives.
    per: f64,
    amperes: f64,
    /// Where each gives way, and how stiff it is.
    gives: [f64; STOPS],
    stiff: [f64; STOPS],
    at: [f64; STOPS],
    last: f64,
    /// A steady flux, from a current that stands, and what it takes by itself.
    stands: f64,
    still: f64,
}
impl Iron {
    /// `henries` of the coil whose flux it gets, and the volt-seconds over that coil at which the iron has run out. `stands`: those that are always there.
    pub fn new(henries: f64, full: f64, stands: f64) -> Self {
        let gives: [f64; STOPS] = std::array::from_fn(|k| SOFTENS / LOSS * 2f64.powi(k as i32 + 1 - STOPS as i32));
        let stiff = std::array::from_fn(|k| LOSS * (gives[k] - if k > 0 { gives[k - 1] } else { 0.0 }));
        let mut it = Self { per: 1.0 / full, amperes: full / henries, gives, stiff, at: [0.0; STOPS], last: 0.0, stands: stands / full, still: 0.0 };
        it.still = END * it.stands.powi(9);
        it
    }
    /// The amperes beyond the coil's own, for a flux in volt-seconds. Once in a sample.
    #[inline]
    pub fn process(&mut self, flux: f64) -> f64 {
        let b = (flux * self.per).clamp(-MOST, MOST);
        let moved = b - self.last;
        self.last = b;
        let mut sum = -SOFTENS * b;
        for k in 0..STOPS {
            self.at[k] = (self.at[k] + moved).clamp(-self.gives[k], self.gives[k]);
            sum += self.stiff[k] * self.at[k];
        }
        let all = b + self.stands;
        let two = all * all;
        let four = two * two;
        (sum + END * (four * four * all) - self.still) * self.amperes
    }
    /// To where another of the same is now.
    pub fn follow(&mut self, other: &Self) { (self.at, self.last) = (other.at, other.last) }
    /// As new: nothing is left in the iron.
    pub fn clear(&mut self) { (self.at, self.last) = ([0.0; STOPS], 0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// The share of the third and fifth harmonic in all of the magnetising current, for a tone of flux with a peak of this share of `full`.
    fn harmonics(peak: f64) -> [f64; 2] {
        let (n, mut iron) = (4096, Iron::new(1.0, 1.0, 0.0));
        let y: Vec<f64> = (0..3 * n).map(|i| { let b = peak * (TAU * i as f64 / n as f64).sin(); b + iron.process(b) }).collect();
        let part = |k: f64| { let (a, b) = y[2 * n..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (TAU * k * i as f64 / n as f64).sin_cos(); (a + y * s, b + y * c) }); a.hypot(b) };
        [3.0, 5.0].map(|k| part(k) / part(1.0))
    }
    /// One distortion of each transformer of `circuits/eqpu61`: its volts over the first coil, hertz, the ohms that the coil sees, and percent.
    fn distorts(list: &'static str, name: &str, volts: f64, hz: f64, ohms: f64, percent: f64) {
        let list = crate::parts::Parts::read(list);
        let t = list.take(name);
        let w = TAU * hz;
        let [third, _] = harmonics(volts * 2f64.sqrt() / w / t.of_type("full"));
        let ours = 100.0 * third * ohms / (w * t.of_type("henries"));
        println!("{name}: {ours:.3} % where {percent} is wanted");
        assert!((ours / percent - 1.0).abs() < 0.02, "{name}");
    }
    /// CineMag's sheet of the CM-S217D, 0.1 % at 20 Hz and 0 dBu into 600 ohms from 600: 3.47 V over the plates' winding.
    #[test]
    fn the_output_transformer_distorts_as_its_copys_sheet_says() {
        distorts(include_str!("../../../circuits/eqpu61/amplifier.txt"), "T3", 3.47, 20.0, 571.0, 0.1);
    }
    /// Assumed: 2 % at 10 Hz and +20 dBu for the input transformer, and 1 % at 20 Hz and +22 dBu for the one between network and valves. `scripts/iron_fit.py` says from where.
    #[test]
    fn the_other_two_distort_as_is_assumed() {
        for (name, volts, hz, ohms, percent) in [("T1", 7.75, 10.0, 300.0, 2.0), ("T2", 9.76, 20.0, 10e3, 1.0)] { distorts(include_str!("../../../circuits/eqpu61/network.txt"), name, volts, hz, ohms, percent) }
    }
    /// Ten times the flux, ten times the share: that is Rayleigh's law, which only iron that forgets nothing gives.
    #[test]
    fn a_soft_sound_bends_it_in_proportion() {
        let [a, b] = [0.01, 0.1].map(|p| harmonics(p)[0]);
        println!("third harmonic {:.3} % and {:.3} %", 100.0 * a, 100.0 * b);
        assert!((5.0..20.0).contains(&(b / a)));
    }
    #[test]
    fn it_gets_no_easier_than_air() {
        let mut iron = Iron::new(1.0, 1.0, 0.0);
        let mut last = 0.0;
        for i in 0..=1500 { let b = i as f64 * 1e-3; let y = b + iron.process(b); assert!(i == 0 || y > last, "at {b}"); last = y }
    }
}
