//! The page is of the circuit that sounds, calculates what the synth does, and says what is so.

use super::*;
use std::{f64::consts::{PI, TAU}, ops::Range};
use synth_dsp::jet_filter::JetFilter;

type C = (f64, f64);
fn times(a: C, b: C) -> C { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) }
fn over(a: C, b: C) -> C { let d = b.0 * b.0 + b.1 * b.1; ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d) }

/// Cutoff, how much goes round and the high-pass, with some parts' values multiplied.
#[derive(Clone)]
struct Case { hz: f64, back: f64, high: f64, changed: Vec<(&'static str, f64)> }
fn case(hz: f64, back: f64, high: f64) -> Case { Case { hz, back, high, changed: vec![] } }
impl Case {
    fn with(&self, number: &'static str, by: f64) -> Self {
        assert!(PARTS.iter().any(|p| p.number == number));
        Self { changed: vec![(number, by)], ..self.clone() }
    }
    /// Decibels after two stages and four for a quiet sine: the equations of the nodes, solved.
    fn gain(&self, at: f64) -> [f64; 2] {
        let n = NODES.len() - 1;
        let size = n + 1 + FOLLOWERS.len();
        let mut m = vec![vec![(0.0, 0.0); size + 1]; size];
        let mut add = |r: usize, c: usize, v: C| if r > 0 && c > 0 { let x = &mut m[r - 1][c - 1]; *x = (x.0 + v.0, x.1 + v.1) };
        for p in PARTS {
            let v = p.value * self.changed.iter().find(|c| c.0 == p.number).map_or(1.0, |c| c.1);
            let y = if p.capacitor { (0.0, TAU * at * v) } else { (1.0 / v, 0.0) };
            let [a, b] = p.ends.map(place);
            for (r, c, s) in [(a, a, 1.0), (b, b, 1.0), (a, b, -1.0), (b, a, -1.0)] { add(r, c, (s * y.0, s * y.1)) }
        }
        let [low, res, high] = siemens(self.hz, self.back, self.high);
        for ([plus, minus, from, to], g) in PAIRS.map(|p| p.map(place)).into_iter().zip([low, low, low, low, res, high]) {
            for (r, c, s) in [(from, plus, g), (from, minus, -g), (to, plus, -g), (to, minus, g)] { add(r, c, (s, 0.0)) }
        }
        let mix = place("mix");
        add(mix, n + 1, (1.0, 0.0));
        add(n + 1, mix, (1.0, 0.0));
        for (i, [a, b]) in FOLLOWERS.map(|f| f.map(place)).into_iter().enumerate() {
            let k = n + 2 + i;
            for (r, c, s) in [(b, k, 1.0), (k, a, 1.0), (k, b, -1.0)] { add(r, c, (s, 0.0)) }
        }
        m[n][size] = (1.0, 0.0);
        for k in 0..size {
            let p = (k..size).max_by(|a, b| m[*a][k].0.hypot(m[*a][k].1).total_cmp(&m[*b][k].0.hypot(m[*b][k].1))).unwrap();
            m.swap(k, p);
            let row = m[k].clone();
            for (i, r) in m.iter_mut().enumerate().filter(|(i, _)| *i != k) {
                let _ = i;
                let f = over(r[k], row[k]);
                for j in k..=size { let t = times(f, row[j]); r[j] = (r[j].0 - t.0, r[j].1 - t.1) }
            }
        }
        ["two", "four"].map(|o| { let i = place(o) - 1; let v = over(m[i][size], m[i][i]); 20.0 * v.0.hypot(v.1).log10() })
    }
    fn four(&self, at: f64) -> f64 { self.gain(at)[1] }
    /// The loudest pitch, and how loud.
    fn peak(&self) -> (f64, f64) {
        (0..1200).map(|i| self.hz * 0.25 * 2f64.powf(i as f64 / 300.0)).map(|f| (f, self.four(f))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
    }
    /// Where something is 3 dB down from what it is at `from`.
    fn corner(&self, of: usize, from: f64, look: Range<f64>, down: f64) -> f64 {
        let top = self.gain(from)[of];
        let (mut a, mut b) = (look.start, look.end);
        for _ in 0..60 { let m = (a * b).sqrt(); if (self.gain(m)[of] < top - down) == (self.gain(a)[of] < top - down) { a = m } else { b = m } }
        a
    }
}
fn near(what: &str, got: f64, want: f64, by: f64) {
    println!("{what}: {got:.3}, {want} said");
    assert!((got - want).abs() <= by, "{what}: {got}, {want} said");
}

#[test]
fn what_the_page_says_is_so() {
    let said: Vec<_> = SAYS.iter().map(|s| s.0).collect();
    assert!(PARTS.iter().map(|p| p.number).eq(said));
    let plain = case(1000.0, 0.0, 0.5);
    let ten = case(1000.0, RESONANCE as f64, 0.5);

    // the high-pass, with the low-pass far above it
    let high = case(200e3, 0.0, 600.0);
    let corner = |c: &Case| c.corner(1, 20e3, 50.0..5000.0, 3.0103);
    for (number, by) in [("C45A", 0.5), ("R141A", 0.5), ("R142A", 2.0)] { near(number, corner(&high.with(number, 2.0)) / corner(&high), by, 0.03) }
    near("a 320th", 150_470.0 / 470.0, 320.0, 0.5);

    // levels
    near("R145A over R146A", plain.four(50.0), -6.9, 0.1);
    near("R145A twice", plain.with("R145A", 2.0).four(50.0) - plain.four(50.0), -6.0, 0.1);
    for next in ["R147A", "R150A", "R153A"] { near(next, plain.with(next, 2.0).four(50.0) - plain.four(50.0), -6.0, 0.1) }

    // one stage's corner: of what the change does, all but the stage itself divides out
    let stage = |number: &'static str, by: f64, corner: f64| {
        let c = plain.with(number, by);
        for at in [300.0, 1000.0, 3000.0] {
            let one = |hz: f64| -10.0 * (1.0 + (at / hz).powi(2)).log10();
            near(number, c.four(at) - c.four(5.0) - (plain.four(at) - plain.four(5.0)), one(corner) - one(1000.0), 0.12);
        }
    };
    for foot in ["R139A", "R148A", "R155A", "R152A"] { stage(foot, 0.5, 500.0) }
    near("a 123rd", (68e3 + 2.0 * 560.0) / 560.0, 123.0, 0.5);
    for cap in ["C47A", "C48A", "C50A", "C49A"] {
        stage(cap, 2.0, 500.0);
        let (was, now) = (ten.peak(), ten.with(cap, 2.0).peak());
        near("semitones lower", 12.0 * (was.0 / now.0).log2(), 3.0, 0.4);
        assert!(now.1 < was.1 - 3.0, "{was:?} {now:?}");
    }
    for round in ["R146A", "R149A", "R154A", "R151A"] {
        stage(round, 2.0, 500.0);
        near("louder", plain.with(round, 2.0).four(50.0) - plain.four(50.0), 6.0, 0.15);
    }

    // the bass that RESONANCE takes, at 100 Hz
    let lost = |c: &Case| plain.four(100.0) - c.four(100.0);
    near("R137A", lost(&ten), 10.0, 0.4);
    near("without R137A", lost(&ten.with("R137A", 1e6)), 13.0, 0.4);
    near("R138A", lost(&ten.with("R138A", 2.0)), 8.0, 0.4);
    near("R136A", lost(&ten.with("R136A", 0.5)), 8.0, 0.4);
    assert!(lost(&ten.with("R134A", 2.0)) < lost(&ten) - 1.5);
    near("a 68th", 101.5 / 1.5, 68.0, 0.5);
    near("C46A", 1.0 / (TAU * 0.1e-6 * (150e3 + 1.0 / (1.0 / 10e3 + 1.0 / 101.5e3))), 10.0, 0.1);
    near("C44A", 1.0 / (TAU * 0.47e-6 * 101.5e3), 3.3, 0.05);
    near("3.74", RESONANCE as f64, 3.74, 0.001);
}

/// Rings by itself or not, with more going round, which is what R135A at half and R133A at twice the value do.
#[test]
fn twice_as_much_round_rings_by_itself() {
    let share = |number: &'static str, by: f64| {
        let of = |back: f64, foot: f64| foot / (back + foot);
        if number == "R135A" { of(100e3 * by, 1.5e3) } else { of(100e3, 1.5e3 * by) }
    };
    for (number, by) in [("R135A", 0.5), ("R133A", 2.0)] {
        let more = share(number, by) / share(number, 1.0);
        assert!((1.95..2.05).contains(&more), "{number}: {more}");
        let late = |back: f64| {
            let mut f = JetFilter::<1>::new(96e3);
            (0..96_000).map(|i| { f.set(0, if i < 40 { 1.0 } else { 0.0 }, 0.5, 1000.0, back); f.process()[1][0].abs() }).skip(90_000).fold(0.0, f64::max)
        };
        let back = RESONANCE as f64;
        assert!(late(back) < 1e-3 && late(back * more) > 0.1, "{} {}", late(back), late(back * more));
    }
}

/// These equations against the filter that plays.
#[test]
fn the_synth_does_the_same_with_quiet_sounds() {
    const SR: f64 = 96e3;
    for (c, at) in [(case(1000.0, 0.0, 3.0), 500.0), (case(1000.0, 3.74, 3.0), 980.0), (case(1000.0, 3.74, 3.0), 100.0), (case(2500.0, 2.0, 600.0), 700.0)] {
        let mut f = JetFilter::<1>::new(SR);
        let n = SR as usize;
        let mut sums = [[0.0; 2]; 2];
        for i in 0..2 * n {
            let w = (2.0 * PI * at * i as f64 / SR).sin_cos();
            f.set(0, 0.01 * w.0, c.high, c.hz, c.back);
            let y = f.process();
            if i >= n { for k in 0..2 { sums[k][0] += y[k][0] * w.0; sums[k][1] += y[k][0] * w.1 } }
        }
        let got = sums.map(|s| 20.0 * (2.0 * s[0].hypot(s[1]) / n as f64 / 0.01).log10());
        let want = c.gain(at);
        println!("{at} Hz: {got:.2?}, {want:.2?}");
        assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.1), "{at} Hz: {got:?} {want:?}");
    }
}

#[test]
fn the_page_in_notes_is_this_one() {
    let there = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../notes/octar81-filter-schematic.html")).unwrap_or_default();
    assert!(there.replace("\r\n", "\n") == page(), "notes/octar81-filter-schematic.html is old: cargo run -p octar81 --example schematic");
}

/// The page's JavaScript, run by the Mac's own interpreter: the drawing has the circuit's connections, and the curves are those of the equations here.
#[cfg(target_os = "macos")]
#[test]
fn the_page_draws_and_calculates_this_circuit() {
    let page = page();
    let model = page.split_once("<script id=\"model\">").and_then(|p| p.1.split_once("</script>")).expect("the page has a model").0;
    let script = format!("const D={};\n{model}\nconst K={{cutoff:.37,resonance:1,high:.2}};\nconst grows=c=>{{const y=knock(K,c,true,1/360/40,4000,20),m=l=>Math.max(...l.map(Math.abs));return m(y.slice(-200))>m(y.slice(200,400))}};\n\
        JSON.stringify([faults(),[{{}},{{C48A:2}},{{R137A:.5,R152A:2}}].map(c=>response(K,c,[50,300,1200])),grows({{}}),grows({{R135A:.5}}),grows({{R133A:2}})])", data());
    let file = std::env::temp_dir().join(format!("octar81-filter-{}.js", std::process::id()));
    std::fs::write(&file, script).unwrap();
    let ran = std::process::Command::new("osascript").args(["-l", "JavaScript"]).arg(&file).output().unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
    let said = String::from_utf8(ran.stdout).unwrap();
    let rest = said.trim().strip_prefix("[[],").unwrap_or_else(|| panic!("{said}"));
    let numbers = rest.strip_suffix(",false,true,true]").unwrap_or_else(|| panic!("{said}"));
    let numbers: Vec<f64> = numbers.split(|c| "[],".contains(c)).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
    let set = case(cutoff_hz(0.37) as f64, (RESONANCE * through(1.0)) as f64, high_hz(0.2) as f64);
    let cases = [vec![], vec![("C48A", 2.0)], vec![("R137A", 0.5), ("R152A", 2.0)]].map(|changed| Case { changed, ..set.clone() });
    let want: Vec<f64> = cases.iter().flat_map(|c| [50.0, 300.0, 1200.0].map(|f| c.gain(f))).flatten().collect();
    assert_eq!(numbers.len(), want.len());
    assert!(numbers.iter().zip(&want).all(|(a, b)| (a - b).abs() < 0.01), "{numbers:?}\n{want:?}");
}
