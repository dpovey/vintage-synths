//! The drawing is of the circuit that sounds, and its page calculates the same.

use super::*;
use crate::kit::Hiss;
use synth_dsp::circuit::{Circuit, Node};
use synth_schematic::{Sheet, page};

/// The input of the output amplifier, which stays at 0 V, and a node that has what flows in there, in volts for 100k and upside down.
fn summed(c: &mut Circuit) -> (Node, Node) {
    let (sum, volts) = (c.node(), c.node());
    c.resistor(sum, volts, 100e3);
    c.amplifier(GROUND, sum, volts);
    (sum, volts)
}
fn sheet() -> Sheet { Sheet::new(&SnareCircuit.block()) }

#[test]
fn the_drawing_has_no_faults_and_is_the_one_in_notes() {
    for (file, title, block) in crate::schematics() {
        let s = Sheet::new(&block);
        assert_eq!(s.faults(), Vec::<String>::new(), "{file}");
        let there = std::fs::read_to_string(format!("{}/../../notes/{file}.html", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default();
        assert!(there.replace("\r\n", "\n") == page(title, &s), "notes/{file}.html is old: cargo run -p drumr80 --example schematics");
    }
}

/// What is drawn, made into a circuit again, against the blocks the voice is made of: the same for a pulse and for currents into the wires' two nodes.
#[test]
fn what_is_drawn_is_what_sounds() {
    let sr = 96000.0;
    let s = sheet();
    let (mut c, nodes) = s.circuit();
    let net = |name: &str| nodes[s.nets.iter().position(|n| n == name).unwrap_or_else(|| panic!("no net is called {name}"))];
    let volts = c.node();
    let sum = net("Sum of shells and wires");
    c.resistor(sum, volts, 100e3);
    c.amplifier(GROUND, sum, volts);
    let mut drawn = c.build([net("Trigger"), net("Wires’ envelope, C51"), net("Chopped noise")], [volts], sr);
    let mut snare = Snare::new(sr as f32);
    let mut c = Circuit::default();
    let (sum, volts) = summed(&mut c);
    wires().wire(&mut c, GROUND, sum);
    let mut strings = c.build([c.tapped("envelope"), c.tapped("chopped")], [volts], sr);
    let (mut worst, mut most) = (0.0f32, 0.0f32);
    for i in 0..9600 {
        let x = if i < 96 { [4.4, 0.01, 1e-4] } else { [0.0; 3] };
        let [a] = drawn.process(x);
        let ([b], [w]) = (snare.drums.turn(0.5).process([x[0]]), strings.process([x[1], x[2]]));
        (worst, most) = (worst.max((a - b - w).abs()), most.max(a.abs()));
    }
    assert!(most > 0.5 && worst < 1e-3 * most, "{worst} of {most}");
}

/// The page's JavaScript, run by the Mac's own interpreter.
#[cfg(target_os = "macos")]
#[test]
fn the_page_calculates_what_the_plug_in_does() {
    let s = sheet();
    let sr = 96000.0;
    let at = |label: &str| s.knobs.iter().position(|k| k.label == label).unwrap();
    for (n, (tone, snappy, level, volts)) in [(0.5, 0.5, 1.0, 4.4), (0.0, 1.0, 1.0, 14.4), (1.0, 0.0, 0.5, 4.4), (0.25, 0.25, 0.8, 9.0)].into_iter().enumerate() {
        let mut knobs = [0.0f32; 3];
        for (label, x) in [("TONE", tone), ("SNAPPY", snappy), ("LEVEL", level)] { knobs[at(label)] = x }
        let out = s.nets.iter().position(|n| n == "Output").unwrap();
        // every seventh sample, in microvolts
        let script = format!("{}\nconst r=simulate(D,{knobs:?},{volts},{{}})[{out}];Array.from(r).filter((_,i)=>i%7==0).map(x=>Math.round(x*1e6)).join(' ')", synth_schematic::model(&s));
        let file = std::env::temp_dir().join(format!("drumr80-snare-{}-{n}.js", std::process::id()));
        std::fs::write(&file, script).unwrap();
        let ran = std::process::Command::new("osascript").args(["-l", "JavaScript"]).arg(&file).output().unwrap();
        std::fs::remove_file(&file).unwrap();
        assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
        let page: Vec<f64> = String::from_utf8(ran.stdout).unwrap().split_whitespace().map(|x| x.parse::<f64>().unwrap() * 1e-6).collect();

        let (mut noise, mut snare) = (Hiss::new(sr), Snare::new(sr));
        let mut next = |snare: &mut Snare| { let (white, _) = noise.next(sr); snare.next(white, Knob::new(tone), Knob::new(snappy), Knob::new(level), sr) };
        for _ in 0..14400 { next(&mut snare); }
        snare.pulse.hit(volts, sr);
        let ours: Vec<f64> = (0..28800).map(|_| next(&mut snare) as f64).step_by(7).collect();
        assert_eq!(page.len(), ours.len());
        let (error, all) = ours.iter().zip(&page).fold((0.0, 0.0), |(e, a), (x, y)| (e + (x - y).powi(2), a + x * x));
        let db = 10.0 * (error / all).log10();
        println!("TONE {tone}, SNAPPY {snappy}, LEVEL {level}, {volts} V: {db:.0} dB");
        assert!(all > 0.0 && db < -70.0, "{db} dB apart");
    }
}

/// Against the same circuit at eight times the rate, for noise that is the same at both: a sum of tones.
#[test]
fn the_wires_are_as_they_are_at_a_far_higher_rate() {
    let mut seed = synth_dsp::Noise::new(5);
    let tones: Vec<(f64, f64)> = (0..200).map(|i| (60.0 * 1.0285f64.powi(i), seed.next() as f64 * std::f64::consts::PI)).collect();
    let ohms = through(&parts());
    let run = |sr: f64| -> Vec<f64> {
        let (mut m, mut held) = (wired(sr as f32), 0.0);
        let rest = (0.1 * sr) as usize;
        let y = (0..(0.4 * sr) as usize).map(|i| {
            let noise = 0.013 * tones.iter().map(|(hz, p)| (std::f64::consts::TAU * hz * i as f64 / sr + p).sin()).sum::<f64>();
            let pulse = if (rest..rest + (0.001 * sr) as usize).contains(&i) { 2.4 } else { 0.0 };
            let y;
            [held, y] = m.process([noise, Chop::SUPPLY, charge(pulse - DIODE - LOST, held as f32, ohms) as f64]);
            y
        }).skip(rest).collect();
        assert_eq!(m.missed, 0);
        y
    };
    let rms = |x: &[f64]| (x.iter().map(|x| x * x).sum::<f64>() / x.len() as f64).sqrt();
    let (y, truth) = (run(96e3), run(768e3).into_iter().step_by(8).collect::<Vec<_>>());
    for (from, to) in [(0, 20), (20, 60), (60, 120), (120, 240), (240, 300)] {
        let (a, b) = (&y[from * 96..to * 96], &truth[from * 96..to * 96]);
        let db = 20.0 * (rms(a) / rms(b)).log10();
        println!("{from} to {to} ms: {db:+.2} dB");
        assert!(db.abs() < 0.7);
    }
}

/// Two strokes as hard as they come, the second with a microvolt more in its noise now and then, stay the same stroke. By the trapezoidal rule the voltage at
/// the chopper swings from sample to sample, its transistor amplifies that, and the two part altogether.
#[test]
fn a_microvolt_is_not_heard() {
    let sr = 96e3;
    let ohms = through(&parts());
    let run = |seed: u32, more: f64| -> Vec<f64> {
        let (mut m, mut held, mut noise) = (wired(sr as f32), 0.0, synth_dsp::Noise::new(seed));
        (0..14400).map(|i| {
            let x = 0.22 * noise.next() as f64 + if i > 4800 && i % 960 == 0 { more } else { 0.0 };
            let pulse = if (4800..4896).contains(&i) { 14.4 } else { 0.0 };
            let y;
            [held, y] = m.process([x, Chop::SUPPLY, charge(pulse - DIODE - LOST, held as f32, ohms) as f64]);
            y
        }).skip(4800).collect()
    };
    for seed in (1..12).step_by(2) {
        let (a, b) = (run(seed, 0.0), run(seed, 1e-6));
        let worst = a.chunks(960).zip(b.chunks(960)).map(|(a, b)| {
            let (apart, all) = a.iter().zip(b).fold((0.0, 0.0), |(d, s), (a, b)| (d + (a - b).powi(2), s + a * a));
            10.0 * (apart / all).log10()
        }).fold(-300.0, f64::max);
        println!("seed {seed}: {worst:.0} dB");
        assert!(worst < -80.0, "{worst} dB");
    }
}
