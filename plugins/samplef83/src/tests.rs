use super::*;
use std::f64::consts::TAU;
use std::sync::Arc;
use synth_dsp::Noise;
use synth_plugin::{BLOCK, Bank, Engine};
use synth_samples::{SEGMENT, Sound, code, convert, factory, file, make};
use voice::{CARDS, LOWEST_HZ, cutoff, grid};

const SR: f32 = 48000.0;

fn defaults() -> Patch {
    let s = Settings::default();
    let map = nih_plug::prelude::Params::param_map(&s);
    SampleF83::patch(&mut |i| unsafe { map[i].1.preview_plain(map[i].1.default_normalized_value()) })
}
/// Settings of the first sound.
fn with(mut p: Patch, set: &[(Of, f32)]) -> Patch {
    for (i, v) in set { p.of[0][*i as usize] = *v }
    p
}
fn full(p: Patch) -> Patch {
    let mut p = with(p, &[(Of::touch_level, 0.0)]);
    p.all[Global::volume as usize] = std::f32::consts::FRAC_1_SQRT_2;
    p
}
struct Rig {
    e: Voices,
    bank: Arc<Bank>,
    p: Patch,
    sr: f32,
}
impl Rig {
    fn new(name: &str, p: Patch) -> Self { Self::at(SR, factory::make(name).unwrap(), p) }
    fn at(sr: f32, s: Sound, p: Patch) -> Self {
        let bank = Arc::new(Bank::default());
        bank.put(0, s);
        let mut e = Voices::new(sr);
        e.bank(&bank);
        Self { e, bank, p, sr }
    }
    fn run(&mut self, s: f32) -> Vec<f32> { self.both(s).0 }
    fn both(&mut self, s: f32) -> (Vec<f32>, Vec<f32>) {
        let n = (s * self.sr) as usize;
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        for (l, r) in l.chunks_mut(BLOCK).zip(r.chunks_mut(BLOCK)) { self.e.render(&self.p, l, r) }
        (l, r)
    }
    fn on(&mut self, note: u8) { self.e.note_on(note, 1.0, &self.p.clone()) }
    fn off(&mut self, note: u8) { self.e.note_off(note, &self.p.clone()) }
}
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn rms(x: &[f32]) -> f64 { (x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt() }
/// Level of one frequency, through a window that keeps others 90 dB down four bins away.
fn at(x: &[f32], hz: f64, sr: f64) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im, mut sum) = (0.0, 0.0, 0.0);
    let (s, c) = (TAU * hz / sr).sin_cos();
    let (ws, wc) = (TAU / n).sin_cos();
    let (mut a, mut w) = ((1.0f64, 0.0f64), (1.0f64, 0.0f64));
    for x in x {
        // Blackman-Harris
        let c2 = 2.0 * w.0 * w.0 - 1.0;
        let win = 0.35875 - 0.48829 * w.0 + 0.14128 * c2 - 0.01168 * (4.0 * w.0.powi(3) - 3.0 * w.0);
        re += *x as f64 * win * a.0;
        im += *x as f64 * win * a.1;
        sum += win;
        a = (a.0 * c - a.1 * s, a.0 * s + a.1 * c);
        w = (w.0 * wc - w.1 * ws, w.0 * ws + w.1 * wc);
    }
    (re * re + im * im).sqrt() * 2.0 / sum
}
/// The frequency of a sine, from how its phase moves over the length.
fn frequency(x: &[f32], near: f64, sr: f64) -> f64 {
    let phase = |x: &[f32]| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, x) in x.iter().enumerate() {
            let w = (TAU * i as f64 / 4800.0).cos();
            let a = TAU * near * i as f64 / sr;
            re += *x as f64 * a.cos() * (1.0 - w);
            im += *x as f64 * a.sin() * (1.0 - w);
        }
        (-im).atan2(re)
    };
    let gap = x.len() - 4800;
    let turns = (phase(&x[gap..]) - phase(&x[..4800])) / TAU;
    (turns + (near * gap as f64 / sr - turns).round()) * sr / gap as f64
}

#[test]
fn panel_and_presets_name_real_parameters() {
    synth_plugin::Synth::<SampleF83>::check_panel_and_presets();
}

/// Every key plays the nearest pitch the original's registers hold.
#[test]
fn keys_are_on_the_original_s_grid() {
    let p = with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_length, 1.0), (Of::filter, 15.0)]);
    let mut worst = (0.0f64, 0.0f64);
    for key in (24..=101).step_by(7) {
        let mut r = Rig::new("SINE", p);
        r.on(key);
        r.run(0.05);
        let x = r.run(1.0);
        let equal = 440.0 * 2f64.powf((key as f64 - 69.0) / 12.0);
        let ours = grid(128.0 * equal as f32) as f64 / 128.0;
        let got = frequency(&x, ours, SR as f64);
        let (off, apart) = (1200.0 * (got / ours).log2(), 1200.0 * (got / equal).log2());
        println!("key {key}: {got:.3} Hz, {off:+.3} cents from the grid, {apart:+.2} from equal temperament");
        worst = (worst.0.max(off.abs()), worst.1.max(apart.abs()));
    }
    assert!(worst.0 < 0.1 && worst.1 < 0.95, "{worst:?}");
    // the registers: 16.32 Hz at nothing, twice that an octave up, and never past the top
    assert!((grid(16.32 * 128.0) - 2088.96).abs() < 0.01 && (grid(1e9) / 2088.96 - 256.0).abs() < 0.2 && grid(1.0) > 100.0);
}

/// Four poles, 3 dB down where the service manual's graph has them, and an octave in 32 of the filter's steps.
#[test]
fn the_filter_is_where_the_service_manual_has_it() {
    for (setting, octave, hz) in [(0.0, 0.0, 16.32), (2.0, 0.0, 32.6), (8.0, 0.0, 261.1), (8.0, 3.0, 2089.0), (14.0, 1.0, 4178.0), (0.0, 7.0, 2089.0)] {
        let got = cutoff(2089.0 * f32::exp2(octave), setting, false);
        assert!((got / hz - 1.0).abs() < 0.002, "{setting} {octave}: {got}");
        // all pitches of an octave have one filter
        assert_eq!(cutoff(2089.0 * f32::exp2(octave) * 1.9, setting, false), got);
        assert!(cutoff(2089.0 * f32::exp2(octave) * 1.9, setting, true) > got * 1.8);
    }
    // measured: a saw through each, against the same with the filter open
    let mut worst = (0.0f64, 0.0f64);
    for key in [36u8, 48, 60, 72] { for setting in [6.0, 8.0, 10.0, 12.0] {
        let run = |setting: f32| {
            let mut r = Rig::new("SAW", with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_length, 1.0), (Of::filter, setting)]));
            r.on(key);
            r.run(0.3);
            r.run(0.35)
        };
        let hz = grid(128.0 * synth_dsp::note_hz(key as f32)) as f64 / 128.0;
        let f3 = cutoff(128.0 * hz as f32, setting, false) as f64;
        if f3 > 9000.0 { continue }
        let (shut, open) = (run(setting), run(15.0));
        for k in 1..60 {
            let f = hz * k as f64;
            if f > f3 * 3.0 || f > 10000.0 { break }
            let pole = |f3: f64| -10.0 * 4.0 * (1.0 + (0.434979 * f / f3).powi(2)).log10();
            let (got, want) = (db(at(&shut, f, SR as f64)) - db(at(&open, f, SR as f64)), pole(f3) - pole(14600.0));
            let off = (got - want).abs();
            if f < f3 * 1.1 { worst.0 = worst.0.max(off) } else { worst.1 = worst.1.max(off) }
            if (f / f3 - 1.0).abs() < 0.1 { println!("key {key}, FILTER {setting}: {got:.2} dB at {f:.0} Hz, {want:.2} wanted") }
        }
    } }
    println!("at worst {:.2} dB off up to the cutoff, {:.2} from there to three times it", worst.0, worst.1);
    assert!(worst.0 < 0.3 && worst.1 < 0.8, "{worst:?}");
}

/// A looped segment only has multiples of its note, as had the original: whatever is between them is ours.
#[test]
fn what_our_sampling_adds_is_75_db_down() {
    for sr in [44100.0f32, 48000.0, 96000.0] {
        let mut worst = -200.0f64;
        for (name, key) in [("SAW", 41u8), ("SAW", 64), ("SAW", 88), ("PULSE", 71), ("PULSE", 97), ("SAW", 105)] {
            for filter in [8.0, 15.0] {
                let mut r = Rig::at(sr, factory::make(name).unwrap(), with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_length, 1.0), (Of::filter, filter)]));
                r.on(key);
                r.run(0.2);
                let x = &r.run(0.35)[..14000];
                let hz = grid(128.0 * synth_dsp::note_hz(key as f32)) as f64 / 128.0;
                let peak = (1..4).map(|k| at(x, hz * k as f64, sr as f64)).fold(0.0, f64::max);
                let bin = sr as f64 / x.len() as f64;
                // prime numbers of bins apart, so that no regular family is passed over
                let folded = (10..(20000.0 / bin) as usize).step_by(13).map(|b| b as f64 * bin)
                    .filter(|f| { let k = (f / hz).round(); (f - k * hz).abs() > 5.0 * bin }).map(|f| at(x, f, sr as f64)).fold(0.0, f64::max);
                worst = worst.max(db(folded / peak));
            }
        }
        println!("at {sr}: {worst:.1} dB");
        assert!(worst < -75.0, "{worst}");
    }
}

/// What the original adds stays: images of the wave around multiples of its clock, higher the lower the key.
#[test]
fn images_belong_to_the_sound() {
    let mut r = Rig::new("SINE", with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_length, 1.0), (Of::filter, 15.0)]));
    r.on(36);
    r.run(0.1);
    let x = r.run(0.4);
    let hz = grid(128.0 * synth_dsp::note_hz(36.0)) as f64 / 128.0;
    let (tone, image) = (at(&x, hz, SR as f64), at(&x, 127.0 * hz, SR as f64));
    // a staircase holds each sample: its first image is 1/127 of the tone, less what the open filter takes at 8.3 kHz
    let want = -db(127.0) - 40.0 * (1.0 + (0.434979 * 127.0 * hz / 14600.0f64).powi(2)).log10();
    println!("the image is {:.1} dB down, {want:.1} wanted", db(image / tone));
    assert!((db(image / tone) - want).abs() < 1.0);
}

#[test]
fn a_loop_of_whole_cycles_doesn_t_click() {
    // a sine of four cycles in a segment, through a loop of 5 segments and one of 1
    let mut s = Sound { cycles: 4, ..Sound::default() };
    make::apply(&mut s, make::Tool::Shape(make::Shape::Sine), 0..128);
    for len in [1.0, 5.0] {
        let mut r = Rig::at(SR, s.clone(), with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_start, 20.0), (Of::loop_length, len), (Of::filter, 12.0)]));
        r.on(69);
        r.run(0.5);
        let x = r.run(1.0);
        let hz = grid(128.0 * 440.0 / 4.0) as f64 * 4.0 / 128.0;
        // a click at the loop's end would come once a round: at every multiple of a 20th of the note
        let rest = (1..200).filter(|k| k % 20 != 0).map(|k| at(&x, hz * k as f64 / 20.0, SR as f64)).fold(0.0, f64::max);
        println!("loop of {len}: between the harmonics {:.1} dB", db(rest / at(&x, hz, SR as f64)));
        assert!(db(rest / at(&x, hz, SR as f64)) < -75.0);
    }
}

#[test]
fn a_loaded_file_plays_its_own_note() {
    for rate in [22050u32, 44100, 96000] {
        let x: Vec<f32> = (0..rate * 2).map(|i| 0.5 * (TAU as f32 * (311.13 * i as f32 / rate as f32).fract()).sin()).collect();
        let c = convert::convert(&file::read(&file::write::wav16(rate, 1, &x)).unwrap(), "TEST", &convert::Wish::default()).unwrap();
        let mut r = Rig::at(SR, c.sound, full(defaults()));
        r.on(63);
        r.run(0.2);
        let hz = frequency(&r.run(0.5), 311.13, SR as f64);
        assert!((1200.0 * (hz / 311.13).log2()).abs() < 6.0, "{rate}: {hz}");
    }
}

/// Releases, as page 70 of the operation manual has them.
#[test]
fn the_end_of_a_key() {
    let looped = [(Of::looped, 1.0), (Of::loop_start, 40.0), (Of::loop_length, 40.0), (Of::filter, 15.0)];
    let level = |sustain: f32, looped: &[(Of, f32)], damping: f32, name: &str| {
        let mut r = Rig::new(name, with(with(full(defaults()), looped), &[(Of::sustain, sustain), (Of::damping, damping)]));
        r.on(60);
        r.run(1.0);
        let before = rms(&r.run(0.1));
        r.off(60);
        [r.run(0.1), r.run(0.4), r.run(0.4), r.run(1.0)].map(|x| db(rms(&x) / before))
    };
    // DAMPING: 48 dB in its time, while the loop goes on
    let x = level(0.0, &looped, 1000.0, "SAW");
    println!("damping {x:?}");
    assert!((x[0] + 2.4).abs() < 1.0 && (x[1] + 13.0).abs() < 3.0 && x[2] < -30.0 && x[3] < -50.0);
    // SUSTAIN: the loop ends and the rest plays at full level; 48 of 128 segments are 0.18 s at middle C
    let x = level(1.0, &looped, 1.0, "SAW");
    println!("sustain {x:?}");
    assert!(x[0].abs() < 1.0 && x[2] < -60.0);
    // without either, a short DAMPING is a gate
    let x = level(0.0, &looped, 1.0, "SAW");
    assert!(x[0] < -15.0 && x[1] < -80.0, "{x:?}");
}

/// TIMED: as long at every pitch.
#[test]
fn a_timed_sound_is_as_long_at_every_pitch() {
    let ends = |timed: f32, key: u8| {
        let mut r = Rig::new("SAW", with(full(defaults()), &[(Of::timed, timed), (Of::time, 0.8)]));
        r.on(key);
        let x = r.run(3.0);
        x.iter().rposition(|x| x.abs() > 0.001).unwrap() as f32 / SR
    };
    println!("timed {} {} {}, once {} {}", ends(1.0, 48), ends(1.0, 60), ends(1.0, 84), ends(0.0, 60), ends(0.0, 72));
    for key in [48, 60, 84] { assert!((ends(1.0, key) - 0.8).abs() < 0.02) }
    assert!((ends(0.0, 60) - 128.0 / 261.6).abs() < 0.01 && (ends(0.0, 72) - 64.0 / 261.6).abs() < 0.01);
}

#[test]
fn eight_notes_and_the_ninth_takes_the_oldest() {
    let mut r = Rig::new("SAW", with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_length, 1.0)]));
    for k in 0..CARDS as u8 { r.on(48 + k); r.run(0.01); }
    assert_eq!(r.e.sounding(), 0xff << 48);
    r.on(70);
    r.run(0.05);
    assert_eq!(r.e.sounding(), 0xfe << 48 | 1 << 70);
    // a released one goes first, then a repeated key takes its own
    r.off(52);
    r.run(0.001);
    r.on(71);
    r.on(70);
    r.run(0.02);
    assert_eq!(r.e.sounding(), 0xee << 48 | 3 << 70);
    // the pedal holds, and lets go
    r.e.pedal(true, &r.p.clone());
    r.off(70);
    assert!(r.e.sounding() >> 70 & 1 == 1);
    r.e.pedal(false, &r.p.clone());
    assert!(r.e.sounding() >> 70 & 1 == 0);
    r.e.all_off();
    r.run(0.5);
    assert!(r.e.silent() && r.run(0.1).iter().all(|x| *x == 0.0));
}

/// Taking a card over, and putting another sound in while the old one plays, make no step larger than the sounds' own.
#[test]
fn nothing_clicks_when_a_sound_is_replaced() {
    let step = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    let mut r = Rig::new("SINE", with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_length, 1.0), (Of::filter, 15.0)]));
    r.on(48);
    r.run(0.1);
    let steady = step(&r.run(0.2));
    r.bank.put(0, factory::make("KICK").unwrap());
    let after = step(&r.run(0.2));
    println!("{steady} {after}");
    assert!(after < steady * 3.0);
    assert!(r.e.silent(), "the old sound's note ends");
    // drawing on it is heard at once and doesn't stop it
    r.bank.put(0, factory::make("SINE").unwrap());
    r.on(48);
    r.run(0.1);
    r.bank.edit(0, |s| make::apply(s, make::Tool::Shape(make::Shape::Ramp), 0..128));
    r.run(0.01);
    assert!(!r.e.silent() && rms(&r.run(0.2)) < 0.9 * 0.7071 * 0.5);
}

#[test]
fn keys_choose_sounds_by_their_range() {
    let mut p = full(defaults());
    p.all[Global::keys as usize] = 1.0;
    for (i, (lo, hi)) in [(0.0, 59.0), (60.0, 127.0), (64.0, 64.0)].into_iter().enumerate() { (p.of[i][Of::low as usize], p.of[i][Of::high as usize]) = (lo, hi) }
    for i in 3..SETS { p.of[i][Of::low as usize] = 127.0; p.of[i][Of::high as usize] = 0.0; }
    let mut r = Rig::new("SINE", p);
    for i in 1..3 { r.bank.put(i, factory::make("SINE").unwrap()) }
    let screen = synth_plugin::Screen::default();
    let which = |r: &mut Rig, key: u8| {
        r.e.reset();
        r.on(key);
        r.run(0.01);
        r.e.show(&screen);
        (0..CARDS).map(|i| screen.get(i * 3) as usize).filter(|s| *s > 0).collect::<Vec<_>>()
    };
    assert_eq!((which(&mut r, 40), which(&mut r, 60), which(&mut r, 64)), (vec![1], vec![2], vec![2, 3]));
}

/// Any setting, any sound, any notes: finite, and no louder than eight full voices.
#[test]
fn extreme_settings_stay_in_bounds() {
    let mut n = Noise::new(42);
    let s = Settings::default();
    let map = nih_plug::prelude::Params::param_map(&s);
    for round in 0..60 {
        let p = SampleF83::patch(&mut |i| unsafe { map[i].1.preview_plain(match (n.next() * 3.0) as i32 { 0 => 0.0, 1 => 1.0, _ => n.next() * 0.5 + 0.5 }) });
        let sr = [22050.0, 48000.0, 192000.0][round % 3];
        let mut r = Rig::at(sr, factory::make(factory::NAMES[round % factory::NAMES.len()]).unwrap(), p);
        for i in 1..8 { r.bank.put(i, factory::get(factory::NAMES[(round + i) % factory::NAMES.len()]).unwrap()) }
        for step in 0..12 {
            let key = ((n.next() * 0.5 + 0.5) * 127.0) as u8;
            r.e.bend(n.next());
            r.e.wheel(n.next().abs());
            if step % 3 == 2 { r.off(key) } else { r.e.note_on(key, n.next().abs(), &p) }
            if step == 7 { r.bank.edit(0, |s| s.wave.iter_mut().for_each(|x| *x = code(n.next()))) }
            let x = r.run(0.03);
            assert!(x.iter().all(|x| x.is_finite() && x.abs() < 8.0), "round {round}");
        }
        r.e.all_off();
        r.run(1.0);
        assert!(r.e.silent(), "round {round}");
    }
    assert!(LOWEST_HZ > 16.0 && SEGMENT == 128);
}

/// `cargo test --release -p samplef83 cost -- --ignored --nocapture`
#[test]
#[ignore]
fn cost() {
    let run = |name: &str, key: u8, voices: u8, vib: f32| {
        let mut r = Rig::new(name, with(full(defaults()), &[(Of::looped, 1.0), (Of::vib_depth, vib)]));
        for k in 0..voices { r.on(key + k) }
        r.run(0.1);
        let t = std::time::Instant::now();
        r.run(10.0);
        println!("{voices} of {name} from key {key}: {:.2} % of a core", t.elapsed().as_secs_f64() * 10.0);
    };
    run("VOICE AH", 60, 0, 0.0);
    run("VOICE AH", 60, 1, 0.0);
    run("VOICE AH", 60, 8, 20.0);
    run("SAW", 36, 8, 20.0);
    run("SAW", 96, 8, 20.0);
}

/// The end of a loop may move to before where a held note is: the note goes on in the loop.
#[test]
fn a_loop_can_shrink_under_a_note() {
    for timed in [0.0, 1.0] {
        let mut r = Rig::new("SINE", with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_length, 100.0), (Of::timed, timed), (Of::time, 1.0)]));
        r.on(60);
        r.run(0.35);
        r.p.of[0][Of::loop_length as usize] = 20.0;
        r.run(1.5);
        assert!(rms(&r.run(0.2)) > 0.1 && r.e.sounding() != 0);
    }
}

/// Eight notes give way to eight others at the other side without a step the notes themselves don't have.
#[test]
fn a_card_that_is_taken_over_does_not_click() {
    let mut r = Rig::new("SINE", with(full(defaults()), &[(Of::looped, 1.0), (Of::filter, 3.0), (Of::pan, -100.0)]));
    let step = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    for i in 0..8 { r.on(60 + i) }
    r.run(0.5);
    let steady = step(&r.run(0.5));
    // whatever run the old notes' last sample ends
    for first in 0..32 {
        let mut r = Rig::new("SINE", with(full(defaults()), &[(Of::looped, 1.0), (Of::filter, 3.0), (Of::pan, -100.0)]));
        for i in 0..8 { r.on(60 + i) }
        r.run(0.5);
        let (mut left, mut right) = r.both(0.01);
        r.p.of[0][Of::pan as usize] = 100.0;
        for i in 0..8 { r.on(70 + i) }
        for (len, times) in [(first as f32, 1), (1.0, 200)] { for _ in 0..times {
            let (l, r) = r.both(len / SR);
            left.extend(l);
            right.extend(r);
        } }
        let (l, r) = r.both(0.1);
        left.extend(l);
        right.extend(r);
        assert!(step(&left) < 1.5 * steady && step(&right) < 2.0 * steady, "a first run of {first}: {:.4} {:.4}, steady {steady:.4}", step(&left), step(&right));
    }
}

/// A key that is held when the pattern starts keeps its card, as long as others are free, and doesn't take over from a track's note.
#[test]
fn keys_and_tracks_leave_each_other_alone() {
    let mut p = with(full(defaults()), &[(Of::looped, 1.0), (Of::loop_start, 60.0), (Of::loop_length, 60.0), (Of::slur, 1.0)]);
    p.all[Global::run as usize] = 0.0;
    let mut r = Rig::new("SINE", p);
    composed(&mut r, "song 1 2; 1 1 0:60:8:48 2 0:50:8:48; 2 1 0:60:8:48 2 0:50:8:48 3 0:40:8:48");
    r.p.all[Global::plays as usize] = 1.0;
    r.e.transport(&synth_dsp::arp::Transport { tempo: 120.0, beat: None });
    r.on(72);
    r.run(0.2);
    r.p.all[Global::run as usize] = 1.0;
    r.run(0.3);
    assert_eq!(r.e.sounding(), 1 << 72 | 1 << 60 | 1 << 50);
    // nor does a line that comes in only with the song's second pattern take it
    r.run(2.0);
    assert_eq!(r.e.sounding(), 1 << 72 | 1 << 60 | 1 << 50 | 1 << 40);
    // tied notes are the keys' own: one beside a track's note starts from the beginning
    r.off(72);
    r.run(0.5);
    let before: Vec<f32> = { let s = synth_plugin::Screen::default(); r.e.show(&s); (0..8).map(|i| s.get(3 * i)).collect() };
    r.on(75);
    r.run(0.01);
    let s = synth_plugin::Screen::default();
    r.e.show(&s);
    let new = (0..8).find(|i| before[*i] == 0.0 && s.get(3 * i) > 0.0).unwrap();
    assert!(s.get(3 * new + 1) < 50.0, "it starts at {}", s.get(3 * new + 1));
}

fn composed(r: &mut Rig, text: &str) -> Arc<synth_plugin::Composer> {
    let c = Arc::new(synth_plugin::Composer::default());
    c.load(&synth_plugin::composer::Plan::parse(text).unwrap());
    r.e.composer(&c);
    c
}

/// Tracks play their own sounds on their own cards, exactly where the pattern has them, and keys play beside them.
#[test]
fn page_r_plays_the_cards() {
    let mut p = full(defaults());
    p.all[Global::run as usize] = 1.0;
    for s in &mut p.of { s[Of::damping as usize] = 5.0 }
    let mut r = Rig::new("SINE", p);
    r.bank.put(1, factory::make("SINE").unwrap());
    let c = composed(&mut r, "1 1 12:60:8:6 2 36:72:8:6");
    r.e.transport(&synth_dsp::arp::Transport { tempo: 120.0, beat: None });
    let x = r.run(2.0);
    let beat = 24000;
    assert!(rms(&x[..beat]) == 0.0 && rms(&x[beat + 1000..beat + 9000]) > 0.1 && rms(&x[beat + 16000..3 * beat]) < 1e-3 && rms(&x[3 * beat + 1000..3 * beat + 9000]) > 0.1);
    let start = x.iter().position(|x| x.abs() > 1e-4).unwrap();
    println!("the note of sample {beat} is heard from sample {start}, latency {}", r.e.latency(&r.p));
    assert!((start as f32 - beat as f32 - r.e.latency(&r.p)).abs() < 12.0);
    assert!(!r.e.silent());
    // a key of the same pitch doesn't take the track's note away, nor its release end it
    r.run(0.55);
    r.on(60);
    r.off(60);
    assert_eq!(r.e.sounding(), 1 << 60);
    // recording goes to the chosen sound's track
    c.record.store(true, std::sync::atomic::Ordering::Relaxed);
    r.p.all[Global::sound as usize] = 6.0;
    r.on(40);
    r.run(0.1);
    r.off(40);
    assert!((0..48).any(|s| c.note(1, 6, s).is_some_and(|n| n.key == 40)));
    r.p.all[Global::run as usize] = 0.0;
    r.run(0.2);
    assert!(r.e.silent() && r.e.sounding() == 0);
}

/// Eight tracks with a note in every slot, at any tempo and in pieces of any length: finite, and quiet afterwards.
#[test]
fn a_full_pattern_at_any_tempo() {
    let mut p = full(defaults());
    p.all[Global::run as usize] = 1.0;
    let mut r = Rig::new("SAW", p);
    for i in 1..8 { r.bank.put(i, factory::make(factory::NAMES[i * 3]).unwrap()) }
    let all: String = (1..=8).map(|t| format!(" {t}{}", (0..48).map(|s| format!(" {s}:{}:8:{}", 30 + (s * 7 + t * 5) % 70, s % 49)).collect::<String>())).collect();
    composed(&mut r, &format!("1{all}"));
    for tempo in [5.0, 120.0, 999.0, 100_000.0] {
        r.e.transport(&synth_dsp::arp::Transport { tempo, beat: None });
        assert!(r.run(0.5).iter().all(|x| x.is_finite() && x.abs() < 8.0));
    }
    r.p.all[Global::run as usize] = 0.0;
    r.run(0.6);
    assert!(r.e.silent());
}

/// A panel and an engine without memory in common, as a browser has them.
struct Apart(synth_plugin::apart::Face<SampleF83>, synth_plugin::apart::Player<SampleF83>);
impl Apart {
    fn new() -> Self {
        let mut a = Self(Default::default(), synth_plugin::apart::Player::new(SR).unwrap());
        synth_plugin::apart::Shows::afresh(&mut a.0);
        a.run(1);
        a
    }
    /// Lets both hear of each other and plays this many blocks: how loud they are.
    fn run(&mut self, blocks: usize) -> f32 {
        use synth_plugin::apart::{Plays, REPORT, Shows};
        let (mut left, mut right, mut most, mut report) = ([0.0; 128], [0.0; 128], 0.0f32, [0; REPORT]);
        for m in self.0.messages() { self.1.hear(m) }
        for _ in 0..blocks {
            self.1.render(&mut left, &mut right);
            most = left.iter().fold(most, |m, x| m.max(x.abs()));
        }
        let face = &mut self.0;
        self.1.news(&mut |m| face.hear(m));
        self.1.report(&mut report);
        self.0.follow(&report);
        most
    }
    fn midi(&mut self, bytes: [u8; 3]) { synth_plugin::apart::Shows::midi(&mut self.0, bytes) }
}
#[test]
fn apart_a_sound_is_drawn_while_it_plays_and_another_ends_it() {
    let mut a = Apart::new();
    let bank = a.0.shared().bank.clone().unwrap();
    a.midi([0x90, 60, 100]);
    assert!(a.run(200) > 0.01);
    for i in 0..20 {
        bank.edit(0, |s| s.wave[i] ^= 1);
        assert!(a.run(2) > 0.01, "stroke {i}");
    }
    bank.put(0, factory::make("KICK").unwrap());
    a.run(400);
    assert_eq!(a.run(2), 0.0);
}
#[test]
fn apart_the_engine_records_what_the_panel_shows() {
    let mut a = Apart::new();
    let composer = a.0.shared().composer.clone().unwrap();
    composer.record.store(true, std::sync::atomic::Ordering::Relaxed);
    a.0.turn(all(Global::run), 1.0);
    a.run(40);
    a.midi([0x90, 60, 100]);
    a.run(40);
    a.midi([0x80, 60, 0]);
    a.run(40);
    let text = composer.text();
    assert!(text.contains(":60:"), "{text}");
    assert!(composer.record.load(std::sync::atomic::Ordering::Relaxed), "still on");
}
#[test]
fn apart_a_click_that_is_over_at_once_is_heard() {
    let mut a = Apart::new();
    a.0.shared().panel_note.store(60, std::sync::atomic::Ordering::Relaxed);
    let mut news = a.0.mouse_messages();
    a.0.shared().panel_note.store(0xff, std::sync::atomic::Ordering::Relaxed);
    news.extend(a.0.mouse_messages());
    for m in news { synth_plugin::apart::Plays::hear(&mut a.1, m) }
    assert!(a.run(100) > 0.001);
    assert_eq!(a.0.shared().sounding() >> 60 & 1, 0, "and let go");
}
#[test]
fn apart_without_an_engine_no_note_piles_up() {
    let mut a = Apart::new();
    for i in 0..100 { a.midi([0x90, 60, 100]); a.midi([0x80, 60, 0]); a.midi([0xe0, 0, i]) }
    synth_plugin::apart::Shows::wait(&mut a.0);
    assert_eq!(a.0.mouse_messages().iter().map(|m| m[2].to_le_bytes()).collect::<Vec<_>>(), [[0x80, 60, 0, 0], [0xe0, 0, 99, 0]]);
    for key in [60, 62, 64, 0xff] {
        a.0.shared().panel_note.store(key, std::sync::atomic::Ordering::Relaxed);
        let m = a.0.mouse_messages(); a.0.keep(m);
    }
    synth_plugin::apart::Shows::wait(&mut a.0);
    assert_eq!(a.0.mouse_messages().iter().map(|m| m[1]).collect::<Vec<_>>(), [0xff], "nor a slide over the panel's keys");
    // an engine that starts now hears where every knob is, though they were turned long ago
    a.0.turn(all(Global::volume), 0.0);
    a.run(1);
    a.1 = synth_plugin::apart::Player::new(SR).unwrap();
    synth_plugin::apart::Shows::afresh(&mut a.0);
    a.midi([0x90, 60, 100]);
    assert_eq!(a.run(200), 0.0);
}
