//! The drawing is of the circuit that sounds, and its page calculates the same.

use super::*;
use crate::kit::Hiss;
use synth_schematic::{Sheet, page};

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

/// What is drawn, made into a circuit again, against the filters the voice has: the same for a pulse and for currents into the wires' two nodes.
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
    let (mut worst, mut most) = (0.0f32, 0.0f32);
    for i in 0..9600 {
        let x = if i < 96 { [4.4, 0.01, 1e-4] } else { [0.0; 3] };
        let [a] = drawn.process(x);
        let ([b], [_, _, w]) = (snare.drums.turn(0.5).process([x[0]]), snare.wires.process([x[1], x[2]]));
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

/// The wires with the chopper's transistor and diode in the circuit, against `Swing`, which stands for them.
#[test]
#[ignore = "an experiment"]
fn the_chopper_as_a_circuit() {
    use synth_dsp::{Noise, solver::{In, Module, Out}};
    let run = |sr: f64, solved: bool, farads: f64| -> (Vec<f64>, f64) {
        let mut c = Circuit::default();
        let (_, volts) = { let (s, v) = summed(&mut c); wires().wire(&mut c, GROUND, s); (s, v) };
        let (e, x) = (c.tapped("envelope"), c.tapped("chopped"));
        let (noise, supply, base, emitter, collector) = (c.source(), c.source(), c.node(), c.node(), c.node());
        c.capacitor(noise, base, CHOPPER.couple.value);
        c.resistor(supply, base, CHOPPER.bias.value);
        c.resistor(emitter, GROUND, CHOPPER.emitter.value);
        c.npn(base, collector, emitter, 1e-14, 300.0, 4.0);
        c.diode(x, collector, 4e-12, 0.02585);
        // what the transistor has between its collector and its base
        c.capacitor(collector, base, farads);
        let mut m = Module::<8, 3, 3, 0, 2>::new(&c, [In::Volts(noise), In::Volts(supply), In::Amps(e)], [], [Out::Volts(volts, GROUND), Out::Volts(e, GROUND)], sr);
        let mut snare = Snare::new(sr as f32);
        // noise that is the same at every rate: a sum of tones
        let mut seed = Noise::new(5);
        let tones: Vec<(f64, f64)> = (0..200).map(|i| (60.0 * (1.0285f64).powi(i), seed.next() as f64 * std::f64::consts::PI)).collect();
        let rest = (0.3 * sr) as usize;
        let mut at = 0.0;
        let noise: Vec<f64> = (0..(0.7 * sr) as usize).map(|i| 0.013 * tones.iter().map(|(hz, p)| (std::f64::consts::TAU * hz * i as f64 / sr + p).sin()).sum::<f64>()).collect();
        let start = std::time::Instant::now();
        let y = noise.into_iter().enumerate().map(|(i, n)| {
            let pulse = if (rest..rest + (0.001 * sr) as usize).contains(&i) { 4.4 } else { 0.0 };
            let up = |e: f32| charge(pulse * (FOOT + 0.5) / (FOOT + 1.0) - DIODE - LOST, e, CHARGE);
            if solved {
                let [w, e] = m.process([n, 15.0, up(at as f32) as f64]);
                at = e;
                w
            } else {
                let [e, x, _] = snare.wires.outputs([0.0; 2]);
                let i = [up(e), -snare.vca.next_through_diode(n as f32, x, snare.wires.through(1, 1))];
                let [_, _, w] = snare.wires.outputs(i);
                snare.wires.advance(i);
                w as f64
            }
        }).skip(rest).collect();
        (y, start.elapsed().as_secs_f64())
    };
    let rms = |x: &[f64]| (x.iter().map(|x| x * x).sum::<f64>() / x.len() as f64).sqrt();
    let truth: Vec<f64> = run(768e3, true, 3e-12).0.into_iter().step_by(8).collect();
    for (name, solved, farads) in [("circuit", true, 3e-12), ("circuit, 0.3 pF", true, 0.3e-12), ("circuit, 10 pF", true, 10e-12), ("formula", false, 1e-12)] {
        let (y, t) = run(96e3, solved, farads);
        println!("{name}, {:.2} % of a core", t / 0.7 * 100.0);
        for (from, to) in [(0, 20), (20, 60), (60, 120), (120, 240), (240, 400)] {
            let span = from * 96..to * 96;
            let (a, b) = (&y[span.clone()], &truth[span]);
            let d: Vec<f64> = a.iter().zip(b).map(|(a, b)| a - b).collect();
            println!("  {from}-{to} ms: level {:+.2} dB, rest {:.1} dB under", 20.0 * (rms(a) / rms(b)).log10(), 20.0 * (rms(b) / rms(&d)).log10());
        }
    }
}
