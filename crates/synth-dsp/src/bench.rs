//! For whoever builds a circuit: what every test of one needs, and the circuit as a netlist, to be simulated and compared with a drawing by `scripts/spice.py`.
//! `notes/building-an-effect.md` says when to use which. No plug-in calls any of it.
use crate::{
    circuit::{Circuit, GROUND, Node},
    folded::{POINTS, REACH},
    solver::{Curve, In, Out, Which},
    steps::Steps,
};
#[cfg(debug_assertions)]
use crate::steps::{MARGIN, search};
use std::{
    cell::RefCell,
    fmt::Write,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

/// The sample rates that hosts use.
const HOSTS: [f64; 12] = [8_000.0, 11_025.0, 16_000.0, 22_050.0, 32_000.0, 44_100.0, 48_000.0, 88_200.0, 96_000.0, 176_400.0, 192_000.0, 384_000.0];

/// Checks that `file` holds the code of the circuit that `make` builds for a sample rate, that this code serves at double every rate that a host uses, and that its divisors stay
/// clear of 0 and keep their signs with all that moves at either end: nothing looks at that while it plays. A debug build stops where a part moves further, or moves and nothing says how
/// far (`Steps::size`). With `WRITE=1` it writes the file. `from`: what to change instead of it.
#[track_caller]
pub fn code_is_current<const N: usize>(file: &str, from: &str, make: impl Fn(f64) -> Steps<N>) {
    code_is_current_for(file, from, [make]);
}
/// What `file` should hold.
pub(crate) fn code<const N: usize>(file: &str, from: &str, s: &Steps<N>) -> String {
    let home = if file.replace('\\', "/").contains("/synth-dsp/") { "crate" } else { "synth_dsp" };
    format!("//! Made from `{from}` by its test, with WRITE=1: change that instead.\nuse {home}::steps::{{Shape, Side, Written, sums::*}};\n\n{}", s.write())
}
/// The same for several circuits that one code serves, because only the values of their parts differ.
#[track_caller]
pub fn code_is_current_for<const N: usize, const K: usize>(file: &str, from: &str, makes: [impl Fn(f64) -> Steps<N>; K]) {
    let code = |s: &Steps<N>| code(file, from, s);
    #[cfg(debug_assertions)]
    let sound = makes.each_ref().map(|make| make(96_000.0).soundness());
    // some circuits that feed themselves have no order whose divisors keep their signs at every slope; then the solver's own doesn't either
    #[cfg(debug_assertions)]
    let enough = sound.iter().all(|(_, is, own)| is[1] >= MARGIN && (is[0] >= MARGIN || own[0] <= 0.0));
    if std::env::var_os("WRITE").is_some() {
        let first = makes[0](96_000.0);
        #[cfg(debug_assertions)]
        let first = if first.is_written() && enough { first } else { search(sound.iter().map(|s| s.0.clone()).collect(), || makes[0](96_000.0)) };
        return std::fs::write(file, code(&first)).unwrap();
    }
    let now = std::fs::read_to_string(file).unwrap_or_default().replace('\r', "");
    for make in &makes {
        assert!(now == code(&make(96_000.0)), "{file} is old: run scripts/written.py");
        for rate in HOSTS { assert!(make(2.0 * rate).is_written(), "{rate} Hz goes by the slow lists") }
    }
    #[cfg(debug_assertions)]
    {
        for (_, is, own) in &sound { println!("{file}: every divisor at least {:.1e} of the largest with what moves at either end, {:.1e} if its sign may go with the slopes; the solver's own order {:.1e} and {:.1e}", is[0], is[1], own[0], own[1]) }
        assert!(enough, "{file}: a divisor comes too near 0, or has another sign, with what moves at an end: run scripts/written.py");
    }
}

/// Checks a part that `made` hands out as copies: at each rate, and whatever became of the copies before it, each plays what one plays that came to rest by
/// itself, to the bit. `play` gives a part its input and returns its samples; the longer the more of its noise and its free-running oscillators is compared.
#[track_caller]
pub fn copies_are_fresh<T: Send>(rates: &[f32], alone: impl Fn(f32) -> T, copy: impl Fn(f32) -> T + Sync, play: impl Fn(&mut T) -> Vec<f32> + Sync) {
    for rate in rates {
        let (want, play) = (play(&mut crate::rested::anew(|| alone(*rate))), |part: &mut T| play(part).into_iter().map(f32::to_bits).collect::<Vec<_>>());
        let want: Vec<u32> = want.into_iter().map(f32::to_bits).collect();
        assert!(want.iter().any(|x| f32::from_bits(*x) != 0.0), "silence shows nothing");
        let (mut first, mut second) = (copy(*rate), copy(*rate));
        assert!(play(&mut first) == want, "{rate} Hz: the first copy");
        assert!(play(&mut first) != want, "{rate} Hz: it doesn't show whether a part has played before");
        assert!(play(&mut copy(*rate)) == want, "{rate} Hz: one made after another has played");
        assert!(play(&mut second) == want, "{rate} Hz: one that waited while another played");
        std::thread::scope(|s| {
            for both in [0, 1].map(|_| s.spawn(|| play(&mut copy(*rate)))) { assert!(both.join().unwrap() == want, "{rate} Hz: two at once") }
        });
    }
}

/// A stroke by hand: milliseconds, key, velocity.
pub type Stroke = (f64, u8, f32);
/// Checks a drum machine's strokes that are softer than its circuits know: whatever still rings, each is as loud as by itself, within 2 dB in its first 5 and 50 ms, and what rings stays within 1 dB, unless what differs is 100 dB below full scale.
/// `keys`: drums that share a circuit, or a drum twice. `hard`: the velocity of a stroke as the machine plays it, and softer ones. `every`: 10 to 300 ms apart, or only two of those. `play` gives so many
/// milliseconds at 48 kHz. Returns by how much the worst passage is off.
#[track_caller]
pub fn strokes_stand_alone(keys: &[[u8; 2]], hard: u8, softer: &[u8], every: bool, play: impl Fn(&[Stroke], f64) -> Vec<f32>) -> [f64; 2] {
    // it isn't heard, but while it lasts the noise runs on, so that it is the same in each passage whatever has gone to rest
    const NONE: f32 = 1e-5;
    // below full scale
    const UNHEARD_DB: f64 = -100.0;
    let (mut worst, mut wrong, mut rested) = ([0.0f64; 2], vec![], f64::NEG_INFINITY);
    for [first, second] in keys.iter().copied().chain(keys.iter().filter(|k| k[0] != k[1]).map(|k| [k[1], k[0]])) {
        for soft in softer {
            for volume in [[hard, *soft], [*soft, hard]].map(|v| v.map(|v| v as f32 / 127.0)) {
                for wait in if every { &[10, 20, 60, 125, 300][..] } else { &[20, 125] } {
                    let passage = |volume: [f32; 2]| play(&[(0.0, first, volume[0]), (0.0, first, NONE), (*wait as f64, second, volume[1]), (*wait as f64, second, NONE)], *wait as f64 + 50.0);
                    let [both, rings, comes] = [volume, [volume[0], NONE], [NONE, volume[1]]].map(passage);
                    assert!(rings.iter().chain(&comes).any(|y| *y != 0.0), "silence shows nothing");
                    for ms in [5, 50] {
                        let power = |y: &dyn Fn(usize) -> f32| 10.0 * ((wait * 48..(wait + ms) * 48).map(|i| (y(i) as f64).powi(2)).sum::<f64>() / (ms * 48) as f64 + 1e-12).log10();
                        let off = [power(&|i| both[i]) - power(&|i| rings[i] + comes[i]), power(&|i| both[i] - comes[i]) - power(&|i| rings[i])];
                        // a soft stroke rests as soon as nobody hears it
                        let missing = power(&|i| both[i] - comes[i] - rings[i]);
                        if missing < UNHEARD_DB { rested = rested.max(missing); continue }
                        for (w, x) in worst.iter_mut().zip(off) { *w = w.max(x.abs()) }
                        if off[0].abs() > 2.0 || off[1].abs() > 1.0 { wrong.push(format!("{first} and {wait} ms later {second}, {volume:.2?}, {ms} ms: {off:.1?} dB")) }
                    }
                }
            }
        }
    }
    println!("STAND ALONE: off by {:.2} dB, what rings by {:.2}; not counted: {rested:.0} dB and less", worst[0], worst[1]);
    assert!(wrong.is_empty(), "{} passages: {wrong:#?}", wrong.len());
    worst
}

/// Checks that a stroke at the moment of all-notes-off or soon after begins as by itself and cuts nothing short: what was told to end still fades. `play` as above, where key 0 is all notes off.
#[track_caller]
pub fn a_stroke_lets_the_last_one_end(keys: &[u8], play: impl Fn(&[Stroke], f64) -> Vec<f32>) {
    let mut wrong = vec![];
    for key in keys {
        for wait in [0.0, 1.0, 3.0] {
            let passage = |[was, is]: [f32; 2]| play(&[(0.0, *key, was), (30.0, 0, 0.0), (30.0 + wait, *key, is)], 80.0);
            let [both, ends, comes] = [[0.78, 0.78], [0.78, 1e-5], [1e-5, 0.78]].map(passage);
            let from = ((30.0 + wait) * 48.0) as usize;
            let most = |y: &dyn Fn(usize) -> f32| (from..both.len()).fold(0.0f32, |m, i| m.max(y(i).abs()));
            let off = most(&|i| both[i] - ends[i] - comes[i]) / most(&|i| comes[i]);
            if off.is_nan() || off > 0.03 { wrong.push(format!("{key}, {wait} ms after: {off:.3} of its height")) }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Strokes by hand for a drum machine's circuits: milliseconds, drum, loudness.
type Hands<D> = Vec<(f64, D, f32)>;
/// Loudnesses from 1 down to a twentieth, each apart from all before by more than what shares a copy: a stroke into a circuit that still rings is another sound, as on the original, and that isn't
/// asked here.
struct Loud { seed: u32, been: Vec<f32> }
impl Loud {
    fn next(&mut self) -> f32 {
        loop {
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let l = ((20.0 + (self.seed >> 16) as f32 / 65536.0 * 69.0) / 90.0).powi(2);
            if self.been.iter().all(|b| (20.0 * (l / b).log10()).abs() > 0.6) { self.been.push(l); return l }
        }
    }
    fn anew(&mut self) { self.been.clear() }
}
/// What a passage lacks where copies had to give way.
struct Lacks {
    /// The most that is missing in 10 ms, in dB of what sounds there.
    share: f64,
    /// The largest step in what is missing, as a share of the largest in all.
    steps: f64,
    /// Of each stroke's own sound in its first 30 ms the least that is there, whatever else is missing.
    left: f64,
    /// By how many dB all that sounds in such 30 ms is off.
    off: f64,
}
/// `make`: a machine at 96 kHz with so many copies.
fn lacks<K: Clone, D: Copy>(copies: usize, strokes: &[(f64, D, f32)], make: &impl Fn(usize) -> K, hit: &impl Fn(&mut K, D, f32), next: &impl Fn(&mut K) -> f32) -> Lacks {
    const FIRST: usize = 2880;
    let at = |ms: f64| (ms * 96.0).round() as usize;
    let (mut has, mut all) = (make(copies), make(strokes.len() + 2));
    // for each stroke that has just begun both machines without it. It is there, but so soft that only the noise runs on and the same copy gives way
    let mut without: Vec<(usize, [K; 2], [f64; 4])> = vec![];
    let (mut want, mut gone) = (vec![], vec![]);
    let (mut left, mut off) = (1.0f64, 0.0f64);
    for i in 0..at(strokes.last().unwrap().0 + 60.0) {
        for (from, d, loud) in strokes {
            if at(*from) != i { continue }
            for m in without.iter_mut().flat_map(|w| &mut w.1) { hit(m, *d, *loud) }
            let mut both = [all.clone(), has.clone()];
            for m in &mut both { hit(m, *d, 1e-5) }
            without.push((i, both, [0.0; 4]));
            hit(&mut has, *d, *loud);
            hit(&mut all, *d, *loud);
        }
        let (y, x) = (next(&mut has) as f64, next(&mut all) as f64);
        for (_, [all, has], sums) in &mut without {
            let (own, here) = (x - next(all) as f64, y - next(has) as f64);
            for (sum, a) in sums.iter_mut().zip([own * own, own * here, x * x, y * y]) { *sum += a }
        }
        without.retain(|(from, _, [own, here, x, y])| {
            if i - from < FIRST { return true }
            left = left.min(here / own);
            off = off.max((10.0 * (y / x).log10()).abs());
            false
        });
        want.push(x);
        gone.push(x - y);
    }
    let power = |y: &[f64]| y.chunks_exact(960).map(|y| y.iter().map(|y| y * y).sum::<f64>()).collect::<Vec<_>>();
    let (lost, sound) = (power(&gone), power(&want));
    let top = sound.iter().fold(0.0, |m: f64, x| m.max(*x));
    let step = |y: &[f64]| y.windows(2).fold(0.0f64, |m, y| m.max((y[1] - y[0]).abs()));
    let share = 10.0 * lost.iter().zip(&sound).filter(|(_, a)| **a > 1e-3 * top).fold(1e-12, |m: f64, (g, a)| m.max(g / a)).log10();
    Lacks { share, steps: step(&gone) / step(&want), left, off }
}
/// What `played_by_hand` allows to be missing, as `Lacks` has it: in patterns, and in rolls of the low drums and of the others.
pub struct Allowed { pub patterns: [f64; 3], pub low: [f64; 3], pub others: [f64; 3] }
/// Plays a drum machine as hands do, with the copies of its circuits that it has and with one for each stroke, and checks what is missing where one had to give way: in sixteenths of a hi-hat at 120 and
/// 180 beats a minute over a ringing cymbal, with low drums on the beat, and in rolls 60 ms apart. Nowhere may there be a step larger than the strokes' own. `others` are only rolled.
#[track_caller]
pub fn played_by_hand<K: Clone, D: Copy + std::fmt::Debug>(
    copies: usize, [hat, cymbal]: [D; 2], low: &[D], others: &[D], allowed: &Allowed, make: impl Fn(usize) -> K, hit: impl Fn(&mut K, D, f32), next: impl Fn(&mut K) -> f32,
) {
    let mut loud = Loud { seed: 9, been: vec![] };
    let mut passages: Vec<(String, &[f64; 3], Hands<D>)> = vec![];
    for beats in [120.0, 180.0] {
        let sixteenth = 15e3 / beats;
        loud.anew();
        let mut all: Hands<D> = vec![(0.0, cymbal, 1.0)];
        for i in 0..12 {
            all.push((i as f64 * sixteenth, hat, loud.next()));
            // two at once, which share a circuit in some machines
            if i % 4 == 0 { all.extend([0, 1].map(|k| (i as f64 * sixteenth, low[(i / 4 + k) % low.len()], loud.next()))) }
        }
        passages.push((format!("sixteenths at {beats}"), &allowed.patterns, all));
    }
    for (d, allows) in low.iter().map(|d| (*d, &allowed.low)).chain([hat, cymbal].iter().chain(others).map(|d| (*d, &allowed.others))) {
        loud.anew();
        passages.push((format!("a roll of {d:?}"), allows, (0..12).map(|i| (i as f64 * 60.0, d, loud.next())).collect()));
    }
    within(copies, &passages, make, hit, next);
}
/// Lets so many strokes ring as there are copies, and then strikes two drums that share a circuit, 0, 1, 3 and 6 ms apart, a soft one and a loud one in either order: neither may be missing. At least `left`
/// of each has to be there in its first 30 ms, and all that sounds may be off by `off` dB.
#[track_caller]
pub fn strokes_fall_together<K: Clone, D: Copy + std::fmt::Debug>(
    copies: usize, pairs: &[[D; 2]], [left, off]: [f64; 2], make: impl Fn(usize) -> K, hit: impl Fn(&mut K, D, f32), next: impl Fn(&mut K) -> f32,
) {
    let allows = [0.0, left, off];
    let mut passages: Vec<(String, &[f64; 3], Hands<D>)> = vec![];
    for [a, b] in pairs.iter().flat_map(|[a, b]| [[*a, *b], [*b, *a]]) {
        for volume in [[0.47, 0.11], [0.11, 0.47]] {
            for apart in [0.0, 1.0, 3.0, 6.0] {
                let mut all: Hands<D> = (0..copies).map(|i| (i as f64 * 60.0, [a, b][i % 2], [0.085, 0.14, 0.23, 0.37][i % 4])).collect();
                let from = copies as f64 * 60.0;
                all.extend([(from, a, volume[0]), (from + apart, b, volume[1])]);
                passages.push((format!("{a:?} at {:.2} and {apart} ms later {b:?} at {:.2}", volume[0], volume[1]), &allows, all));
            }
        }
    }
    within(copies, &passages, make, hit, next);
}
#[track_caller]
fn within<K: Clone, D: Copy>(copies: usize, passages: &[(String, &[f64; 3], Hands<D>)], make: impl Fn(usize) -> K, hit: impl Fn(&mut K, D, f32), next: impl Fn(&mut K) -> f32) {
    let mut wrong = vec![];
    for (name, [most, least, far], strokes) in passages {
        let Lacks { share, steps, left, off } = lacks(copies, strokes, &make, &hit, &next);
        println!("BY HAND, {copies} copies, {name}: {share:.0} dB of what sounds is missing in the worst 10 ms, in steps of {steps:.3} of the strokes' own; of each stroke at least {:.0} % is there, and 30 ms are off by {off:.1} dB", 100.0 * left);
        if share > *most || steps > 1.0 || left < *least || off > *far { wrong.push(name) }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Volts of the first harmonics that a sine of `volts` comes out with, over half a second after `settle` seconds. `hz` has to be a multiple of 2.
pub fn harmonics<const M: usize>(rate: f64, hz: f64, volts: f64, settle: f64, mut next: impl FnMut(f64) -> f64) -> [f64; M] {
    let (from, to) = ((settle * rate) as usize, ((settle + 0.5) * rate) as usize);
    let mut sums = [[0.0f64; 2]; M];
    for i in 0..to {
        let turn = std::f64::consts::TAU * (hz * i as f64 / rate).fract();
        let y = next(volts * turn.sin());
        if i < from { continue }
        // each harmonic's turn is the last one's and one more
        let (one, mut now) = (turn.sin_cos(), (0.0, 1.0));
        for sum in &mut sums {
            now = on(now, one);
            *sum = [sum[0] + y * now.0, sum[1] + y * now.1];
        }
    }
    sums.map(|[a, b]| 2.0 * a.hypot(b) / (to - from) as f64)
}
/// The sine and cosine of two angles together.
#[inline(always)]
fn on((s, c): (f64, f64), (t, d): (f64, f64)) -> (f64, f64) { (s * d + c * t, c * d - s * t) }

/// Like `harmonics`, only the first and for several sines at once: volts that each comes out with. For a circuit that bends nothing at so few `volts`, which then
/// does to each what it does to it alone. Each of `hz` has to be a multiple of 2.
pub fn answers<const N: usize>(rate: f64, hz: [f64; N], volts: f64, settle: f64, mut next: impl FnMut(f64) -> f64) -> [f64; N] {
    let (from, to, half) = ((settle * rate) as usize, ((settle + 0.5) * rate) as usize, (0.5 * rate) as usize);
    // in half a second each goes round a whole number of times, so a circle with that many places has all their sines
    let circle: Vec<(f64, f64)> = (0..half).map(|i| (std::f64::consts::TAU * i as f64 / half as f64).sin_cos()).collect();
    let mut places = [0; N];
    let steps = hz.map(|hz| { assert!(hz % 2.0 == 0.0 && hz < 0.5 * rate); (hz / 2.0) as usize });
    let mut sums = [[0.0f64; 2]; N];
    for i in 0..to {
        let turns = places.map(|at| circle[at]);
        let y = next(volts * turns.iter().map(|t| t.0).sum::<f64>());
        for (at, step) in places.iter_mut().zip(steps) { *at += step; if *at >= half { *at -= half } }
        if i < from { continue }
        for (sum, (s, c)) in sums.iter_mut().zip(turns) { *sum = [sum[0] + y * s, sum[1] + y * c]; }
    }
    sums.map(|[a, b]| 2.0 * a.hypot(b) / (to - from) as f64)
}

/// How much of each of `hz` is in `y`, under a window that is a whole cosine long, as the size of the sum over its samples: to be held against another's.
pub fn heard(y: &[f32], sr: f64, hz: &[f64]) -> Vec<f64> {
    const AT_ONCE: usize = 8;
    let turn = |x: f64| (std::f64::consts::TAU * x).sin_cos();
    let soft: Vec<f64> = y.iter().enumerate().map(|(i, x)| *x as f64 * (0.5 - 0.5 * turn(i as f64 / y.len() as f64).1)).collect();
    hz.chunks(AT_ONCE).flat_map(|hz| {
        let one: [(f64, f64); AT_ONCE] = std::array::from_fn(|k| turn(hz.get(k).unwrap_or(&0.0) / sr));
        let (mut now, mut sums) = ([(0.0, 1.0); AT_ONCE], [[0.0f64; 2]; AT_ONCE]);
        for x in &soft {
            for k in 0..AT_ONCE {
                sums[k] = [sums[k][0] + x * now[k].0, sums[k][1] + x * now[k].1];
                now[k] = on(now[k], one[k]);
            }
        }
        sums.into_iter().take(hz.len()).map(|[a, b]| a.hypot(b))
    }).collect()
}

/// How the gain of a compressor moves, in dB for each whole turn of a tone that jumps from one level to another: `volts` and `seconds` are of both. What `harmonics`
/// gives at several levels is its static curve, and its distortion at each depth; this is its attack and its release, with `reached`.
pub fn jump(rate: f64, hz: f64, volts: [f64; 2], seconds: [f64; 2], mut next: impl FnMut(f64) -> f64) -> [Vec<f64>; 2] {
    let turn = (rate / hz).round() as usize;
    let w = std::f64::consts::TAU / turn as f64;
    [0, 1].map(|part| {
        (0..(seconds[part] * rate) as usize / turn).map(|_| {
            let (a, b) = (0..turn).fold((0.0, 0.0), |(a, b), i| {
                let (s, c) = (w * i as f64).sin_cos();
                let y = next(volts[part] * s);
                (a + y * s, b + y * c)
            });
            20.0 * (2.0 * a.hypot(b) / (turn as f64 * volts[part])).log10()
        }).collect()
    })
}
/// After how many of its steps a curve has gone this share of the way from `from` to where it ends.
pub fn reached(curve: &[f64], from: f64, share: f64) -> usize {
    let to = *curve.last().unwrap();
    curve.iter().position(|y| (y - from) / (to - from) >= share).unwrap()
}

/// For a table of `folded`: where the wave `y` folds within `near`, as a height, and both of its sides at the table's heights, each going on past the fold. `y` has `fine` places
/// for the ramp's height, and the ramp starts at `below`. The fold itself is a little soft in a circuit, where a transistor runs out of volts, and sharp in the table.
pub fn folded(y: &[f64], near: std::ops::Range<usize>, below: usize, fine: usize) -> (f64, [[f64; POINTS]; 2]) {
    // places next to the fold that are left out: a hundredth of the ramp
    const SOFT: usize = 6;
    /// A line through what is solved on one side of the fold, bent as that is, on past the fold.
    fn beyond(y: &[f64], from: usize, back: i64, at: f64) -> f64 {
        const APART: i64 = 10;
        let p: [f64; 4] = std::array::from_fn(|i| y[(from as i64 + back * APART * i as i64) as usize]);
        // Newton's cubic, and no further by it than as far again; then straight on
        let cubic = |x: f64| p[0] + x * (p[0] - p[1]) + x * (x + 1.0) / 2.0 * (p[0] - 2.0 * p[1] + p[2]) + x * (x + 1.0) * (x + 2.0) / 6.0 * (p[0] - 3.0 * p[1] + 3.0 * p[2] - p[3]);
        let (x, far) = ((at - from as f64) / (-back * APART) as f64, 3.0);
        if x <= far { cubic(x) } else { cubic(far) + (x - far) * (cubic(far) - cubic(far - 0.1)) / 0.1 }
    }
    let bend = |i: usize| (y[i + 1] - 2.0 * y[i] + y[i - 1]).abs();
    let sharp = near.max_by(|a, b| bend(*a).total_cmp(&bend(*b))).unwrap();
    let (low, high) = (sharp - SOFT, sharp + SOFT);
    let gap = |x: f64| beyond(y, low, -1, x) - beyond(y, high, 1, x);
    // both lines cross close by
    let (mut a, mut b) = (sharp as f64 - 30.0, sharp as f64 + 30.0);
    assert!(gap(a) * gap(b) < 0.0, "they don't cross round {sharp}");
    for _ in 0..50 { let m = 0.5 * (a + b); if gap(a) * gap(m) <= 0.0 { b = m } else { a = m } }
    let side = |right: bool| std::array::from_fn(|i| {
        let x = below as f64 + REACH as f64 * i as f64 / (POINTS - 1) as f64 * fine as f64;
        let whole = (x as usize).min(y.len() - 2);
        let there = y[whole] + (y[whole + 1] - y[whole]) * (x - whole as f64);
        match right {
            false => if x <= low as f64 { there } else { beyond(y, low, -1, x) },
            true => if x >= high as f64 { there } else { beyond(y, high, 1, x) },
        }
    });
    ((0.5 * (a + b) - below as f64) / fine as f64, [side(false), side(true)])
}

/// Writes a netlist where `scripts/spice.py` asked for it. Without it a test that calls this only checks that the netlist can be made.
pub fn hand_over(netlist: &str) {
    if let Some(file) = std::env::var_os("NETLIST") { std::fs::write(file, netlist).unwrap() }
}

/// What `scripts/fxmatch.py` wants to hear: so many samples a second, and where the knobs are.
pub struct Job {
    pub rate: f64,
    knobs: Vec<(String, Vec<f64>)>,
    asked: RefCell<Vec<String>>,
}
impl Job {
    fn read(text: &str) -> Self {
        let mut lines = text.lines();
        let numbers = |x: &str| x.split_whitespace().map(|x| x.parse().unwrap()).collect::<Vec<f64>>();
        let rate = numbers(lines.next().unwrap())[0];
        Self { rate, knobs: lines.filter_map(|l| l.split_once(' ')).map(|(name, x)| (name.into(), numbers(x))).collect(), asked: Default::default() }
    }
    /// A knob that is a list of numbers.
    pub fn knobs<const N: usize>(&self, name: &str) -> [f64; N] {
        self.asked.borrow_mut().push(name.into());
        let (_, x) = self.knobs.iter().find(|k| k.0 == name).unwrap_or_else(|| panic!("the setting has no {name}"));
        x[..].try_into().unwrap_or_else(|_| panic!("{name} is {} numbers, not {N}", x.len()))
    }
    pub fn knob(&self, name: &str) -> f64 {
        self.knobs::<1>(name)[0]
    }
}
/// Plays what `scripts/fxmatch.py` asks for, up to six sounds at a time: `make` builds the circuit at rest for a job, and what it returns gets volts and gives volts.
/// Without that script a test that calls this does nothing.
pub fn play<F: FnMut(f64) -> f64>(make: impl Fn(&Job) -> F + Sync) {
    if let Some(folder) = std::env::var_os("PLAY") { play_all(Path::new(&folder), &make) }
}
fn play_all<F: FnMut(f64) -> f64>(folder: &Path, make: &(impl Fn(&Job) -> F + Sync)) {
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let file = |kind: &str| folder.join(format!("{i}.{kind}"));
                    let Ok(text) = std::fs::read_to_string(file("job")) else { return };
                    let job = Job::read(&text);
                    let mut circuit = make(&job);
                    // a knob that does nothing here would pass for one that changes nothing
                    for (name, _) in &job.knobs { assert!(job.asked.borrow().contains(name), "ours has no knob {name}") }
                    let sound = std::fs::read(file("in")).unwrap();
                    let out: Vec<u8> = sound.chunks_exact(8).flat_map(|x| circuit(f64::from_le_bytes(x.try_into().unwrap())).to_le_bytes()).collect();
                    std::fs::write(file("out"), out).unwrap();
                }
            });
        }
    });
}

impl Circuit {
    /// Another size for a part, before anything is built from the circuit.
    pub fn resize(&mut self, which: Which, size: f64) {
        self.bends[which].size = size;
    }
    /// The circuit for ngspice, just as the solver has it: the same parts and the same curves, so what then differs is the solving. `given`: what the inputs
    /// are at rest; the first also carries the sound (`AC 1`). The lines with `*part` say
    /// which nodes its transistors (collector, base, emitter) and diodes are at, and their models.
    pub fn netlist(&self, inputs: &[In], outputs: &[Out], given: &[f64]) -> String {
        const VT: f64 = 0.02585;
        assert_eq!(inputs.len(), given.len());
        let name = |n: Node| if n == GROUND { "0".into() } else { format!("n{n}") };
        let mut t = format!("* made by Circuit::netlist\n.options temp={0:.5} tnom={0:.5}\n", VT / 8.617333262e-5 - 273.15);
        macro_rules! line { ($($x:tt)*) => { writeln!(t, $($x)*).unwrap() } }
        for (i, (input, x)) in inputs.iter().zip(given).enumerate() {
            let sound = if i == 0 { " AC 1" } else { "" };
            match input { In::Volts(n) => line!("V{i} {} 0 DC {x}{sound}", name(*n)), In::Amps(n) => line!("I{i} 0 {} DC {x}{sound}", name(*n)) }
        }
        for s in self.sources.iter().filter(|s| !inputs.iter().any(|i| matches!(i, In::Volts(n) if n == *s))) { line!("V_{s} {} 0 0", name(*s)) }
        for (i, (a, b, g)) in self.resistors.iter().enumerate() { line!("R{i} {} {} {:.7e}", name(*a), name(*b), 1.0 / g) }
        for (i, (a, b, farads)) in self.capacitors.iter().enumerate() {
            if !self.inductors.iter().any(|l| l.3 == i) { line!("C{i} {} {} {farads:.7e}", name(*a), name(*b)) }
        }
        for (i, (a, b, henries, _)) in self.inductors.iter().enumerate() { line!("L{i} {} {} {henries:.7e}", name(*a), name(*b)) }
        // those that make up a coil are in it already
        let coil = |n: Node| self.inductors.iter().any(|l| self.capacitors[l.3].0 == n);
        for (i, (b, k, e, gm)) in self.transistors.iter().enumerate().filter(|(_, x)| !coil(x.0) && !coil(x.1)) {
            line!("G{i} {} {} {} {} {gm:.7e}", name(*k), name(*e), name(*b), name(*e));
        }
        for (i, (plus, minus, out)) in self.amplifiers.iter().enumerate() {
            if minus == out { line!("E{i} {} 0 {} 0 1", name(*out), name(*plus)) } else { line!("E{i} {} 0 {} {} 1e7", name(*out), name(*plus), name(*minus)) }
        }
        for (i, bend) in self.bends.iter().enumerate() {
            let ((p, m), size) = (bend.across, bend.size);
            let across = format!("v({},{})", name(p), name(m));
            let shape = match bend.curve {
                Curve::Swept => { line!("R_{i} {} {} {:.7e}", name(p), name(m), 1.0 / size); continue }
                Curve::Diode(volts) => {
                    // a junction of its own that sees the same volts, so that ngspice can go up it as it does up any
                    line!("E_{i} x{i} 0 {} {} 1\nV__{i} x{i} y{i} 0\nD_{i} y{i} 0 junction{i}\n.model junction{i} D(IS={size:.7e} N={:.7})", name(p), name(m), volts / VT);
                    for (k, (from, to, x)) in bend.flows.iter().enumerate() { line!("F_{i}_{k} {} {} V__{i} {x:.7e}", name(*from), name(*to)) }
                    continue;
                }
                Curve::Pair(volts) | Curve::Mean(volts, _) => format!("tanh({across}/{volts:.7e})"),
                Curve::Square(more) => format!("max({across}+{more:.7e},0)^2"),
                // without e to a large number, which ngspice can't take
                Curve::Valve(volts, early, power) => {
                    let u = format!("(({across}+{early:.7e})/{volts:.7e})");
                    format!("({volts:.7e}*(max({u},0)+ln(1+exp(-abs({u})))))^{power:.7e}")
                }
                Curve::Limit(volts) => format!("max(1+({across}/{volts:.7e}-1)*50,0)^2"),
            };
            for (k, (from, to, x)) in bend.flows.iter().enumerate() {
                line!("B_{i}_{k} {} {} I={:.7e}*{shape}", name(*from), name(*to), x * size);
            }
        }
        for (kind, nodes, model) in &self.known { line!("*part {kind} {} {model}", nodes.iter().map(|n| name(*n)).collect::<Vec<_>>().join(" ")) }
        for o in outputs {
            match o { Out::Volts(a, b) => line!("*out v({},{})", name(*a), name(*b)), Out::Amps(s) => line!("*out amperes from {}", name(*s)) }
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_netlist_has_every_part() {
        let mut c = Circuit::default();
        let (input, a, b, k, e) = (c.source(), c.node(), c.node(), c.node(), c.node());
        c.resistor(input, a, 1e3);
        c.inductor(a, b, 0.5);
        c.capacitor(b, GROUND, 1e-6);
        c.npn(b, k, e, 1e-14, 100.0, 2.0);
        c.pnp(b, GROUND, e, 1e-14, 100.0, 2.0);
        c.diode(e, GROUND, 1e-9, 0.05);
        let which = c.swept(k, GROUND, 1e3);
        c.resize(which, 1e-4);
        c.op_amp(b, a, e, 1e6, 5e5, 10.0);
        let t = c.netlist(&[In::Volts(input)], &[Out::Volts(b, GROUND)], &[2.0]);
        println!("{t}");
        for line in ["V0 n0 0 DC 2 AC 1", "L0 n1 n2 5.0000000e-1", "*part npn n3 n2 n4 is=1.0000000e-14 bf=100", "*part pnp 0 n2 n4 is=1.0000000e-14 bf=100", "*part diode n4 0 is=1.0000000e-9 n=1.9342360", "R_5 n3 0 1.0000000e4", "E0 n4 0 n6 0 1", "*out v(n2,0)"] {
            assert!(t.lines().any(|l| l == line), "{line}");
        }
        // neither the coil's own capacitor nor what drives it
        assert!(t.lines().filter(|l| l.starts_with('C')).count() == 2 && !t.lines().any(|l| l.starts_with('G')) && !t.contains("n5 "));
    }
    /// A curve whose harmonics are known.
    #[test]
    fn harmonics_are_volts() {
        let [first, second, third] = harmonics(48_000.0, 1000.0, 0.5, 0.1, |x| x + x * x * x);
        // sin^3 = (3 sin - sin 3) / 4
        assert!((first - (0.5 + 0.125 * 0.75)).abs() < 1e-9 && second < 1e-9 && (third - 0.125 * 0.25).abs() < 1e-9);
    }
    /// A part whose copies still share what changes, as an edited circuit would be that is the kept one too, is noticed.
    #[test]
    #[should_panic(expected = "one made after another has played")]
    fn copies_that_share_what_they_change_are_caught() {
        use std::sync::{Arc, Mutex};
        static MADE: crate::made::Made<Arc<Mutex<f32>>> = crate::made::Made::new();
        let make: fn(f32) -> Arc<Mutex<f32>> = |rate| Arc::new(Mutex::new(rate));
        copies_are_fresh(&[48e3], make, |rate| MADE.at(rate, make), |part| { let mut x = part.lock().unwrap(); *x += 1.0; vec![*x] });
    }
    /// Several sines at once come out of a filter as each alone, and what is heard of a sound is the same as summed one by one.
    #[test]
    fn at_once_is_as_one_by_one() {
        let rate = 48_000.0;
        let filter = || { let mut y = 0.0; move |x: f64| { y += 0.1 * (x - y); y } };
        let tones = [30.0, 1000.0, 8002.0, 23_998.0];
        for (hz, all) in tones.into_iter().zip(answers(rate, tones, 0.1, 0.5, filter())) {
            let [alone] = harmonics(rate, hz, 0.1, 0.5, filter());
            assert!((all / alone - 1.0).abs() < 1e-9, "{hz} Hz: {all}, {alone} alone");
        }
        let (mut noise, n) = (crate::Noise::new(3), 48_000);
        let y: Vec<f32> = (0..n).map(|i| (std::f64::consts::TAU * 441.7 * i as f64 / rate).sin() as f32 + 1e-3 * noise.next()).collect();
        let tones: Vec<f64> = (1..20).map(|i| 441.7 * i as f64).collect();
        for (hz, heard) in tones.iter().zip(heard(&y, rate, &tones)) {
            let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| {
                let w = *x as f64 * (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos());
                let (s, c) = (std::f64::consts::TAU * hz * i as f64 / rate).sin_cos();
                (a + w * s, b + w * c)
            });
            assert!((heard - a.hypot(b)).abs() < 1e-7, "{hz} Hz: {heard}, {} one by one", a.hypot(b));
        }
    }
    /// A gain that goes from 1 to a half in 10 ms, as a capacitor does.
    #[test]
    fn a_jump_shows_how_the_gain_moves() {
        let (mut gain, mut loud) = (1.0f64, 0.0f64);
        let [before, after] = jump(48_000.0, 4000.0, [0.1, 1.0], [0.05, 0.1], |x| {
            loud = loud.max(x.abs());
            if loud > 0.5 { gain += (0.5 - gain) / 480.0 }
            x * gain
        });
        assert!(before.iter().all(|g| g.abs() < 1e-9) && (after.last().unwrap() + 6.02).abs() < 0.01);
        // 63 % of the way in dB is 71 % of the way in volts, which takes 1.24 times as long as 63 %
        assert!((reached(&after, 0.0, 0.632) as i32 - 49).abs() <= 2, "{}", reached(&after, 0.0, 0.632));
    }
    /// A drum that turns down what rings along with a new stroke fails, and one whose strokes only add up passes.
    #[test]
    fn strokes_that_disturb_each_other_are_found() {
        let drum = |shares: bool| move |strokes: &[Stroke], ms: f64| -> Vec<f32> {
            let (mut rings, mut loud) = ([0.0f64; 4], [1.0f64; 4]);
            (0..(ms * 48.0) as usize).map(|i| {
                for (k, (at, _, v)) in strokes.iter().enumerate() { if i == (at * 48.0) as usize { (rings[k], loud[k]) = (1.0, *v as f64); if shares && *v > 1e-4 { loud = [*v as f64; 4] } } }
                for r in &mut rings { *r *= 0.9998 }
                (rings.iter().zip(loud).map(|(r, l)| r * l).sum::<f64>() * (i as f64 / 5.0).sin()) as f32
            }).collect()
        };
        assert!(strokes_stand_alone(&[[1, 2], [1, 1]], 127, &[10, 64], true, drum(false)).iter().all(|x| *x < 0.1));
        assert!(std::panic::catch_unwind(|| strokes_stand_alone(&[[1, 2]], 127, &[10], false, drum(true))).is_err());
    }
    #[test]
    fn it_plays_what_was_asked_for() {
        let folder = std::env::temp_dir().join(format!("bench-play-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for i in 0..8 {
            std::fs::write(folder.join(format!("{i}.job")), format!("48000.0\ngain {i}\nohms 1 2.5\n")).unwrap();
            std::fs::write(folder.join(format!("{i}.in")), [1.0f64, -0.5].map(f64::to_le_bytes).concat()).unwrap();
        }
        let make = |job: &Job| {
            let (gain, [_, more]) = (job.knob("gain"), job.knobs::<2>("ohms"));
            move |x: f64| x * gain + more
        };
        play_all(&folder, &make);
        assert_eq!(std::fs::read(folder.join("7.out")).unwrap(), [9.5f64, -1.0].map(f64::to_le_bytes).concat());
        // one that doesn't ask for `ohms`
        let hook = std::panic::catch_unwind(|| play_all(&folder, &|job: &Job| { let gain = job.knob("gain"); move |x: f64| x * gain }));
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(hook.is_err());
    }
}
