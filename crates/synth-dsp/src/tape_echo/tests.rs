use super::*;
use crate::bench;

/// The `_written.rs` files are the circuits' lists of sums as code. After a change to a circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp tape_echo::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuits() {
    macro_rules! same { ($file:literal, $make:path) => { bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/tape_echo/", $file), "circuits.rs", $make) } }
    same!("record_written.rs", circuits::record);
    same!("board_written.rs", circuits::board);
    same!("tone_written.rs", circuits::tone);
}

fn db(x: f64) -> f64 { 20.0 * x.log10() }
/// Volts of a sine at the end of what a linear circuit makes of one of 1 V.
fn gain(hz: f64, rate: f64, mut next: impl FnMut(f64) -> f64) -> f64 {
    bench::harmonics::<1>(rate, hz, 1.0, 0.5, |x| next(x))[0]
}
const HERTZ: [f64; 7] = [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0, 15_000.0];
/// Prints both and gives how far they are apart at most, up to 8 kHz and above.
fn beside(name: &str, theirs: [f64; 7], ours: impl Fn(f64) -> f64) -> [f64; 2] {
    let ours = HERTZ.map(|f| db(ours(f)));
    println!("{name}: {ours:.2?}, ngspice {theirs:.2?}");
    let off: Vec<f64> = ours.iter().zip(theirs).map(|(a, b)| (a - b).abs()).collect();
    [off[..6].iter().copied().fold(0.0, f64::max), off[6]]
}
/// What `scripts/tape_echo_circuit.py levels` prints: the same drawings typed a second time.
#[test]
fn the_circuits_are_those_that_ngspice_has() {
    const RATE: f64 = 96_000.0;
    let mut off = [0.0f64; 2];
    let mut check = |x: [f64; 2]| off = [off[0].max(x[0]), off[1].max(x[1])];
    for (amperes, theirs) in [
        (0.84e-3, [-4.06, -2.16, -1.37, 2.49, 10.24, 17.59, 20.72]), (0.3e-3, [-4.07, -2.21, -1.84, -0.26, 5.23, 12.06, 15.12]),
        (0.05e-3, [-4.07, -2.23, -1.97, -1.35, 1.81, 7.55, 10.43]),
    ] {
        check(beside(&format!("record {amperes}"), theirs, |hz| {
            let mut s = circuits::record(RATE);
            s.size(0, 0, amperes);
            // soft, so that IC7 stays straight
            1e3 * gain(hz, RATE, |x| { s.input(0, 0, x * 1e-3); s.process(); s.output(0)[0] })
        }));
    }
    type Make = fn(f64) -> Filter<1, 1>;
    for (name, make, theirs) in [
        ("play", circuits::play as Make, [-8.69, -1.95, -0.35, -0.12, -0.1, -0.08, -0.05]),
        ("before", circuits::before_chip, [-10.11, -10.07, -9.82, -7.86, -4.11, -6.26, -13.92]),
        ("after", circuits::after_chip, [-3.67, -0.51, -0.21, -1.4, -4.82, -8.75, -22.46]),
        ("spring", circuits::after_spring, [25.32, 33.33, 36.09, 36.45, 35.73, 32.5, 28.45]),
    ] {
        check(beside(name, theirs, |hz| { let mut f = make(RATE); gain(hz, RATE, |x| f.process([x as f32])[0] as f64) }));
    }
    for (from, [intensity, echo, reverb, gate], to, theirs) in [
        (0, [0.2, 1.0, 0.0, 0.0], 1, [-14.1, -9.15, -8.31, -8.21, -8.23, -8.38, -8.78]), (0, [1.0, 0.0, 0.0, 0.0], 2, [-15.34, -8.65, -6.97, -6.73, -6.71, -6.7, -6.7]),
        (0, [0.5, 0.5, 0.0, 0.0], 3, [-14.75, -8.42, -6.89, -6.67, -6.65, -6.66, -6.69]), (1, [0.5, 0.5, 0.0, 0.0], 1, [-14.54, -9.11, -8.01, -7.87, -7.88, -8.04, -8.48]),
        (2, [0.5, 0.5, 0.5, 0.0], 0, [-14.65, -14.65, -14.64, -14.64, -14.64, -14.64, -14.64]), (2, [0.5, 0.5, 0.5, 0.0], 1, [-11.4, -13.21, -14.24, -14.43, -14.47, -14.63, -15.07]),
        (3, [0.0, 0.0, 0.5, 0.0], 0, [-11.43, -10.38, -10.27, -10.26, -10.26, -10.26, -10.26]), (3, [0.0, 0.0, 1.0, 1.0], 0, [-5.32, -4.01, -4.27, -7.3, -14.64, -22.76, -27.94]),
        (0, [0.0, 1.0, 0.0, 1.0], 1, [-14.2, -9.6, -9.51, -13.57, -21.55, -29.31, -33.42]),
    ] {
        check(beside(&format!("board {from} to {to}"), theirs, |hz| {
            let mut s = circuits::board(RATE);
            for (i, x) in (Pots { intensity, echo, reverb, gate }).sizes().into_iter().enumerate() { s.size(i, 0, x) }
            gain(hz, RATE, |x| { s.input(from, 0, x); s.process(); s.output(to)[0] })
        }));
    }
    for ([bass, treble], theirs) in TONES {
        check(beside(&format!("tone {bass} {treble}"), theirs, |hz| {
            let mut s = circuits::tone(RATE);
            for (i, x) in circuits::tone_sizes(bass, treble).into_iter().enumerate() { s.size(i, 1, x) }
            gain(hz, RATE, |x| { s.input(0, 1, x); s.process(); s.output(0)[1] })
        }));
    }
    for (joined, from, to, theirs) in [
        (true, 0, 0, [-11.36, -11.9, -12.02, -12.04, -12.05, -12.11, -12.27]), (true, 2, 0, [-14.33, -12.36, -12.08, -12.04, -12.04, -12.05, -12.08]),
        (false, 0, 0, [-4.59, -5.77, -5.99, -6.02, -6.03, -6.09, -6.25]), (false, 1, 1, [-6.32, -6.05, -6.02, -6.02, -6.03, -6.09, -6.25]),
        (false, 2, 0, [-7.57, -6.22, -6.04, -6.02, -6.02, -6.03, -6.06]),
    ] {
        check(beside(&format!("jacks {joined}, {from}"), theirs, |hz| {
            let mut f = circuits::jacks(joined, RATE);
            gain(hz, RATE, |x| { let mut v = [0.0; 3]; v[from] = x as f32; f.process(v)[to] as f64 })
        }));
    }
    println!("at most {off:.2?} dB apart, up to 8 kHz and at 15");
    // the steps of 1/96000 s cost the rest, which goes with finer ones
    assert!(off[0] < 0.45 && off[1] < 2.5);
}
const TONES: [([f64; 2], [f64; 7]); 4] = [
    ([0.5, 0.5], [-0.93, -0.35, -0.31, -0.33, -0.48, -0.63, -0.9]),
    ([1.0, 1.0], [12.53, 16.01, 8.36, 2.93, 9.13, 16.56, 20.22]),
    ([0.0, 0.0], [-20.7, -16.6, -8.94, -3.62, -10.19, -18.48, -23.92]),
    ([0.75, 0.25], [5.85, 4.44, -0.43, -2.96, -5.65, -6.94, -7.24]),
];
#[test]
fn the_recording_amplifier_bends_as_ngspices_does() {
    const RATE: f64 = 192_000.0;
    for (amperes, hz, volts, [first, third]) in [
        (0.00084, 1000.0, 1.0, [1.3314, -84.4]), (0.00084, 1000.0, 3.0, [3.9895, -65.3]), (0.00084, 5000.0, 0.1, [0.5145, -96.4]), (0.00084, 5000.0, 1.0, [5.1189, -56.4]),
        (0.00084, 5000.0, 3.0, [14.7678, -38.0]), (0.0003, 1000.0, 3.0, [2.9094, -71.5]), (0.0003, 5000.0, 1.0, [2.7594, -60.0]), (0.0003, 5000.0, 3.0, [8.0735, -41.7]),
    ] {
        let mut s = circuits::record(RATE);
        s.size(0, 0, amperes);
        let y: [f64; 3] = bench::harmonics(RATE, hz, volts, 0.3, |x| { s.input(0, 0, x); s.process(); s.output(0)[0] });
        let ours = [y[0], db(y[2] / y[0])];
        println!("{amperes} A, {hz} Hz, {volts} V: {ours:.4?}, ngspice [{first}, {third}]");
        assert!((ours[0] / first - 1.0).abs() < 0.01 && (ours[1] - third).abs() < 1.0);
    }
}

/// Plays a sound, the same on both sides, in blocks of this many samples.
fn play(s: &Settings, rate: f32, sound: &[f32], block: usize) -> [Vec<f32>; 2] {
    let mut it = TapeEcho::new(rate);
    again(&mut it, s, sound, block)
}
fn again(it: &mut TapeEcho, s: &Settings, sound: &[f32], block: usize) -> [Vec<f32>; 2] {
    let (mut l, mut r) = (sound.to_vec(), sound.to_vec());
    for (l, r) in l.chunks_mut(block).zip(r.chunks_mut(block)) { it.process(s, l, r) }
    [l, r]
}
fn sine(hz: f32, high: f32, seconds: f32, rate: f32) -> Vec<f32> {
    (0..(seconds * rate) as usize).map(|i| high * ((i as f64 * hz as f64 / rate as f64).fract() * TAU).sin() as f32).collect()
}
fn rms(x: &[f32]) -> f32 { (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt() }
/// 0 VU as a sine's height.
const VU: f32 = std::f32::consts::SQRT_2 / VOLTS;
const ONE: Settings = Settings {
    input: 1.0, direct: false, chorus: false, chorus_rate: 0.5, echo: true, mode: Mode::Three, volume: 1.0, time: 0.32, intensity: 0.0, single: true,
    sound_on_sound: false, reverb: 0.0, bass: 0.5, treble: 0.5, split: false, wear: 0.0,
};
/// With 1 kHz at 0 VU, by the notes' adjustments 2-5 to 2-9: the echo as loud as the direct sound in every mode at the middle speed, the chorus 65 mV for its 88, and the
/// reverb about 80.
#[test]
fn the_levels_are_those_of_the_service_notes() {
    let rate = 96_000.0;
    let level = |s: Settings, sound: &[f32]| db((rms(&play(&s, rate, sound, 512)[0][2 * 96_000..]) / rms(&sound[2 * 96_000..])) as f64);
    let tone = sine(1000.0, VU, 3.0, rate);
    let direct = level(Settings { direct: true, echo: false, ..ONE }, &tone);
    println!("direct {direct:.2} dB");
    assert!(direct.abs() < 0.1);
    let mut echoes = vec![];
    for mode in Mode::ALL {
        // together they meet in any phase, so each by itself but as soft as they are then
        if mode.heads().iter().filter(|h| **h).count() > 1 { continue }
        let echo = level(Settings { mode: *mode, ..ONE }, &tone);
        println!("echo {mode:?} {echo:.2} dB");
        echoes.push(echo);
    }
    let chorus = level(Settings { echo: false, chorus: true, ..ONE }, &tone);
    println!("chorus {chorus:.2} dB, wanted {:.2}", db(65.0 / 88.0));
    // a spring rings at some notes and not at others, so a band of noise as loud as the tone
    let (mut noise, mut low, mut high) = (Noise::new(3), 0.0f32, 0.0f32);
    let band: Vec<f32> = (0..tone.len()).map(|_| { low += (noise.next() - low) * 0.12; high += (low - high) * 0.02; low - high }).collect();
    let loud = VU / std::f32::consts::SQRT_2 / rms(&band);
    let band: Vec<f32> = band.iter().map(|x| x * loud).collect();
    let reverb = level(Settings { echo: false, reverb: 1.0, ..ONE }, &band);
    println!("reverb {reverb:.2} dB, wanted {:.2}", db(80.0 / 88.0));
    assert!(echoes.iter().all(|x| x.abs() < 0.3));
    assert!((reverb - db(80.0 / 88.0)).abs() < 1.0);
    assert!((chorus - db(65.0 / 88.0)).abs() < 2.0);
}

/// Adjustment 2-8 of the service notes sets VR18 so that with MODE at 1 and INTENSITY at the drawing's point A, 7.4 of its ten, it oscillates by itself, as loud as the direct
/// sound. How loud it gets is up to the tape's overload, which no source gives: so this speaks for the one we assume.
#[test]
fn it_oscillates_as_loud_as_the_direct_sound_at_point_a() {
    let rate = 48_000.0;
    let mut noise = Noise::new(5);
    let hiss: Vec<f32> = (0..20 * 48_000).map(|i| if i < 4800 { 0.5 * VU * noise.next() } else { 0.0 }).collect();
    let y = &play(&Settings { intensity: 0.74, single: false, mode: Mode::One, ..ONE }, rate, &hiss, 512)[0];
    let [before, last] = [12, 16].map(|t| db((rms(&y[t * 48_000..(t + 4) * 48_000]) / 0.2) as f64));
    println!("{last:.2} dB against the direct sound at 0 VU, 4 s before {before:.2}");
    assert!(last.abs() < 1.0 && (last - before).abs() < 0.1);
}
/// Where it starts to, and that `tail_s` is right to say that it ends by itself below that.
#[test]
fn it_runs_away_by_itself_from_two_thirds_on() {
    let rate = 48_000.0;
    let mut noise = Noise::new(5);
    let hiss: Vec<f32> = (0..10 * 48_000).map(|i| if i < 4800 { 0.1 * VU * noise.next() } else { 0.0 }).collect();
    // after more than a hundred turns: whether it still grows, or is as loud as it gets
    let goes_on = |mode, time, intensity| {
        let y = &play(&Settings { intensity, single: false, mode, time, ..ONE }, rate, &hiss, 512)[0];
        rms(&y[9 * 48_000..]) > 0.95 * rms(&y[8 * 48_000..9 * 48_000])
    };
    assert!([0.6, 0.7].map(|i| goes_on(Mode::One, 0.32, i)) == [false, true]);
    // `tail_s` says it ends by itself below these
    let ends = |mode, intensity| TapeEcho { settings: Settings { intensity, mode, single: false, ..ONE }, ..TapeEcho::new(rate) }.tail_s().is_some();
    for (mode, time, below, above) in [(Mode::One, 0.5, 0.42, 0.455), (Mode::OneTwo, 0.6, 0.325, 0.39), (Mode::TwoThree, 0.6, 0.325, 0.365), (Mode::All, 0.6, 0.295, 0.35)] {
        assert!(ends(mode, below) && !ends(mode, above), "{mode:?}");
        assert!([below, above].map(|i| goes_on(mode, time, i)) == [false, true], "{mode:?}");
    }
}

/// A few words' worth of a sound: a tone of 600 Hz that starts and ends softly.
fn blip(seconds: f32, high: f32, rate: f32) -> Vec<f32> {
    let n = (0.05 * rate) as usize;
    let mut x = sine(600.0, high, seconds, rate);
    for (i, x) in x.iter_mut().enumerate() { *x *= if i < n { (std::f32::consts::PI * i as f32 / n as f32).sin() } else { 0.0 } }
    x
}
/// How loud it is in the 50 ms from there on.
fn at(y: &[f32], seconds: f64, rate: f32) -> f32 {
    let from = (seconds * rate as f64).round() as usize;
    rms(&y[from..from + (0.05 * rate) as usize])
}
/// Everything on, and nothing in the middle.
const MUCH: Settings = Settings {
    input: 1.5, direct: true, chorus: true, chorus_rate: 0.8, echo: true, mode: Mode::All, volume: 0.8, time: 0.25, intensity: 0.5, single: false, sound_on_sound: true, reverb: 0.6,
    bass: 0.8, treble: 0.3, split: true, wear: 0.5,
};
#[test]
fn it_plays_the_same_in_blocks_of_any_size_and_when_it_starts_again() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        let mut noise = Noise::new(11);
        let sound: Vec<f32> = (0..(0.8 * rate) as usize).map(|i| if i % 9000 < 4000 { 0.4 * noise.next() } else { 0.0 }).collect();
        let whole = play(&MUCH, rate, &sound, 1024);
        assert!(rms(&whole[0]) > 0.05 && whole[0] != whole[1]);
        for block in [1, 17, 64, 1000] { assert!(play(&MUCH, rate, &sound, block) == whole, "{rate} Hz, blocks of {block}") }
        // after something else, and a clear
        let mut it = TapeEcho::new(rate);
        again(&mut it, &Settings { time: 0.6, mode: Mode::One, chorus: false, ..MUCH }, &sine(220.0, 0.5, 0.7, rate), 333);
        it.clear();
        assert!(again(&mut it, &MUCH, &sound, 256) == whole, "{rate} Hz, after a clear");
    }
}
#[test]
fn every_rate_plays_the_same() {
    let s = Settings { intensity: 0.5, single: false, reverb: 0.5, direct: true, ..ONE };
    let level = |rate: f32| { let y = &play(&s, rate, &blip(1.6, 0.2, rate), 512)[0]; [0.0, 0.32, 0.64, 0.96, 1.28].map(|t| db(at(y, t, rate) as f64)) };
    let fine = level(96_000.0);
    for rate in [44_100.0, 48_000.0, 88_200.0, 192_000.0] {
        let y = level(rate);
        println!("{rate} Hz: {y:.2?}, at 96000 {fine:.2?}");
        assert!(y.iter().zip(fine).all(|(a, b)| (a - b).abs() < 0.3));
    }
}
#[test]
fn a_long_gap_cuts_nothing_and_a_beat_is_on_time() {
    for (rate, mode, third) in [(48_000.0, Mode::Three, 0.72), (44_100.0, Mode::One, 0.72), (96_000.0, Mode::Two, 0.4)] {
        // it starts inside a block
        let (late, time) = (0.0147, mode.longest(third));
        let mut sound = vec![0.0; (late * rate as f64) as usize];
        sound.extend(blip(7.0 * time as f32 + 0.1, 0.2, rate));
        let s = Settings { mode, time: third, intensity: 0.5, single: false, ..ONE };
        let y = &play(&s, rate, &sound, 1024)[0];
        // where its echoes are like the sound itself, to a tenth of a sample
        let n = (0.05 * rate) as usize;
        let from = (late * rate as f64) as usize;
        let mut last = 0.0;
        for k in 1..=6 {
            let middle = from as f64 + k as f64 * time * rate as f64;
            let like = |by: isize| -> f64 { (0..n).map(|i| sound[from + i] as f64 * y[(middle.round() as isize + by + i as isize) as usize] as f64).sum() };
            let best = (-30..=30).max_by(|a, b| like(*a).abs().total_cmp(&like(*b).abs())).unwrap();
            let off = (middle.round() + best as f64 - middle) / rate as f64 * 1e3;
            let level = db(at(y, late + k as f64 * time, rate) as f64);
            println!("{rate} Hz, {mode:?}: repeat {k} after {:.1} ms, {off:+.3} ms off, {level:.1} dB", k as f64 * time * 1e3);
            // the flutter that the machine has, more at each repeat
            assert!(off.abs() < 0.15 + 1.5e-3 * k as f64 * time * 1e3 && level > -60.0);
            if k > 1 { assert!((last - level) > 0.0 && (last - level) < 8.0) }
            last = level;
        }
    }
}
#[test]
fn a_soft_note_after_digital_silence_is_right() {
    let rate = 48_000.0;
    let s = Settings { direct: true, reverb: 0.4, intensity: 0.4, single: false, ..ONE };
    let note = blip(0.5, 1e-4, rate);
    let soon = play(&s, rate, &note, 512);
    let mut it = TapeEcho::new(rate);
    let loud = again(&mut it, &s, &blip(1.0, 0.5, rate), 512);
    assert!(rms(&loud[0]) > 0.01);
    for _ in 0..14 { again(&mut it, &s, &vec![0.0; 48_000], 512); }
    let late = again(&mut it, &s, &note, 512);
    for t in [0.0, 0.32] {
        let (a, b) = (at(&soon[0], t, rate), at(&late[0], t, rate));
        println!("{t} s: {:.2} dB, after 14 s of silence {:.2}", db(a as f64), db(b as f64));
        assert!(db((a / b) as f64).abs() < 0.2);
    }
    // and nothing in, nothing out
    assert!(play(&s, rate, &vec![0.0; 48_000], 512)[0].iter().all(|y| y.abs() < 1e-9));
}
/// Every knob and switch jumps about under loud noise, at each rate; it stays finite and never louder than the supply lets it be.
#[test]
fn nothing_breaks_it() {
    for rate in [22_050.0, 48_000.0, 96_000.0] {
        let (mut it, mut noise) = (TapeEcho::new(rate), Noise::new(77));
        let mut most = 0.0f32;
        for round in 0..150 {
            let mut x = || 0.5 + 0.5 * noise.next();
            let s = Settings {
                input: 10.0 * x(), direct: x() > 0.5, chorus: x() > 0.5, chorus_rate: x(), echo: x() > 0.2, mode: Mode::ALL[(x() * 5.99) as usize], volume: x(), time: (0.1 + x()) as f64,
                intensity: x(), single: x() > 0.7, sound_on_sound: x() > 0.5, reverb: x(), bass: x(), treble: x(), split: x() > 0.5, wear: x(),
            };
            let sound: Vec<f32> = (0..1500).map(|_| noise.next() * if round % 3 == 0 { 30.0 } else { 1.0 }).collect();
            let [l, r] = again(&mut it, &s, &sound, 700);
            most = l.iter().chain(&r).fold(most, |m, y| { assert!(y.is_finite()); m.max(y.abs()) });
        }
        println!("{rate} Hz: at most {most:.1}");
        assert!(most < 30.0);
    }
}
/// The cover's two echoes: one repeat after 317 ms, and about six that can be heard at 288 ms. The note has these settings.
#[test]
fn the_song_gets_its_echoes() {
    let rate = 48_000.0;
    let levels = |s: &Settings, time: f64| -> Vec<f64> {
        let y = &play(s, rate, &blip(9.5 * time as f32, VU, rate), 512)[0];
        let first = at(y, 0.0, rate);
        (1..=9).map(|k| db((at(y, k as f64 * time, rate) / first) as f64)).collect()
    };
    let one = levels(&Settings { direct: true, volume: 0.5, time: 0.317, ..ONE }, 0.317);
    println!("0.317 s, SINGLE DELAY, VOLUME 50 %: {one:.1?}");
    assert!(one[0] > -12.0 && one[1] < -70.0);
    let many = levels(&Settings { direct: true, volume: 0.5, time: 0.288, intensity: 0.45, single: false, ..ONE }, 0.288);
    println!("0.288 s, INTENSITY 45 %, VOLUME 50 %: {many:.1?}");
    assert!(many[0] > -12.0 && many[5] > -40.0 && many[7] < -40.0);
}
#[test]
fn it_ends_when_it_says() {
    let rate = 48_000.0;
    for s in [ONE, Settings { intensity: 0.4, single: false, ..ONE }, Settings { intensity: 0.42, single: false, mode: Mode::One, ..ONE }, Settings { intensity: 0.29, single: false, mode: Mode::All, ..ONE }, Settings { echo: false, reverb: 1.0, ..ONE }] {
        let mut it = TapeEcho::new(rate);
        again(&mut it, &s, &sine(500.0, 0.3, 0.5, rate), 512);
        let tail = it.tail_s().unwrap();
        let y = &again(&mut it, &s, &vec![0.0; ((tail + 0.3) * rate) as usize], 512)[0];
        let (begins, ends) = (rms(&y[..14_400]), rms(&y[y.len() - 9600..]));
        println!("{:?}, INTENSITY {}: {tail:.1} s, then {:.0} dB", s.mode, s.intensity, db((ends / begins) as f64));
        assert!(ends < 2e-3 * begins && tail < 90.0);
    }
    let mut it = TapeEcho::new(rate);
    for s in [Settings { intensity: 0.9, single: false, ..ONE }, Settings { sound_on_sound: true, ..ONE }] { again(&mut it, &s, &[0.0; 64], 64); assert_eq!(it.tail_s(), None) }
}
/// It runs away to what the tape holds and no further.
#[test]
fn a_runaway_settles() {
    let rate = 48_000.0;
    let y = &play(&Settings { intensity: 1.0, single: false, ..ONE }, rate, &blip(31.0, 0.05, rate), 512)[0];
    let levels: Vec<f64> = (1..30).map(|t| db(rms(&y[t * 48_000..(t + 1) * 48_000]) as f64)).collect();
    println!("{levels:.1?} dB, second by second");
    assert!((levels[28] - levels[26]).abs() < 1.0 && levels[28] > -15.0 && levels[28] < 6.0);
}
#[test]
fn sound_on_sound_comes_back_once() {
    let rate = 48_000.0;
    let s = Settings { sound_on_sound: true, time: 0.21, volume: 0.0, ..ONE };
    let round = AGAIN / PATH.fastest;
    let y = &play(&s, rate, &blip(2.2 * round as f32, 0.2, rate), 512)[0];
    let (once, twice) = (at(y, round, rate), at(y, 2.0 * round, rate));
    println!("after {round:.2} s {:.1} dB, after two rounds {:.1}", db(once as f64), db(twice as f64));
    assert!(db(once as f64) > -30.0 && twice < 1e-4);
}
/// A microvolt more at the input is a few microvolts at the output, and no more a second later.
#[test]
fn a_microvolt_changes_nothing_that_can_be_heard() {
    let rate = 48_000.0;
    let s = Settings { sound_on_sound: false, intensity: 0.4, mode: Mode::Three, input: 1.0, wear: 0.0, ..MUCH };
    let sound = blip(3.0, VU, rate);
    let more: Vec<f32> = sound.iter().enumerate().map(|(i, x)| x + if i < 2400 { 2e-7 } else { 0.0 }).collect();
    let (a, b) = (play(&s, rate, &sound, 512), play(&s, rate, &more, 512));
    let off: Vec<f32> = a[0].iter().zip(&b[0]).map(|(a, b)| (a - b).abs()).collect();
    let most = |x: &[f32]| x.iter().copied().fold(0.0, f32::max);
    println!("at most {:.0} dB, in the third second {:.0}", db(most(&off) as f64), db(most(&off[96_000..]) as f64));
    assert!(most(&off) < 1e-4 && most(&off[96_000..]) < 1e-5);
}
/// A high tone that drives the recording amplifier into its supply: what folds back against the tone.
#[test]
fn what_folds_back_is_soft() {
    for rate in [44_100.0f32, 48_000.0, 96_000.0] {
        // the fifth harmonic folds at the plain rates
        let hz = 7100.0;
        let folded = [5.0, 7.0].map(|n: f32| { let f = n * hz; (f - rate * (f / rate).round()).abs() });
        let y = &play(&Settings { input: 1.0, time: 0.25, ..ONE }, rate, &sine(hz, 4.0 * VU, 1.3, rate), 512)[0];
        let y = &y[y.len() - rate as usize..];
        let at = |f: f32| {
            // ten hertz about it, as the tape sways
            (-10..=10).map(|d| {
                let w = std::f64::consts::TAU * (f + d as f32) as f64 / rate as f64;
                let n = y.len() as f64;
                let (re, im) = y.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, y)| {
                    let h = *y as f64 * (1.0 - (std::f64::consts::TAU * i as f64 / n).cos());
                    (re + h * (w * i as f64).cos(), im + h * (w * i as f64).sin())
                });
                (re * re + im * im) / (n * n)
            }).sum::<f64>().sqrt()
        };
        let tone = at(hz);
        let off = folded.map(|f| db(at(f) / tone));
        println!("{rate} Hz: folded to {folded:.0?} Hz at {off:.1?} dB");
        assert!(off.iter().all(|x| *x < -40.0));
    }
}
/// The fastest and the slowest that the motor is asked to run over four seconds, as a share either way.
fn sway(s: Settings) -> f32 {
    let (mut it, mut times) = (TapeEcho::new(48_000.0), vec![]);
    for _ in 0..800 { again(&mut it, &s, &[0.0; 256], 256); times.push(it.reading()[2]); }
    let (least, most) = times.iter().fold((f32::MAX, 0.0f32), |(a, b), t| (a.min(*t), b.max(*t)));
    0.5 * (most / least - 1.0)
}
/// IC11b sways the motor always, by what is left of 0.23 % behind its lag. The chorus does much more, but Q14 stops it as long as there are repeats or sound on sound.
#[test]
fn the_motor_sways_a_little_and_with_the_chorus_only_for_a_single_delay() {
    let fast = Settings { mode: Mode::One, chorus: true, chorus_rate: 1.0, ..ONE };
    let [plain, deep, repeats, again] = [ONE, fast, Settings { single: false, ..fast }, Settings { sound_on_sound: true, ..fast }].map(sway);
    println!("plain {:.3} %, chorus with a single delay {:.3} %, with repeats {:.3} %, with sound on sound {:.3} %", plain * 100.0, deep * 100.0, repeats * 100.0, again * 100.0);
    assert!([plain, repeats, again].iter().all(|x| (0.0008..0.0025).contains(x)) && deep > 0.005);
}
/// With hardly a sound the gates shut the effects' treble out, and with a sound they let it through.
#[test]
fn the_noise_gates_shut_in_silence() {
    let rate = 48_000.0;
    let level = |high: f32| { let y = &play(&ONE, rate, &sine(3000.0, high, 1.5, rate), 512)[0]; db((rms(&y[48_000..]) / high) as f64) };
    let (loud, soft) = (level(0.3 * VU), level(1e-5));
    println!("3 kHz: {loud:.1} dB, and {soft:.1} when it is as soft as noise");
    assert!(loud - soft > 8.0);
}
/// A low note while each switch is thrown to and fro: from one sample to the next it goes no further than a switch that glides lets it.
#[test]
fn switches_glide() {
    let rate = 48_000.0;
    let on = Settings { direct: true, chorus: true, single: false, intensity: 0.3, mode: Mode::One, reverb: 0.5, ..ONE };
    let thrown: [(&str, Settings); 6] = [
        ("DIRECT", Settings { direct: false, ..on }), ("CHORUS", Settings { chorus: false, ..on }), ("ECHO", Settings { echo: false, ..on }),
        ("SINGLE DELAY", Settings { single: true, ..on }), ("MODE", Settings { mode: Mode::Three, ..on }), ("OUTPUTS", Settings { split: true, ..on }),
    ];
    for (name, off) in thrown {
        let (mut it, sound) = (TapeEcho::new(rate), sine(100.0, VU, 3.0, rate));
        let mut steepest = [0.0f32; 2];
        let mut was = 0.0;
        for (i, x) in sound.chunks(1111).enumerate() {
            // the first second without, to compare
            let y = &again(&mut it, if i > 43 && i % 2 == 1 { &off } else { &on }, x, 1111)[0];
            for y in y { let s = &mut steepest[(i > 43) as usize]; if i > 20 { *s = s.max((y - was).abs()) } was = *y; }
        }
        println!("{name}: {:.4} of 0 VU a sample, and {:.4} while it is thrown", steepest[0] / VU, steepest[1] / VU);
        assert!(steepest[1] < 0.06 * VU);
    }
}
/// After a rest it plays what it would have without one: next to a machine that never gets quite nothing, a sound of 1e-20, and so doesn't rest.
#[test]
fn a_rest_changes_nothing() {
    for (rate, s) in [(48_000.0, Settings { sound_on_sound: false, wear: 0.0, intensity: 0.2, ..MUCH }), (96_000.0, Settings { single: true, chorus: true, direct: true, ..ONE })] {
        let mut sound = blip(12.0, 0.2, rate);
        // in the middle of a block, and of the motor's sixteen samples
        let late = (10.5137 * rate) as usize;
        for (i, x) in blip(1.0, 0.2, rate).into_iter().enumerate() { sound[late + i] = x }
        let rests = play(&s, rate, &sound, 1024);
        assert!(play(&s, rate, &sound, 17) == rests);
        let mut it = TapeEcho::new(rate);
        again(&mut it, &s, &sound[..late - 100], 512);
        assert!(it.asleep);
        let awake = play(&s, rate, &sound.iter().map(|x| if *x == 0.0 { 1e-20 } else { *x }).collect::<Vec<_>>(), 1024);
        let off = (0..2).flat_map(|c| rests[c].iter().zip(&awake[c]).map(|(a, b)| (a - b).abs())).fold(0.0, f32::max);
        println!("{rate} Hz: at most {:.0} dB apart", db(off as f64));
        assert!(rms(&rests[0][late..]) > 1e-3 && off < 1e-5);
    }
    // not before what is on the tape has come round, and never while an echo may grow
    for (s, seconds) in [(Settings { sound_on_sound: true, time: 0.21, ..ONE }, 30.0), (Settings { intensity: 0.8, single: false, ..ONE }, 6.0), (Settings { wear: 0.2, ..ONE }, 6.0)] {
        let mut it = TapeEcho::new(48_000.0);
        again(&mut it, &s, &blip(seconds, 0.2, 48_000.0), 512);
        assert!(!it.asleep);
    }
}
/// At a host's oddest rates each head plays when it does at 48 kHz, as loud, and with everything up nothing runs off.
#[test]
fn the_lowest_rates_have_the_same_echoes() {
    // when the sound is there in the middle, and how loud, after a tone of 200 Hz
    let heard = |s: &Settings, rate: f32| {
        let n = 0.05 * rate as f64;
        let sound: Vec<f32> = (0..(0.9 * rate) as usize).map(|i| {
            let t = i as f64;
            if t < n { (0.2 * (TAU * 200.0 * t / rate as f64).sin() * (TAU * 0.5 * t / n).sin()) as f32 } else { 0.0 }
        }).collect();
        let y = &play(s, rate, &sound, 100)[0];
        let (sum, turn) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let e = (*y as f64).powi(2); (a + e, b + e * i as f64) });
        (turn / sum / rate as f64, 10.0 * (sum / rate as f64).log10())
    };
    let places = [Mode::One, Mode::Two, Mode::Three].into_iter().flat_map(|m| TIMES.map(|t| (m, t)));
    let echoes = |rate: f32| {
        let direct = heard(&Settings { direct: true, echo: false, ..ONE }, rate);
        places.clone().map(|(mode, time)| { let a = heard(&Settings { mode, time, ..ONE }, rate); (a.0 - direct.0, a.1 - direct.1) }).collect::<Vec<_>>()
    };
    let at_48 = echoes(48_000.0);
    for rate in [1234.5678, 2000.0, 8000.0, 12_345.678, 22_050.0] {
        for (((mode, time), low), usual) in places.clone().zip(echoes(rate)).zip(&at_48) {
            println!("{rate} Hz, {mode:?}: after {:.2} ms, {:.2} at 48 kHz, {:.1} by the knob; {:+.2} dB", low.0 * 1e3, usual.0 * 1e3, mode.longest(time) * 1e3, low.1 - usual.1);
            assert!((low.0 - usual.0).abs() < 2e-4 && (low.0 - mode.longest(time)).abs() < 8e-3 && (low.1 - usual.1).abs() < 0.3);
        }
        for time in TIMES {
            let mut noise = Noise::new(9);
            let sound: Vec<f32> = (0..(4.0 * rate) as usize).map(|i| if (i as f32) < rate { noise.next() } else { 0.0 }).collect();
            let y = play(&Settings { time, mode: Mode::All, intensity: 1.0, single: false, reverb: 1.0, volume: 1.0, ..MUCH }, rate, &sound, 77);
            assert!(y.iter().flatten().all(|y| y.abs() < 12.0) && rms(&y[0][(3.0 * rate) as usize..]) > 0.01);
        }
    }
    // what no host should say
    for rate in [0.0, f32::NAN, 1.0, 50.0] { assert!(play(&MUCH, rate, &[0.5; 3], 2).iter().flatten().all(|y| y.is_finite())) }
}
