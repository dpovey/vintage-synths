//! What rest mustn't change, in every effect: bursts with pauses in which it goes to rest, and in which its knobs and its switch move.
use super::*;
use crate::Noise;
use std::f32::consts::TAU;

/// A burst of noise and a tone that comes up within 3 ms from nothing, as a soft note does; another at each side.
fn burst(sr: f32, seed: u32) -> [Vec<f32>; 2] {
    let mut noise = Noise::new(seed);
    let x: Vec<[f32; 2]> = (0..(0.1 * sr) as usize).map(|i| {
        let t = i as f32 / sr;
        let (loud, tone) = ((t / 0.003).min(1.0).powi(3), 0.2 * (TAU * 233.0 * t).sin());
        [loud * (tone + 0.1 * noise.next()), loud * (0.8 * tone + 0.1 * noise.next())]
    }).collect();
    [0, 1].map(|k| x.iter().map(|x| x[k]).collect())
}
/// Every knob so far of its way.
fn all(info: &Info, far: f32) -> Vec<f32> {
    info.knobs.iter().map(|k| { let x = k.min + (k.max - k.min) * far.powf(k.power); if k.unit == Unit::Step { x.round() } else { x } }).collect()
}

/// The same, with each switch that has steps nearly at one end or the other, so that it moves between any two of these.
fn apart(info: &Info, far: f32) -> Vec<f32> {
    let steps = all(info, if far < 0.5 { 0.2 } else { 0.8 });
    info.knobs.iter().zip(all(info, far)).zip(steps).map(|((k, x), step)| if k.unit == Unit::Step { step } else { x }).collect()
}

/// What happens at a sample.
enum Do {
    /// The switch and the knobs are moved.
    Set(bool, Vec<f32>),
    /// It takes the silence for so many samples longer than it is, or a compressor would want half a minute.
    Skip(usize),
}
struct Score {
    x: [Vec<f32>; 2],
    /// What came out of it, in blocks of up to 480.
    y: [Vec<f32>; 2],
    events: Vec<(usize, Do)>,
    /// How often it goes to rest.
    rests: usize,
}
impl Score {
    /// A burst; rest, in which everything moves from `a` to `b`; a burst; rest, in which it is switched off and on again and all moves back; a burst.
    fn new(info: &Info, sr: f32, a: &[f32], b: &[f32]) -> Self {
        let mut it = Self { x: [vec![], vec![]], y: [vec![], vec![]], events: vec![(0, Do::Set(true, a.to_vec()))], rests: 0 };
        let mut s = Slot::new(info, sr);
        it.add(&mut s, true, a, burst(sr, 3));
        it.pause(&mut s, sr, a, 211);
        it.set(true, b);
        it.add(&mut s, true, b, silence((0.07 * sr) as usize + 101));
        it.add(&mut s, true, b, burst(sr, 4));
        it.pause(&mut s, sr, b, 57);
        for (on, v, n) in [(false, b, 0.11), (true, a, 0.31)] {
            it.set(on, v);
            it.add(&mut s, on, v, silence((n * sr) as usize + 13));
        }
        it.add(&mut s, true, a, burst(sr, 5));
        it
    }
    /// The same with no time to rest.
    fn without_rests(info: &Info, sr: f32, a: &[f32], b: &[f32]) -> Self {
        let mut it = Self { x: [vec![], vec![]], y: [vec![], vec![]], events: vec![], rests: 0 };
        let mut s = Slot::new(info, sr);
        for (seed, on, v) in [(3, true, a), (4, true, b), (5, false, b), (6, true, a)] { it.set(on, v); it.add(&mut s, on, v, burst(sr, seed)); }
        it
    }
    fn set(&mut self, on: bool, v: &[f32]) { self.events.push((self.x[0].len(), Do::Set(on, v.to_vec()))) }
    fn add(&mut self, s: &mut Slot, on: bool, v: &[f32], x: [Vec<f32>; 2]) {
        for k in 0..2 { self.x[k].extend(&x[k]) }
        let [mut l, mut r] = x;
        for (l, r) in l.chunks_mut(480).zip(r.chunks_mut(480)) { s.process(on, v, l, r) }
        self.y[0].extend(l);
        self.y[1].extend(r);
    }
    /// Until it rests, and a bit more.
    fn pause(&mut self, s: &mut Slot, sr: f32, v: &[f32], more: usize) {
        // until nothing sounds any more; from there on the silence can be made longer than it is
        let mut waited = 0;
        while s.quiet < (0.1 * sr) as usize && s.sounding() && waited < 20 * sr as usize { self.add(s, true, v, silence(480)); waited += 480 }
        // but where the gap depends on what goes on in it
        let skip = if s.effect.gap_moves() { 0 } else { ((s.effect.gap_s(v) - 1.0).max(0.0) * sr) as usize };
        s.quiet += skip;
        self.events.push((self.x[0].len(), Do::Skip(skip)));
        let mut waited = 0;
        while s.sounding() && waited < 45 * sr as usize { self.add(s, true, v, silence(480)); waited += 480 }
        self.rests += !s.sounding() as usize;
        self.add(s, true, v, silence((0.02 * sr) as usize + more));
    }
    /// In blocks of `size`, but that each event begins one.
    fn play(&self, info: &Info, sr: f32, size: usize) -> [Vec<f32>; 2] {
        let (mut s, [mut l, mut r]) = (Slot::new(info, sr), self.x.clone());
        let (mut on, mut v, mut at, mut next) = (true, &self.events[0], 0, 0);
        while at < l.len() {
            while let Some(e) = self.events.get(next).filter(|e| e.0 == at) {
                match &e.1 { Do::Set(o, _) => (on, v) = (*o, e), Do::Skip(n) => s.quiet += n }
                next += 1;
            }
            let Do::Set(_, v) = &v.1 else { unreachable!() };
            let end = (at + size).min(l.len()).min(self.events.get(next).map_or(usize::MAX, |e| e.0));
            s.process(on, v, &mut l[at..end], &mut r[at..end]);
            at = end;
        }
        [l, r]
    }
}
fn silence(n: usize) -> [Vec<f32>; 2] { [vec![0.0; n], vec![0.0; n]] }

/// How far apart blocks of other sizes may be. The reverb and the touch filter work some of what moves slowly out by pieces, and in the echo and the plate the last step of a fade to another mix comes at the edge
/// of a piece. All others agree but for the last digits.
fn by_itself(id: &str) -> f32 { if ["echo", "reverb", "plate", "touch"].contains(&id) { 1e-4 } else { 3e-6 } }
/// The same with no rest, while the knobs and the switch move: that last step then, in every effect.
/// The chorus also moves DEPTH on by pieces.
fn while_moving(id: &str) -> f32 { if id == "chorus" { 1e-2 } else { 3e-4 } }
/// It goes to rest and wakes at a sample of the sound, so the host's blocks mustn't matter. `plain`: in which effects the sound without rests is played too; with none named in all, and then the dear ones get every size.
fn same_in_any_blocks(part: usize, rates: &[f32], sizes: &[usize], plain: &[&str]) {
    let (mut bad, thorough) = (vec![], plain.is_empty());
    for info in every().skip(part).step_by(4) {
        for &sr in rates {
            let (a, b) = (apart(info, 0.35), apart(info, 0.7));
            let sizes = if thorough || info.id == "rotor" || !DEAR.contains(&info.id) { sizes } else { &sizes[..1] };
            let far = |score: &Score| -> Vec<f32> { sizes.iter().map(|size| score.play(info, sr, *size).iter().flatten().zip(score.y.iter().flatten()).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()))).collect() };
            let show = |far: &[f32]| sizes.iter().zip(far).map(|(s, f)| if *f == 0.0 { format!("{s} same") } else { format!("{s} {:.0} dBFS", 20.0 * f.log10()) }).collect::<Vec<_>>().join(", ");
            let (began, score) = (std::time::Instant::now(), Score::new(info, sr, &a, &b));
            let rested = far(&score);
            println!("{} at {sr}: {}; rests {} times in {:.1} s; worked out in {:.2} s", info.id, show(&rested), score.rests, score.x[0].len() as f32 / sr, began.elapsed().as_secs_f32());
            if rested.iter().any(|f| *f > by_itself(info.id)) || score.rests != 2 { bad.push(format!("{} at {sr}", info.id)) }
            if (info.make)(sr).gap_moves() {
                // the same knobs throughout, where they begin but with the switch over: where it jumps by chance, it goes on from where it came to rest
                let usual: Vec<f32> = info.knobs.iter().map(|k| if k.unit == Unit::Step { k.max } else { k.default }).collect();
                let stays = far(&Score::new(info, sr, &usual, &usual));
                println!("{} at {sr}: with nothing turned {}", info.id, show(&stays));
                if stays.iter().any(|f| *f > by_itself(info.id)) { bad.push(format!("{} at {sr} with nothing turned", info.id)) }
            }
            if plain.is_empty() || plain.contains(&info.id) {
                let moving = far(&Score::without_rests(info, sr, &a, &b));
                println!("{} at {sr}: without rests {}", info.id, show(&moving));
                if moving.iter().any(|f| *f > while_moving(info.id)) { bad.push(format!("{} at {sr} without rests", info.id)) }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
/// Those whose sweep would stop at another place if the switch's fade ended at the edge of a piece.
const SWEPT: [&str; 3] = ["chorus", "ensemble", "sweeps"];
#[test] fn rest_is_the_same_in_any_blocks_0() { same_in_any_blocks(0, &[48e3], &[37, 1], &SWEPT) }
#[test] fn rest_is_the_same_in_any_blocks_1() { same_in_any_blocks(1, &[48e3], &[37, 1], &SWEPT) }
#[test] fn rest_is_the_same_in_any_blocks_2() { same_in_any_blocks(2, &[48e3], &[37, 1], &SWEPT) }
#[test] fn rest_is_the_same_in_any_blocks_3() { same_in_any_blocks(3, &[48e3], &[37, 1], &SWEPT) }
#[test] #[ignore = "the same at more rates and sizes, for some minutes"] fn all_blocks_0() { same_in_any_blocks(0, &[44.1e3, 48e3, 96e3], &[1, 37, 64, 512, 4096], &[]) }
#[test] #[ignore = "the same at more rates and sizes, for some minutes"] fn all_blocks_1() { same_in_any_blocks(1, &[44.1e3, 48e3, 96e3], &[1, 37, 64, 512, 4096], &[]) }
#[test] #[ignore = "the same at more rates and sizes, for some minutes"] fn all_blocks_2() { same_in_any_blocks(2, &[44.1e3, 48e3, 96e3], &[1, 37, 64, 512, 4096], &[]) }
#[test] #[ignore = "the same at more rates and sizes, for some minutes"] fn all_blocks_3() { same_in_any_blocks(3, &[44.1e3, 48e3, 96e3], &[1, 37, 64, 512, 4096], &[]) }

/// A change of the knobs, or of the switch before it.
struct Change { name: String, from: Vec<f32>, to: Vec<f32>, on: bool }
/// Too slow for more than one change in an ordinary run.
const DEAR: [&str; 10] = ["threefold", "leveler", "rat", "overdrive", "octave", "plate", "rotor", "throb", "muff", "face"];
/// The knobs up from nothing, and for most effects all at once both ways; with `every`, also the switch, each knob by itself from end to end, and each step of a switch.
fn changes(info: &Info, every: bool) -> Vec<Change> {
    let (low, high, usual) = (all(info, 0.25), all(info, 0.75), info.knobs.iter().map(|k| k.default).collect::<Vec<_>>());
    let change = |name: &str, from: &[f32], to: &[f32], on| Change { name: name.into(), from: from.to_vec(), to: to.to_vec(), on };
    // what has steps stays where it is, as some forget all sound when that moves
    let with_steps = |far: f32| -> Vec<f32> { info.knobs.iter().zip(all(info, far)).map(|(k, x)| if k.unit == Unit::Step { k.default } else { x }).collect() };
    let mut them = vec![change("up from nothing", &with_steps(0.0), &with_steps(0.75), true)];
    // a switch in its expander
    if info.id == "threefold" { them = vec![] }
    if every || !DEAR.contains(&info.id) || ["threefold", "rotor"].contains(&info.id) { them.push(change("all up", &low, &high, true)) }
    if every || !DEAR.contains(&info.id) { them.push(change("all down", &high, &low, true)) }
    if every || info.id == "eq" { them.extend([change("nothing", &usual, &usual, true), change("switched on", &usual, &usual, false)]) }
    for (i, k) in info.knobs.iter().enumerate().filter(|(_, k)| every || [("phase", "delay"), ("phase", "follow"), ("drive", "amount")].contains(&(info.id, k.id))) {
        let with = |x: f32| { let mut v = usual.clone(); v[i] = x; v };
        let places: Vec<f32> = if k.unit == Unit::Step { (k.min as i32..=k.max as i32).map(|x| x as f32).collect() } else { vec![k.min, k.max] };
        // a switch that stays shows what differs by itself
        if k.unit == Unit::Step { for a in &places { them.push(change(&format!("{} stays {a}", k.id), &with(*a), &with(*a), true)) } }
        for a in &places { for b in &places {
            if a != b && (places.len() < 4 || *a == k.default || *b == k.default) { them.push(change(&format!("{} {a} to {b}", k.id), &with(*a), &with(*b), true)) }
        } }
    }
    them
}
/// A sound after a change in a rest beside one that was kept awake: how many dB louder in the worst 50 ms, and in all; and how far apart they are sample by sample in the first 100 ms, which also shows a pitch that
/// bends, in dB under the loudest sample.
fn woken(info: &Info, c: &Change) -> [f32; 3] {
    const SR: f32 = 48e3;
    let sound = |seconds: f32, seed: u32| -> Vec<f32> {
        let mut noise = Noise::new(seed);
        (0..(seconds * SR) as usize).map(|i| { let t = i as f32 / SR; 0.35 * (TAU * 220.0 * t).sin() + 0.2 * (TAU * 1310.0 * t).sin() + 0.1 * noise.next() }).collect()
    };
    let go = |s: &mut Slot, awake: bool, on: bool, v: &[f32], x: &[f32]| {
        let (mut l, mut r) = (x.to_vec(), x.to_vec());
        for (l, r) in l.chunks_mut(32).zip(r.chunks_mut(32)) { if awake { s.quiet = 0 } s.process(on, v, l, r) }
        l.iter().zip(&r).map(|(l, r)| [*l, *r]).collect::<Vec<_>>()
    };
    let mut waited = 0;
    let [rest, awake] = [false, true].map(|awake| {
        let mut s = Slot::new(info, SR);
        go(&mut s, awake, c.on, &c.from, &sound(0.3, 3));
        // both wait until the one rests, and half a second more
        if awake { go(&mut s, true, c.on, &c.from, &vec![0.0; waited]); } else {
            while s.sounding() { go(&mut s, false, c.on, &c.from, &[0.0; 4800]); waited += 4800; assert!(waited < 60 * 48_000, "{} doesn't rest", info.id) }
            go(&mut s, false, c.on, &c.from, &[0.0; 24_000]);
            waited += 24_000;
        }
        go(&mut s, awake, true, &c.to, &[0.0; 96_000]);
        go(&mut s, awake, true, &c.to, &sound(0.5, 4))
    });
    let level = |x: &[[f32; 2]]| 10.0 * (x.iter().flatten().map(|x| x * x).sum::<f32>() / x.len() as f32).max(1e-9).log10();
    let off: Vec<f32> = rest.chunks(2400).zip(awake.chunks(2400)).map(|(a, b)| level(a) - level(b)).collect();
    let most = |x: &mut dyn Iterator<Item = f32>| x.fold(0.0f32, |m, x| m.max(x.abs()));
    // without what is too low to be heard: what stands at a circuit's capacitors takes seconds to leave them
    let mut low = [[0.0f32; 2]; 2];
    let apart = most(&mut rest[..4800].iter().zip(&awake).flat_map(|(a, b)| std::array::from_fn::<f32, 2, _>(|i| {
        let mut x = a[i] - b[i];
        for low in &mut low[i] { *low += (x - *low) * 0.01; x -= *low }
        x
    }))) / most(&mut awake[..4800].iter().flatten().copied()).max(0.01);
    [off.iter().copied().fold(0.0f32, |m, x| if x.abs() > m.abs() { x } else { m }), level(&rest) - level(&awake), 20.0 * apart.max(1e-9).log10()]
}
/// How far apart they may be. The equaliser shows what `Slot` itself does. Most of these circuits stop while what is left in them can no longer be heard, and a fuzz makes much of that little.
fn limit(id: &str) -> f32 { match id { "muff" => -14.0, "flange" | "touch" => -17.0, "eq" => -60.0, _ => -22.0 } }
/// What sounds otherwise after each rest, whatever was changed.
fn by_chance(id: &str, to: &[f32]) -> Option<&'static str> {
    match id {
        "hold" if to[2] > 0.5 => Some("it jumps by chance"),
        "reverb" => Some("its lines stop moving while it rests, so its echoes add up otherwise: the test of its tail is for that"),
        _ => None,
    }
}
/// A knob, a switch or a preset that changes in a silence holds from the next note on, though the effect rested.
fn changes_hold(part: usize, every_one: bool, only: &[&str]) {
    let mut bad = vec![];
    for info in every().filter(|i| only.is_empty() || only.contains(&i.id)).skip(part).step_by(4) {
        let began = std::time::Instant::now();
        let mut found: Vec<_> = changes(info, every_one).iter().map(|c| (woken(info, c), c.name.clone(), by_chance(info.id, &c.to))).collect();
        found.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
        println!("{}: {} changes in {:.2} s", info.id, found.len(), began.elapsed().as_secs_f32());
        for ([worst, half, apart], name, why) in found.iter().take(6) { println!("{}:    {name}: {apart:.0} dB apart; {worst:+.2} dB in the worst 50 ms, {half:+.2} in half a second{}", info.id, why.map_or(String::new(), |w| format!("; {w}"))) }
        bad.extend(found.iter().filter(|f| f.2.is_none() && (f.0[0].abs() > 1.0 || f.0[2] > limit(info.id))).map(|f| format!("{}, {}", info.id, f.1)));
    }
    assert!(bad.is_empty(), "{bad:?}");
}
/// Cents that a tone of 880 Hz is off in one side, from 10 to 35 ms after it began.
fn cents(x: &[f32], sr: f32) -> f32 {
    let x = &x[(0.01 * sr) as usize..(0.035 * sr) as usize];
    let up: Vec<f32> = (1..x.len()).filter(|i| x[i - 1] < 0.0 && x[*i] >= 0.0).map(|i| i as f32 - x[i] / (x[i] - x[i - 1])).collect();
    1200.0 * ((up.len() - 1) as f32 * sr / (up[up.len() - 1] - up[0]) / 880.0).log2()
}
/// A chorus whose depth or sweep changed in a rest doesn't bend the next note on its way there.
#[test]
fn the_choruses_dont_bend_the_next_note() {
    const SR: f32 = 48e3;
    for (info, from, to) in [(&chorus::INFO, [0.5, 0.0, 1.0], [0.5, 1.0, 1.0]), (&chorus::INFO, [0.5, 1.0, 1.0], [0.5, 0.0, 1.0]), (&sweeps::INFO, [0.0, 1.0, 0.0], [2.0, 1.0, 0.0]), (&sweeps::INFO, [2.0, 1.0, 0.0], [0.0, 1.0, 0.0])] {
        let [rest, awake] = [false, true].map(|awake| {
            let (mut s, n) = (Slot::new(info, SR), info.knobs.len());
            let mut go = |v: &[f32], x: Vec<f32>| {
                let (mut l, mut r) = (x.clone(), x);
                for (l, r) in l.chunks_mut(32).zip(r.chunks_mut(32)) { if awake { s.quiet = 0 } s.process(true, &v[..n], l, r) }
                [l, r]
            };
            let tone = || (0..4800).map(|i| 0.3 * (TAU * 880.0 * i as f32 / SR).sin()).collect::<Vec<_>>();
            go(&from, tone());
            go(&from, vec![0.0; 48_000]);
            go(&to, vec![0.0; 96_000]);
            go(&to, tone()).map(|x| cents(&x, SR))
        });
        println!("{} {from:?} to {to:?}: {rest:.0?} cents, kept awake {awake:.0?}", info.id);
        for (a, b) in rest.iter().zip(awake) { assert!((a - b).abs() < 5.0) }
    }
}
/// The reverb's tail after a hit of 5 ms is as loud as if it had been kept awake, whatever was turned in a rest.
#[test]
fn the_reverbs_tail_follows_what_changed_in_a_rest() {
    const SR: f32 = 48e3;
    let info = &reverb::INFO;
    for c in changes(info, true).into_iter().filter(|c| c.to[2] > 0.0) {
        let [rest, awake] = [false, true].map(|awake| {
            let (mut s, mut noise) = (Slot::new(info, SR), Noise::new(5));
            let mut tail = 0.0f64;
            // a sound, silence until it rests, silence after the change, and the hit
            for (k, seconds) in [0.3, 25.0, 1.0, 2.0].into_iter().enumerate() {
                for i in 0..(seconds * SR) as usize / 32 {
                    let mut x = [0.0f32; 32].map(|_| if k == 0 || (k == 3 && i < 8) { 0.3 * noise.next() } else { 0.0 });
                    let mut y = x;
                    if awake { s.quiet = 0 }
                    s.process(c.on || k > 1, if k < 2 { &c.from } else { &c.to }, &mut x, &mut y);
                    if k == 3 && i >= 8 { tail += x.iter().chain(&y).map(|x| (x * x) as f64).sum::<f64>() }
                }
                assert!(awake || k != 1 || !s.sounding(), "it doesn't rest");
            }
            tail
        });
        let off = 10.0 * (rest / awake).log10();
        println!("{}: {off:+.2} dB", c.name);
        assert!(off.abs() < 1.0, "{}", c.name);
    }
}
#[test] fn what_changes_in_a_rest_holds_at_once_0() { changes_hold(0, false, &[]) }
#[test] fn what_changes_in_a_rest_holds_at_once_1() { changes_hold(1, false, &[]) }
#[test] fn what_changes_in_a_rest_holds_at_once_2() { changes_hold(2, false, &[]) }
#[test] fn what_changes_in_a_rest_holds_at_once_3() { changes_hold(3, false, &[]) }
#[test] #[ignore = "each knob by itself, for some minutes"] fn all_changes_0() { changes_hold(0, true, &[]) }
#[test] #[ignore = "each knob by itself, for some minutes"] fn all_changes_1() { changes_hold(1, true, &[]) }
#[test] #[ignore = "each knob by itself, for some minutes"] fn all_changes_2() { changes_hold(2, true, &[]) }
#[test] #[ignore = "each knob by itself, for some minutes"] fn all_changes_3() { changes_hold(3, true, &[]) }
#[test] #[ignore = "looks at one"] fn all_changes_of_the_filter() { changes_hold(0, true, &["hold"]) }
