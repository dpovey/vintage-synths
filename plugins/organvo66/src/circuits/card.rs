//! One of the twelve generator cards: an oscillator with a coil for the highest octave's C, or C sharp and so on, and six flip-flops that halve it, one after the
//! other. Behind each of the seven a resistor and two capacitors take the top off its square wave.
//!
//! All cards run all the time, and a key only leads what is already there to a bus. What hangs on an output is all but the same whether a key is down or not, so
//! each output has one wave for good. A test solves every card, 14 transistors, until its waves repeat, and `waves.rs` keeps their harmonics.

#[cfg(test)]
pub mod tests {
    use crate::circuits::{coils::{HENRIES, PULL, REST}, waves::WAVES};
    use std::f64::consts::TAU;
    use synth_dsp::{
        circuit::{Circuit, GROUND},
        solver::{In, Out},
        steps::Steps,
    };

    const SUPPLY: f64 = crate::circuits::preamp::SUPPLY_V;
    /// C5 and C6, in nF, from C to B, as the sheet's table has them; for B it prints about a quarter of the note below's, which no coil of that kind tunes.
    const TANK: [f64; 12] = [15.0, 15.0, 12.0, 12.0, 10.0, 10.0, 8.2, 8.2, 6.8, 6.8, 5.6, 5.6];
    /// C7 and C8.
    const START: [f64; 12] = [3.3, 3.3, 2.7, 2.7, 2.2, 2.2, 1.8, 1.8, 1.8, 1.8, 1.5, 1.5];
    /// C9 to C14, for C to D sharp, E to G, and G sharp to B.
    const TONE: [[f64; 6]; 3] = [[4.7, 6.8, 15.0, 22.0, 47.0, 100.0], [2.2, 4.7, 10.0, 22.0, 47.0, 100.0], [1.5, 3.3, 6.8, 15.0, 33.0, 68.0]];
    /// The coils' wire, measured by others in ohms, for C to F and F sharp to B.
    const WIRE: [[f64; 2]; 2] = [[155.0, 190.0], [100.0, 125.0]];
    /// How closely the coil's halves share their field: assumed, for one winding with a tap on one core. At 0.9 what they don't share rings near the fourth
    /// harmonic, and the vibrato would bend some cards both ways at once.
    const SHARED: f64 = 0.99;
    /// Current gains: a 2N2924's in the oscillator, a 2N2923's in the flip-flops, the middles of their data sheets.
    const GAINS: [f64; 2] = [200.0, 130.0];
    /// What a flip-flop's transistor holds, as capacitors from its base to its emitter and to its collector: with none, some cards' flip-flops skip pulses.
    /// `scripts/organ_charge.py` has them from transistors that hold charge as such ones do.
    const HOLDS: [f64; 2] = [100e-12, 6e-12];
    const LEAK_A: f64 = 1e-14;
    const REVERSE: f64 = 4.0;
    /// Between an output and each key's contact. No drawing that we found says how much; `notes/organ-vo66.md` shows how little it matters.
    const ISOLATOR: f64 = 100e3;

    /// How many contacts hang on the output for this MIDI note: those of 16', 8', 4', 2 2/3', 2', 1 3/5' and 1', from JMI's wiring list.
    /// The highest C also goes where the C above it would.
    fn contacts(midi: usize) -> f64 {
        let ranks = [(36, 84), (24, 72), (12, 60), (5, 53), (0, 48), (1, 44), (0, 36)];
        let place = 120 - midi;
        ranks.iter().filter(|(high, low)| (*high..=*low).contains(&place)).count() as f64 + if midi == 108 { 2.0 } else { 0.0 }
    }

    /// What the vibrato's wire does: it floats where this card alone would leave it, or it is held at these volts.
    #[derive(Clone, Copy, PartialEq)]
    pub enum Wire { Rests, Held(f64) }

    /// The card for note `n`, 0 for C. It gives the volts of the seven outputs, high to low, then of the lowest flip-flop, the last transistor before the first output,
    /// the vibrato's wire and the oscillating base.
    pub fn card(n: usize, henries: f64, wire: Wire, rate: f64) -> Steps<1> {
        let mut c = Circuit::default();
        let supply = c.source();
        let vibrato = if wire == Wire::Rests { c.node() } else { c.source() };
        let [top, top_end, low, low_end, m, base, base2, k2, t0, o0, first, rail] = std::array::from_fn(|_| c.node());
        // both halves of the coil from the supply in the middle, on one core: what they share is a capacitor between those that stand for them. They are wound the
        // same way, so seen from the middle their fields oppose
        let each = henries / (2.0 + 2.0 * SHARED);
        let i = c.capacitors();
        c.inductor(supply, top_end, each * (1.0 - SHARED));
        c.inductor(supply, low_end, each * (1.0 - SHARED));
        c.capacitor(c.ends(i).0, c.ends(i + 1).0, each * SHARED * 1e-6);
        c.resistor(top_end, top, WIRE[n / 6][0]);
        c.resistor(low_end, low, WIRE[n / 6][1]);
        c.capacitor(top, GROUND, TANK[n] * 1e-9);
        c.capacitor(low, GROUND, TANK[n] * 1e-9);
        // the transistor that keeps it swinging
        c.resistor(top, m, 10e3);
        c.resistor(m, base, 220e3);
        c.capacitor(low, base, START[n] * 1e-9);
        c.resistor(low, base, 220e3);
        c.resistor(base, vibrato, 56e3);
        c.npn(base, m, GROUND, LEAK_A, GAINS[0], REVERSE);
        c.capacitor(base, GROUND, 20e-12);
        // the next one, which makes it square for the highest octave
        c.resistor(m, base2, 330e3);
        c.capacitor(base2, GROUND, 20e-12);
        c.npn(base2, k2, GROUND, LEAK_A, GAINS[0], REVERSE);
        c.resistor(supply, k2, 5.6e3);
        c.resistor(k2, t0, 10e3);
        c.capacitor(t0, GROUND, START[n] * 1e-9);
        c.capacitor(t0, o0, 47e-9);
        c.resistor(o0, GROUND, ISOLATOR / contacts(108 + n));
        c.capacitor(m, first, 3.3e-9);
        c.resistor(rail, GROUND, 33e3);
        c.capacitor(rail, GROUND, 0.1e-6);
        // its share of C31, which holds the wire for all twelve
        if wire == Wire::Rests { c.capacitor(vibrato, GROUND, 0.1e-6 / 12.0) }

        let (mut trigger, mut volts, mut last) = (first, vec![o0], GROUND);
        for s in 0..6 {
            let [x, d, e, f, g, t, o] = std::array::from_fn(|_| c.node());
            c.resistor(supply, x, 2.7e3);
            c.capacitor(trigger, x, 2e-9);
            for (collector, base) in [(d, f), (e, g)] {
                c.resistor(x, collector, 4.7e3);
                c.capacitor(collector, base, 2e-9);
                c.resistor(collector, base, 33e3);
                c.resistor(base, rail, 3.3e3);
            }
            c.capacitor(f, g, 1e-9);
            c.npn(g, d, GROUND, LEAK_A, GAINS[1], REVERSE);
            c.npn(f, e, GROUND, LEAK_A, GAINS[1], REVERSE);
            for (base, collector) in [(g, d), (f, e)] { c.capacitor(base, GROUND, HOLDS[0]); c.capacitor(base, collector, HOLDS[1]) }
            c.resistor(d, t, 10e3);
            c.capacitor(t, GROUND, TONE[n / 4][s] * 1e-9);
            c.capacitor(t, o, 47e-9);
            c.resistor(o, GROUND, ISOLATOR / contacts(96 + n - 12 * s));
            volts.push(o);
            (trigger, last) = (e, d);
        }
        let volts: Vec<_> = volts.into_iter().chain([last, k2, vibrato, base]).map(|n| Out::Volts(n, GROUND)).collect();
        let inputs = [In::Volts(supply), if wire == Wire::Rests { In::Amps(vibrato) } else { In::Volts(vibrato) }];
        let mut steps = Steps::new(&c, &inputs, &volts, rate).expect("every node is held");
        steps.input(0, 0, SUPPLY);
        if let Wire::Held(v) = wire { steps.input(1, 0, v) }
        // it needs a push, as switching on gives it
        steps.charge(3, 0, 2.0 * SUPPLY);
        steps
    }

    /// Steps a second. The flip-flops' pulses last some microseconds; at a quarter of this one or the other is missed.
    const RATE: f64 = 8e6;
    fn rises(y: &[f64]) -> Vec<f64> {
        const AT: f64 = 2.0;
        (1..y.len()).filter(|i| y[i - 1] < AT && y[*i] >= AT).map(|i| i as f64 - (y[i] - AT) / (y[i] - y[i - 1])).collect()
    }
    fn mean_gap(at: &[f64]) -> f64 { (at[at.len() - 1] - at[0]) / (at.len() - 1) as f64 }
    /// Hertz of the oscillator, and the vibrato wire's volts, after these seconds and over another 10 ms.
    fn pitch(n: usize, henries: f64, wire: Wire, settle: f64) -> (f64, f64) {
        let mut s = card(n, henries, wire, RATE);
        for _ in 0..(settle * RATE) as usize { s.process() }
        let (mut k2, mut v) = (vec![], 0.0);
        for _ in 0..(0.01 * RATE) as usize { s.process(); k2.push(s.output(8)[0]); v += s.output(9)[0] }
        assert_eq!(s.missed, 0);
        (RATE / mean_gap(&rises(&k2)), v / k2.len() as f64)
    }
    fn wanted(n: usize) -> f64 { 440.0 * ((39 + n) as f64 / 12.0).exp2() }

    /// The harmonics of the seven outputs up to 20 kHz, as cosines and sines, in volts. All count from the moment that the lowest flip-flop goes up, where every other
    /// one does too.
    pub fn solved(n: usize, henries: f64) -> [Vec<[f64; 2]>; 7] {
        let mut s = card(n, henries, Wire::Held(REST), RATE);
        for _ in 0..(0.045 * RATE) as usize { s.process() }
        // until the lowest has gone round once
        let (mut y, mut low, mut top) = (vec![], vec![], vec![]);
        while rises(&low).len() < 2 {
            for _ in 0..4000 {
                s.process();
                y.push(std::array::from_fn::<f64, 7, _>(|k| s.output(k)[0]));
                low.push(s.output(7)[0]);
                top.push(s.output(8)[0]);
            }
            assert!(low.len() < 400_000, "the lowest flip-flop of card {n} stands still");
        }
        assert_eq!(s.missed, 0);
        let ends = rises(&low);
        assert_eq!(rises(&top).iter().filter(|t| **t >= ends[0] && **t < ends[1]).count(), 64, "the flip-flops of card {n} skip pulses");
        // the means of equal parts of that turn
        const PARTS: usize = 16384;
        std::array::from_fn(|k| {
            let mut sum = vec![0.0];
            for y in &y { sum.push(sum[sum.len() - 1] + y[k]) }
            let until = |t: f64| { let i = t as usize; sum[i] + (t - i as f64) * (sum[i + 1] - sum[i]) };
            // each sample stands for the time round it
            let at = |i: usize| until(ends[0] + 0.5 + (ends[1] - ends[0]) * i as f64 / PARTS as f64);
            let parts: Vec<f64> = (0..PARTS).map(|i| (at(i + 1) - at(i)) / ((ends[1] - ends[0]) / PARTS as f64)).collect();
            let turns = 1 << (6 - k);
            let most = (20e3 / (wanted(n) / (1 << k) as f64)) as usize;
            (1..=most).map(|h| {
                let w = TAU * (h * turns) as f64 / PARTS as f64;
                let (a, b) = parts.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (w * (i as f64 + 0.5)).sin_cos(); (a + y * c, b + y * s) });
                let narrow = 2.0 / PARTS as f64 * (0.5 * w) / (0.5 * w).sin();
                [a * narrow, b * narrow]
            }).collect()
        })
    }
    /// Semitones that a card moves by when its vibrato wire is held 2 or 1 volts below where it rests, and 1 and 2 above.
    fn pull(n: usize, henries: f64, rest: f64) -> [f64; 4] {
        let at = |v: f64| 12.0 * (pitch(n, henries, Wire::Held(rest + v), 0.02).0).log2();
        let middle = at(0.0);
        [-2.0, -1.0, 1.0, 2.0].map(|v| at(v) - middle)
    }
    fn tuned(n: usize, from: f64, wire: Wire, times: usize) -> f64 {
        // a coil against a capacitor: its hertz go nearly with one over the root
        (0..times).fold(from, |h, _| h * (pitch(n, h, wire, 0.02).0 / wanted(n)).powi(2))
    }
    /// All twelve cards, two at a time.
    fn each_card<T: Send>(work: impl Fn(usize) -> T + Sync) -> Vec<T> {
        let work = &work;
        std::thread::scope(|s| {
            let halves = [0, 1].map(|half| s.spawn(move || (0..6).map(|i| work(2 * i + half)).collect::<Vec<_>>()));
            let [a, b] = halves.map(|h| h.join().unwrap());
            a.into_iter().zip(b).flat_map(|(a, b)| [a, b]).collect()
        })
    }

    fn list(x: impl Iterator<Item = String>) -> String { x.collect::<Vec<_>>().join(", ") }
    fn write(file: &str, text: String) { std::fs::write(format!("{}/src/circuits/{file}", env!("CARGO_MANIFEST_DIR")), text).unwrap() }
    /// `WRITE=1` with `--ignored` tunes every card and writes `coils.rs`. It takes a few minutes. Then `write_the_waves`.
    #[test]
    #[ignore = "writes the table"]
    fn write_the_coils() {
        if std::env::var_os("WRITE").is_none() { return }
        // the wire is one for all twelve, and no steady current has a way out of it: it rests in the middle of where they would have it
        let alone = each_card(|n| { let h = tuned(n, 0.17, Wire::Rests, 2); (h, pitch(n, h, Wire::Rests, 0.03).1) });
        println!("{alone:.4?}");
        let rest = alone.iter().map(|a| a.1).sum::<f64>() / 12.0;
        let all = each_card(|n| { let h = tuned(n, alone[n].0, Wire::Held(rest), 2); (h, pull(n, h, rest)) });
        let mut text = String::from("//! Made by `write_the_coils` in `card.rs`: change that instead.\n");
        text += &format!("\n/// Henries that each card's coil has to have, so that it is in tune.\n#[cfg(test)]\npub static HENRIES: [f64; 12] = [{}];\n", list(all.iter().map(|a| format!("{:.6}", a.0))));
        text += &format!("\n/// Volts that the vibrato's wire rests at, with nothing on it but the cards.\n#[cfg(test)]\npub static REST: f64 = {rest:.4};\n");
        text += &format!("\n/// Semitones that each card moves by, with its vibrato wire 2 and 1 volts below where it rests, and 1 and 2 above.\n#[rustfmt::skip]\npub static PULL: [[f32; 4]; 12] = [\n{}];\n",
            all.iter().map(|a| format!("    [{}],\n", list(a.1.iter().map(|x| format!("{x:.4}"))))).collect::<String>());
        write("coils.rs", text);
    }
    #[test]
    #[ignore = "writes the table"]
    fn write_the_waves() {
        if std::env::var_os("WRITE").is_none() { return }
        let mut text = String::from("//! Made by `write_the_waves` in `card.rs`: change that instead.\n");
        text += "\n/// Volts of each card's outputs, C to B and high to low: the cosine and the sine of every harmonic up to 20 kHz.\n#[rustfmt::skip]\npub static WAVES: [[&[[f32; 2]]; 7]; 12] = [\n";
        for waves in each_card(|n| solved(n, HENRIES[n])) {
            text += "    [\n";
            for w in waves { text += &format!("        &[{}],\n", list(w.iter().map(|[a, b]| format!("[{a:.5}, {b:.5}]")))) }
            text += "    ],\n";
        }
        write("waves.rs", text + "];\n");
    }
    /// The seven outputs of two cards: volts of the first harmonic, and the next seven in decibels below it. The numbers are those that `scripts/organ_circuit.py waves` prints.
    #[test]
    fn the_waves_are_those_of_ngspice() {
        for (n, theirs) in [
            (3, [
                [2.4428, -12.2, -20.3, -20.1, -46.4, -28.2, -34.3, -39.6],
                [1.4434, -21.6, -15.0, -30.7, -23.1, -36.3, -29.2, -39.0],
                [1.4084, -24.1, -12.8, -32.4, -20.1, -34.4, -25.9, -40.0],
                [1.4368, -26.0, -13.1, -34.9, -20.5, -37.7, -26.3, -45.4],
                [1.7287, -25.9, -12.4, -33.3, -19.6, -37.4, -25.1, -43.8],
                [1.7941, -25.1, -12.7, -32.8, -20.2, -38.1, -25.8, -43.4],
                [1.9266, -24.5, -13.3, -32.7, -21.1, -38.6, -26.7, -43.5],
            ]),
            (9, [
                [2.6551, -12.9, -20.3, -21.3, -44.5, -30.2, -36.7, -40.7],
                [1.6349, -18.6, -12.8, -25.5, -19.7, -30.3, -25.3, -33.4],
                [1.4872, -22.6, -11.9, -29.3, -18.7, -31.2, -24.1, -36.1],
                [1.4527, -26.0, -11.6, -32.8, -18.0, -33.9, -23.4, -40.4],
                [1.6236, -26.2, -12.1, -33.3, -19.0, -36.5, -24.5, -43.0],
                [1.8719, -25.3, -13.0, -33.1, -20.5, -38.2, -26.1, -43.8],
                [2.0306, -24.7, -13.5, -32.9, -21.3, -38.7, -26.8, -43.7],
            ]),
        ] {
            for (k, theirs) in theirs.iter().enumerate() {
                let volts: Vec<f64> = WAVES[n][k].iter().take(8).map(|[a, b]| (*a as f64).hypot(*b as f64)).collect();
                let ours: Vec<f64> = volts.iter().enumerate().map(|(i, v)| if i == 0 { *v } else { 20.0 * (v / volts[0]).log10() }).collect();
                println!("card {n}, output {k}: {ours:.4?}, ngspice {theirs:?}");
                assert!((ours[0] / theirs[0] - 1.0).abs() < 0.005);
                for (a, b) in ours.iter().zip(theirs).skip(1) { assert!((a - b).abs() < 0.5) }
            }
        }
    }
    /// What `scripts/organ_circuit.py pull` prints.
    #[test]
    fn the_vibrato_pulls_as_in_ngspice() {
        for (n, theirs) in [(3, [-0.1851, -0.0904, 0.0915, 0.1880]), (9, [-0.1553, -0.0761, 0.0776, 0.1596])] {
            for (a, b) in PULL[n].iter().zip(theirs) { println!("{a} semitones, ngspice {b}"); assert!((a - b).abs() < 0.005) }
        }
    }
    /// One card of the twelve, against what the tables have; the rest are made by the same lines.
    #[test]
    fn the_waves_are_the_cards() {
        let n = 9;
        assert!((1200.0 * (pitch(n, HENRIES[n], Wire::Held(REST), 0.02).0 / wanted(n)).log2()).abs() < 1.0);
        for (k, (new, old)) in solved(n, HENRIES[n]).iter().zip(WAVES[n]).enumerate() {
            assert_eq!(new.len(), old.len());
            let most = new.iter().zip(old).flat_map(|(a, b)| [a[0] - b[0] as f64, a[1] - b[1] as f64]).fold(0.0f64, |m, x| m.max(x.abs()));
            println!("output {k}: {most:.1e} V off");
            assert!(most < 1e-4, "run write_the_waves");
        }
        assert!(PULL[n].iter().all(|x| x.abs() < 1.0));
    }
}
