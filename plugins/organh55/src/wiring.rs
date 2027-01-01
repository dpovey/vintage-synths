//! Which wheels every key and pedal closes contacts to, through which resistance wires, and what the drawbars and the matching transformer make of them.
//!
//! A contact leads a wheel to one of nine busbars. A drawbar connects its busbar to one of eight taps of a transformer, so the loudness goes with the tap's turns, and every
//! further contact loads the others a little: with many keys down, each one gets softer.

use crate::wheels::{self, LOWEST, ODD, OTHERS, SINES, WHEELS};

/// The manual's keys, as MIDI's notes, and the pedals below them. Of the pedalboard's 25, the lowest twelve are there.
pub const FIRST_KEY: u8 = 36;
pub const FIRST_PEDAL: u8 = 24;
/// Turns between the transformer's common wire and a drawbar's place 0 to 8.
pub const TAPS: [f64; 9] = [0.0, 6.0, 8.0, 11.0, 16.0, 22.0, 32.0, 45.0, 64.0];
pub const BARS: usize = 9;
pub const PEDAL_BARS: usize = 2;

/// How many wheels above the key's number, from 1 on, each drawbar's are: 16', 5 1/3', 8', 4', 2 2/3', 2', 1 3/5', 1 1/3' and 1'.
const RANKS: [usize; BARS] = [0, 19, 12, 24, 31, 36, 40, 43, 48];
/// The wheel, counted from 0, behind a key's contact. Where the generator ends, either way, the octave is taken that it still has.
pub fn wheel(key: u8, bar: usize) -> Option<usize> {
    let mut n = (key.checked_sub(FIRST_KEY)? + 1) as usize + RANKS[bar];
    if n <= LOWEST { n += 12 }
    while n > WHEELS { n -= 12 }
    Some(n - 1)
}
/// The resistance wire in ohms, by the last key, from 1, that has it: from the wiring chart of 1965.
const WIRES: [&[(usize, f64)]; BARS] = [
    &[(11, 100.0), (12, 80.0), (16, 50.0), (24, 34.0), (36, 24.0), (48, 15.0), (255, 10.0)],
    &[(14, 34.0), (38, 24.0), (50, 15.0), (255, 10.0)],
    &[(15, 50.0), (23, 34.0), (37, 24.0), (49, 15.0), (255, 10.0)],
    &[(13, 34.0), (39, 24.0), (255, 34.0)],
    &[(12, 10.0), (20, 15.0), (40, 24.0), (52, 34.0), (255, 50.0)],
    &[(11, 10.0), (19, 15.0), (41, 24.0), (55, 34.0), (255, 50.0)],
    &[(18, 15.0), (42, 24.0), (51, 34.0), (255, 50.0)],
    &[(43, 24.0), (48, 34.0), (255, 50.0)],
    &[(43, 24.0), (255, 50.0)],
];
pub fn wire(key: u8, bar: usize) -> f64 {
    let n = (key - FIRST_KEY + 1) as usize;
    WIRES[bar].iter().find(|w| n <= w.0).unwrap().1
}

/// What some closed contacts bring to a transformer: amperes of every sine in its secondary, and the siemens that they put across it.
#[derive(Clone, Copy)]
pub struct Brought {
    pub amperes: [f64; SINES],
    pub siemens: f64,
}
impl Default for Brought {
    fn default() -> Self { Self { amperes: [0.0; SINES], siemens: 0.0 } }
}
/// All of one manual's closed contacts: siemens from each wheel to each busbar.
pub struct Manual {
    on: Box<[[f64; BARS]; WHEELS]>,
    /// Closed contacts in all: once there are none again, nothing is left of what was added and taken off.
    count: usize,
}
impl Default for Manual {
    fn default() -> Self { Self { on: Box::new([[0.0; BARS]; WHEELS]), count: 0 } }
}
impl Manual {
    /// A contact closes or opens.
    pub fn contact(&mut self, key: u8, bar: usize, closed: bool) {
        let Some(wheel) = wheel(key, bar) else { return };
        let siemens = 1.0 / wire(key, bar);
        if closed { self.count += 1; self.on[wheel][bar] += siemens } else { self.count -= 1; self.on[wheel][bar] -= siemens }
        if self.count == 0 { *self.on = [[0.0; BARS]; WHEELS] }
    }
    pub fn clear(&mut self) { (*self.on, self.count) = ([[0.0; BARS]; WHEELS], 0) }
    /// With the drawbars at these places, for a secondary of so many turns.
    pub fn bring(&self, bars: [usize; BARS], secondary: f64) -> Brought {
        let turns = bars.map(|b| TAPS[b]);
        let mut it = Brought::default();
        if self.count == 0 { return it }
        let (mut all, mut by_note) = (0.0, [0.0; 12]);
        for (w, on) in self.on.iter().enumerate() {
            let (mut siemens, mut through, mut square) = (0.0, 0.0, 0.0);
            for (g, n) in on.iter().zip(turns) { siemens += g; through += g * n; square += g * n * n }
            if siemens <= 1e-9 { continue }
            let (ohms, behind) = (wheels::ohms(w), 1.0 / (1.0 + wheels::ohms(w) * siemens));
            it.amperes[w] += wheels::volts(w) * behind * through / secondary;
            it.siemens += (square - ohms * behind * through * through) / (secondary * secondary);
            all += through;
            by_note[wheels::note(w)] += through;
        }
        for w in 0..WHEELS { it.amperes[w] += wheels::leak(w) * (OTHERS * all + (1.0 - OTHERS) * by_note[wheels::note(w)]) / secondary }
        it.siemens = it.siemens.max(0.0);
        it
    }
    /// The volts of one busbar when percussion has taken it, with so many ohms to the ground.
    pub fn busbar(&self, bar: usize, ohms: f64) -> [f64; SINES] {
        let siemens: f64 = self.on.iter().map(|on| on[bar]).sum();
        let mut volts = [0.0; SINES];
        for (w, on) in self.on.iter().enumerate() {
            if on[bar] <= 1e-9 { continue }
            volts[w] = wheels::volts(w) * on[bar] / (1.0 + wheels::ohms(w) * on.iter().sum::<f64>()) / (siemens + 1.0 / ohms);
        }
        volts
    }
}

/// For a pedal, from 1: its wheels on the pedals' four busbars, two each; the lowest busbar's second and the others are wheels above the pedal.
fn pedal_wheels(pedal: usize) -> [[Option<usize>; 2]; 4] {
    let second = match pedal { 1..=7 => Some(12), 8..=12 => None, _ => Some(19) };
    [[Some(0), second], [Some(12), Some(24)], [Some(31), Some(36)], [Some(40), Some(43)]].map(|two| two.map(|n| n.map(|n| n + pedal - 1)))
}
/// A pedal contact's resistance wire: "similar to those used in the manual", so as most of those.
const PEDAL_WIRE: f64 = 24.0;
/// From each busbar to the first and the second drawbar, and to ground.
const PEDAL_WAYS: [[f64; 3]; 4] = [[1e9, 1e9, 10.0], [10.0, 5.0, 1e9], [47.0, 5.0, 1e9], [470.0, 20.0, 1e9]];
/// The choke between the lowest busbar and the first drawbar, in henries: the drawing says it is there, but not how large. This takes half of what lies at 200 Hz.
const CHOKE: f64 = 0.014;

/// What the closed pedals bring. `closed`: bit p for pedal p, from 0, on each of the eight contacts.
pub fn pedals(closed: u32, bars: [usize; PEDAL_BARS], secondary: f64) -> Brought {
    let turns = bars.map(|b| TAPS[b]);
    let mut it = Brought::default();
    if closed == 0 { return it }
    let many = closed.count_ones() as f64;
    let hz = wheels::all_hertz();
    for bar in 0..4 {
        let [first, second, ground] = PEDAL_WAYS[bar];
        let on: Vec2 = Vec2::of(closed, bar);
        let siemens = on.count as f64 / PEDAL_WIRE;
        // the drawbars' ends are as good as grounded: a tap has a fraction of an ohm
        let beside = siemens + 1.0 / first + 1.0 / second + 1.0 / ground;
        for &wheel in &on.wheels[..on.count] {
            let volts = wheels::volts(wheel) / (PEDAL_WIRE + wheels::ohms(wheel) * many.sqrt()) / beside;
            let mut add = |i: usize, share: f64| {
                let amperes = volts * share * if bar == 0 {
                    // through the choke, which the lowest busbar alone has
                    turns[0] / (1.0 / beside).hypot(std::f64::consts::TAU * hz[i] * CHOKE)
                } else { turns[0] / first + turns[1] / second };
                it.amperes[i] += amperes / secondary;
            };
            add(wheel, 1.0);
            // a wheel of two flat sides, rounded: every odd harmonic by its number
            if wheel < LOWEST { for h in 0..ODD { add(WHEELS + wheel * ODD + h, 1.0 / (2 * h + 3) as f64) } }
        }
        if on.count > 0 { for (n, way) in turns.into_iter().zip(if bar == 0 { [2.0 / beside, 1e9] } else { [first, second] }) { it.siemens += n * n / (way + 1.0 / beside) / (secondary * secondary) } }
    }
    it
}
/// The wheels on one of the pedals' busbars, without taking memory.
struct Vec2 { wheels: [usize; 24], count: usize }
impl Vec2 {
    fn of(closed: u32, bar: usize) -> Self {
        let mut it = Self { wheels: [0; 24], count: 0 };
        for p in 0..12 {
            if closed >> p & 1 == 0 { continue }
            for w in pedal_wheels(p + 1)[bar].into_iter().flatten() { it.wheels[it.count] = w; it.count += 1 }
        }
        it
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows of the chart: the key from 1, and for each drawbar the wheel from 1 and its wire.
    #[test]
    fn the_keys_are_wired_as_on_the_chart() {
        for (key, row) in [
            (1, [(13, 100), (20, 34), (13, 50), (25, 34), (32, 10), (37, 10), (41, 15), (44, 24), (49, 24)]),
            (12, [(24, 80), (31, 34), (24, 50), (36, 34), (43, 10), (48, 15), (52, 15), (55, 24), (60, 24)]),
            (13, [(13, 50), (32, 34), (25, 50), (37, 34), (44, 15), (49, 15), (53, 15), (56, 24), (61, 24)]),
            (25, [(25, 24), (44, 24), (37, 24), (49, 24), (56, 24), (61, 24), (65, 24), (68, 24), (73, 24)]),
            (40, [(40, 15), (59, 15), (52, 15), (64, 34), (71, 24), (76, 24), (80, 24), (83, 24), (88, 24)]),
            (44, [(44, 15), (63, 15), (56, 15), (68, 34), (75, 34), (80, 34), (84, 34), (87, 34), (80, 50)]),
            (49, [(49, 10), (68, 15), (61, 15), (73, 34), (80, 34), (85, 34), (89, 34), (80, 50), (85, 50)]),
            (52, [(52, 10), (71, 10), (64, 10), (76, 34), (83, 34), (88, 34), (80, 50), (83, 50), (88, 50)]),
            (61, [(61, 10), (80, 10), (73, 10), (85, 34), (80, 50), (85, 50), (89, 50), (80, 50), (85, 50)]),
        ] {
            let midi = FIRST_KEY + key as u8 - 1;
            let ours: [(usize, usize); BARS] = std::array::from_fn(|b| (wheel(midi, b).unwrap() + 1, wire(midi, b) as usize));
            assert_eq!(ours, row, "key {key}");
        }
        for key in FIRST_KEY..128 { for b in 0..BARS { assert!((12..WHEELS).contains(&wheel(key, b).unwrap())) } }
    }
    /// Rows of the service manual's chart, each wheel from 1: the lowest busbar's two, and so on. The lowest one's second changes at the eighth pedal.
    #[test]
    fn the_pedals_are_wired_as_on_the_chart() {
        for (pedal, row) in [
            (1, [1, 13, 13, 25, 32, 37, 41, 44]), (5, [5, 17, 17, 29, 36, 41, 45, 48]), (7, [7, 19, 19, 31, 38, 43, 47, 50]), (8, [8, 0, 20, 32, 39, 44, 48, 51]), (12, [12, 0, 24, 36, 43, 48, 52, 55]),
        ] { assert_eq!(pedal_wheels(pedal).as_flattened().iter().map(|w| w.map_or(0, |w| w + 1)).collect::<Vec<_>>(), row, "pedal {pedal}") }
        // in between each is a semitone above the last
        for p in (2..=12).filter(|p| *p != 8) { assert_eq!(pedal_wheels(p), pedal_wheels(p - 1).map(|b| b.map(|w| w.map(|w| w + 1))), "pedal {p}") }
    }
    /// On ten organs no wheel was far from its neighbours. The lowest twelve have no filter and give 12 dB more.
    #[test]
    fn no_wheel_stands_out() {
        for w in 1..WHEELS {
            let step = 20.0 * (wheels::volts(w) / wheels::volts(w - 1)).log10();
            assert!((step - if w == LOWEST { -11.7 } else { 0.0 }).abs() < 1.2, "wheel {}: {step:.2} dB", w + 1);
        }
    }
    /// Equal to solving the whole network node by node, with every busbar on its tap.
    #[test]
    fn the_sums_are_the_network() {
        let (mut m, bars) = (Manual::default(), [8, 3, 8, 5, 0, 7, 1, 2, 8]);
        let keys = [36u8, 40, 43, 48, 60, 64, 72, 96];
        for k in keys { for b in 0..BARS { m.contact(k, b, true) } }
        // the secondary held at u turns' worth of volts a turn: amperes out of it are linear in u, so two values give source and siemens
        let out = |u: f64, lit: usize| {
            let mut sum = 0.0;
            for w in 0..WHEELS {
                let on: Vec<(f64, f64)> = keys.iter().flat_map(|k| (0..BARS).filter(|b| wheel(*k, *b) == Some(w)).map(|b| (1.0 / wire(*k, b), TAPS[bars[b]]))).collect();
                let (g, z) = (on.iter().map(|x| x.0).sum::<f64>(), wheels::ohms(w));
                let e = if w == lit { wheels::volts(w) } else { 0.0 };
                let v = (e / z + on.iter().map(|(g, n)| g * n * u).sum::<f64>()) / (1.0 / z + g);
                sum += on.iter().map(|(g, n)| g * n * (v - n * u)).sum::<f64>();
            }
            sum
        };
        let it = m.bring(bars, 1.0);
        assert!((it.siemens - (out(0.0, 0) - out(1.0, 0))).abs() < 1e-9 * it.siemens);
        for w in [12, 24, 47, 60, 79] {
            let leaks = it.amperes[w] - out(0.0, w);
            assert!(leaks >= 0.0 && leaks < 0.02 * 64.0 * 8.0 * wheels::volts(w), "{w}");
        }
        for k in keys { for b in 0..BARS { m.contact(k, b, false) } }
        assert!(m.bring(bars, 1.0).amperes == [0.0; SINES] && m.count == 0);
    }
    #[test]
    fn the_wheels_turn_as_the_gears_say() {
        let cents = |w: usize| 1200.0 * (wheels::hertz(w) / (440.0 * ((w as f64 + 24.0 - 69.0) / 12.0).exp2())).log2();
        // wheel 46, from 1, is the A of 440 Hz exactly; the others are less than a cent away, and the last seven up to two
        assert!(cents(45).abs() < 1e-9);
        for w in 0..WHEELS { assert!(cents(w).abs() < if w < 84 { 1.0 } else { 2.0 }, "wheel {}: {:.2} cents", w + 1, cents(w)) }
    }
}
