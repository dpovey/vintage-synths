//! The steel, the porous sheet beside it and the amplifier of an EMT 140, as numbers: `plate.rs` plays them. Every constant says where it comes from;
//! notes/plate-et57.md has the curves that they are held against.
use crate::modal::Mode;
use std::{f64::consts::{PI, TAU}, ops::{Add, Div, Mul}};

/// A complex number, as far as these sums need one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C(pub f64, pub f64);
impl C {
    pub fn abs(self) -> f64 {
        self.0.hypot(self.1)
    }
    fn over(self) -> C {
        let d = self.0 * self.0 + self.1 * self.1;
        C(self.0 / d, -self.1 / d)
    }
    /// The root on the right-hand side.
    fn root(self) -> C {
        let r = self.abs();
        let re = (0.5 * (r + self.0)).max(0.0).sqrt();
        let im = (0.5 * (r - self.0)).max(0.0).sqrt();
        C(re, if self.1 < 0.0 { -im } else { im })
    }
    /// The same wave number, turned so that its wave dies away from where it starts.
    fn dying(self) -> C {
        if self.1 > 0.0 { C(-self.0, -self.1) } else { self }
    }
    /// i times its tangent.
    fn i_tan(self) -> C {
        // tanh(i z)
        let (x, y) = (-self.1, self.0);
        if x > 20.0 { return C(1.0, 0.0) }
        let d = (2.0 * x).cosh() + (2.0 * y).cos();
        C((2.0 * x).sinh() / d, (2.0 * y).sin() / d)
    }
}
impl Add for C {
    type Output = C;
    fn add(self, o: C) -> C {
        C(self.0 + o.0, self.1 + o.1)
    }
}
impl Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
}
impl Div for C {
    type Output = C;
    fn div(self, o: C) -> C {
        self * o.over()
    }
}
const ONE: C = C(1.0, 0.0);
fn r(ohms: f64) -> C {
    C(ohms, 0.0)
}

// the plate: 2 m by 1 m of cold-rolled steel, 0.5 mm thick (Arcas and Chaigne 2010; Kuhl's patent says 1 m2 and about that thickness)
pub const SIDES_M: [f64; 2] = [2.0, 1.0];
const THICK_M: f64 = 0.5e-3;
// steel, from tables of materials
const YOUNG: f64 = 2.0e11;
const DENSITY: f64 = 7850.0;
const POISSON: f64 = 0.29;
/// Bending warms one face and cools the other, and heat flows through the steel (Zener): how strong that is, and how long the heat takes. Both are fitted, to EMT's curve
/// without damper and to the recorded plate at once. Tables of steel give 0.0042 and 1.6 ms, so these are 28 and 31 % lower. At high frequencies they take 1.38 per second,
/// where Russo's values for SAE 1010 take 3.59: the fit may hide another error.
const WARMS: f64 = 3.03e-3;
const WARMS_S: f64 = 1.10e-3;
const AIR: f64 = 1.2;
const SOUND: f64 = 343.0;
/// Where the driver and the two pickups touch the plate, from its left and its top edge, in metres: read off the photograph in EMT's leaflet of 1971, page 3, whose
/// perspective was taken out by the plate's four corners and by the frame's. The two ways differ by up to 4 cm, and these are between them.
pub const DRIVER: [f64; 2] = [0.79, 0.405];
pub const PICKUPS: [[f64; 2]; 2] = [[0.16, 0.452], [1.685, 0.453]];
/// The modes that are played. Below, the plate swings in its springs; above, EMT promises nothing (40 Hz to 15 kHz).
pub const LOWEST_HZ: f64 = 20.0;
pub const HIGHEST_HZ: f64 = 20_000.0;

/// What a bending wave's speed comes from, in m2/s: angular frequency = this * wave number^2.
pub fn stiffness() -> f64 {
    THICK_M * (YOUNG / (12.0 * DENSITY * (1.0 - POISSON * POISSON))).sqrt()
}
fn weight() -> f64 {
    DENSITY * THICK_M
}

/// Shape `n` of a beam with free ends, `x` of 0..1 along it, with a mean square of 1. 0 and 1 are the beam moving and tilting as a whole.
fn beam(n: usize, x: f64) -> f64 {
    match n {
        0 => 1.0,
        1 => 3f64.sqrt() * (1.0 - 2.0 * x),
        _ => {
            // cosh b cos b = 1
            let mut b = (n as f64 - 0.5) * PI;
            for _ in 0..4 { b += (b.cos() - 1.0 / b.cosh()) / b.sin() }
            let (e, (s, c)) = ((-b).exp(), b.sin_cos());
            let d = 0.5 * (1.0 - e * e) - s * e;
            let k = (0.5 * (1.0 + e * e) - c * e) / d;
            (b * x).cos() - k * (b * x).sin() + 0.5 * (1.0 + k) * (-b * x).exp() + 0.5 * (c - s - e) / d * (b * (x - 1.0)).exp()
        }
    }
}
/// Warburton's three numbers for a plate's free edges (1954, table 1).
fn edge(n: usize) -> [f64; 3] {
    let g = n as f64 - 0.5;
    match n {
        0 => [0.0; 3],
        1 => [0.0, 0.0, 12.0 / (PI * PI)],
        2 => [1.506, 1.248, 5.017],
        _ => [g, g * g * (1.0 - 2.0 / (g * PI)), g * g * (1.0 + 6.0 / (g * PI))],
    }
}
/// The free plate's modes up to `top` Hz in order of frequency: the frequency, and the shape's height at the driver and at the two pickups.
/// Shapes are products of two beams', frequencies Warburton's (1954) for a plate that is free on all sides.
pub fn modes(top: f64) -> Vec<(f64, [f64; 3])> {
    let count = SIDES_M.map(|m| ((TAU * top / stiffness()).sqrt() * m / PI) as usize + 3);
    let at = |axis: usize| -> Vec<[f64; 3]> {
        (0..count[axis]).map(|n| [DRIVER, PICKUPS[0], PICKUPS[1]].map(|p| beam(n, p[axis] / SIDES_M[axis]))).collect()
    };
    let (along, down, aspect) = (at(0), at(1), SIDES_M[0] / SIDES_M[1]);
    let mut all = Vec::new();
    for (i, a) in along.iter().enumerate() {
        for (j, b) in down.iter().enumerate() {
            let ([gx, hx, jx], [gy, hy, jy]) = (edge(i), edge(j));
            let square = gx.powi(4) + (gy * aspect).powi(4) + 2.0 * aspect * aspect * (POISSON * hx * hy + (1.0 - POISSON) * jx * jy);
            let hz = stiffness() * PI / (2.0 * SIDES_M[0] * SIDES_M[0]) * square.sqrt();
            if (LOWEST_HZ..top).contains(&hz) { all.push((hz, std::array::from_fn(|k| a[k] * b[k]))) }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

/// What no formula here gives, and differs from one plate to the next.
pub struct Rest {
    /// The share of its energy that a bending wave loses in the steel itself, per radian.
    inner: f64,
    /// From about here on that no longer rises with the frequency.
    level_hz: f64,
    /// What the lowest modes lose, perhaps to the wires that hold the plate: per second, and up to about where.
    held: f64,
    held_hz: f64,
}
/// The plate of EMT's printed curves, which begin at 100 Hz without damper and ask for one number only; and the real one whose responses Greg Hopkins recorded. Its four are
/// fitted to its decay times from 40 Hz to 12.5 kHz. Below 125 Hz those are extrapolated: the recordings stop after 7 s.
pub const REST: [Rest; 2] = [
    Rest { inner: 0.91e-4, level_hz: f64::INFINITY, held: 0.0, held_hz: 1.0 },
    Rest { inner: 2.80e-4, level_hz: 11_800.0, held: 0.156, held_hz: 154.0 },
];

/// What plate 0 or 1 loses by itself, as the fall of its amplitude per second (6.9 over the decay time).
pub fn bare(hz: f64, which: usize) -> f64 {
    let rest = &REST[which];
    let w = TAU * hz;
    let warm = w * WARMS * w * WARMS_S / (1.0 + (w * WARMS_S).powi(2));
    // Maidanik: below the frequency where its waves are as fast as the air's, a plate sends out sound only from its edges. Two faces
    let critical = SOUND * SOUND / (TAU * stiffness());
    let p = (hz / critical).min(0.95).sqrt();
    let g = ((1.0 - p * p) * ((1.0 + p) / (1.0 - p)).ln() + 2.0 * p) / (1.0 - p * p).powf(1.5);
    let [a, b] = SIDES_M;
    let sound = 2.0 * AIR * SOUND / weight() * 2.0 * (a + b) / (a * b) * SOUND / critical / (4.0 * PI * PI) * g;
    0.5 * (warm + sound + rest.inner * w / (1.0 + (hz / rest.level_hz).powi(2)).sqrt()) + rest.held / (1.0 + (hz / rest.held_hz).powi(2))
}

// the damping plate: a thin sheet with air behind it. Its resistance and thickness are fitted to EMT's curves at 1 s and 2 s. Together they come to 210 rayl, half of
// the air's own 412; Kuhl's patent asks for a thin layer "in the order of" that
const RESISTS: f64 = 5.04e4;
const SHEET_M: f64 = 4.17e-3;
/// How near and how far the sheet goes. EMT's leaflet: to about 1/8 inch, and 30 times as far.
pub const GAP_M: [f64; 2] = [0.0035, 0.105];
/// Where it is for the longest sound, for either plate: EMT's curve without damper is matched at 47 mm, and the recorded one at its longest with the sheet all the way off.
pub const FAR_M: [f64; 2] = [0.047, GAP_M[1]];

/// What the porous sheet takes from the plate at this distance, in the same measure. The air between them moves with the plate's waves, which are too slow to leave it as sound;
/// where it goes through the sheet it rubs.
pub fn damped(hz: f64, gap: f64) -> f64 {
    let w = TAU * hz;
    let slow = w / stiffness();
    let across = |k2: C| (k2 + C(-slow, 0.0)).root().dying();
    // air in a porous stuff, after Allard and Champoux (1992)
    let x = AIR * hz / RESISTS;
    let heavy = r(AIR) + C(-0.0364 / (x * x), -0.1144 / x).root();
    let q = C(2.82 / (x * x), 24.9 / x).root();
    let springy = r(101_320.0) * (C(0.0, 29.64) + q) / (C(0.0, 21.17) + q);
    let (ka, ks) = (across(r((w / SOUND).powi(2))), across(r(w * w) * heavy / springy));
    let (air, sheet) = (r(w * AIR) / ka, r(w) * heavy / ks);
    // what one layer makes of what lies behind it
    let through = |own: C, behind: C, t: C| own * (behind + own * t) / (own + behind * t);
    let face = through(sheet, air, (ks * r(SHEET_M)).i_tan());
    0.5 * through(air, face, (ka * r(gap)).i_tan()).0 / weight()
}

fn farads(s: C, c: f64) -> C {
    ONE / (s * r(c))
}
fn beside(a: C, b: C) -> C {
    a * b / (a + b)
}
/// The valve amplifier V 54's way in, from its secondary to the driver's coil: one E 81 L, whose feedback through 40 k loses its treble in 70 nF. So it turns the treble up, by 17 dB in all.
pub fn into_plate(hz: f64) -> C {
    let s = C(0.0, TAU * hz);
    let low = beside(r(4e3), farads(s, 70e-9));
    let path = low + r(40e3) + farads(s, 0.5e-6);
    // the valve's 11 mA/V into the coil's 12.5 ohms, seen through 26 : 1, its own 300 k and the feedback's path
    let open = r(11e-3) / (r(1.0 / (26.0 * 26.0 * 12.5) + 1.0 / 300e3) + ONE / path);
    open / (ONE + open * low / path)
}
/// Its way out, from a pickup on: two EF 804 S whose feedback turns the bass up, and some treble; then an E 80 CC, whose second half loses
/// some treble in its own feedback and some bass in the 10 nF before it. Without its gain, which a knob inside the unit sets.
pub fn out_of_plate(hz: f64) -> C {
    let s = C(0.0, TAU * hz);
    let to_ground = ONE / (r(1e-3) + ONE / (r(200.0) + farads(s, 30e-9)) + s * r(1e-9));
    let back = beside(r(50e3), farads(s, 100e-12)) + beside(r(300e3) + farads(s, 0.1e-6), farads(s, 7e-9));
    let ideal = ONE + back / to_ground;
    // the two valves without feedback, about
    let gain = ideal / (ONE + ideal * r(1.0 / 25e3));
    let into = |ohms: f64, c: f64| r(ohms) / (r(ohms) + farads(s, c));
    // the pickup's own 500 pF and what lies across it, into 3 M; then the couplings
    gain * into(3e6, 1.83e-9) * into(1e6, 10e-9) * into(240e3, 10e-9) * into(100e3, 0.1e-6) / (ONE + s * r(500e3 * 30e-12))
}
/// The bass switch in front of it, 0 to 3: a capacitor into 50 k. These corners are 0.5 Hz (none), 91, 177 and 318 Hz.
pub const CUTS_HZ: [f32; 4] = [0.5, 90.9, 176.8, 318.3];

// Three numbers that no source gives, fitted to the middle of the field that EMT allows the whole unit's frequency response (manual, at 2 s): the coil's weight, and the pickup as a
// small weight on a spring that is pressed on the plate, its frequency and how sharp it is
const COIL_KG: f64 = 0.19e-3;
const PICKUP_HZ: f64 = 494.0;
const PICKUP_Q: f64 = 0.552;

/// From volts at the amplifier's first valve to volts at its output, for a plate that would answer a push with the same speed at every frequency.
pub fn round_the_plate(hz: f64) -> C {
    let w = TAU * hz;
    let drag = 8.0 * (stiffness() * weight() * stiffness() * weight()).sqrt();
    let coil = r(drag) / C(drag, w * COIL_KG);
    let own = TAU * PICKUP_HZ;
    let pickup = C(0.0, w) / C(own * own - w * w, w * own / PICKUP_Q);
    into_plate(hz) * coil * pickup * out_of_plate(hz)
}

/// The plate and its amplifier as modes, for `modal` at this sample rate. Each side has the level that makes pink noise at 2 s come out as loud as it went in.
pub fn heard(rate: f64) -> Vec<Mode> {
    let all = modes(HIGHEST_HZ.min(0.45 * rate));
    let round: Vec<C> = all.iter().map(|m| round_the_plate(m.0)).collect();
    let gap = gap_for(2.0, 0);
    // of a noise with a power of 1 over the hertz, and as much in each octave from 20 Hz to 20 kHz
    let power = |side: usize| all.iter().zip(&round).map(|((hz, at), c)| {
        let loss = bare(*hz, 0) + damped(*hz, gap);
        (at[0] * at[1 + side] * c.abs()).powi(2) / (8.0 * loss) / (hz * 1000f64.ln())
    }).sum::<f64>();
    let level = [0, 1].map(|side| 1.0 / (power(side).sqrt() * rate));
    all.iter().zip(&round).map(|((hz, at), c)| Mode { hz: *hz, loss: bare(*hz, 0) + damped(*hz, gap), gain: [0, 1].map(|side| { let g = at[0] * at[1 + side] * level[side]; [g * c.0, g * c.1] }) }).collect()
}

/// The lowest sound that a tail is reckoned for: the lowest A of a piano.
pub const DEEPEST_HZ: f64 = 27.5;
/// How long until every sound from there up has fallen by about 60 dB; the least measured was 57. It is reckoned to 72: a held low tone may swell by several dB after its end, when the few modes that it
/// drives fall out of step.
pub fn tail_s(gap: f64, which: usize) -> f64 {
    const PLACES: usize = 24;
    let slowest = (0..PLACES).map(|i| DEEPEST_HZ * (HIGHEST_HZ / DEEPEST_HZ).powf(i as f64 / (PLACES - 1) as f64)).map(|hz| bare(hz, which) + damped(hz, gap)).fold(f64::MAX, f64::min);
    4000f64.ln() / slowest
}

/// The distance at which a sound of 500 Hz takes this long to fall by 60 dB, as the scale on the unit says it.
pub fn gap_for(decay_s: f64, which: usize) -> f64 {
    let (mut near, mut far) = (GAP_M[0], FAR_M[which]);
    for _ in 0..40 {
        let middle = (near * far).sqrt();
        if 1000f64.ln() / (bare(500.0, which) + damped(500.0, middle)) < decay_s { near = middle } else { far = middle }
    }
    (near * far).sqrt()
}
