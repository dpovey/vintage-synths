use super::*;
use std::f32::consts::TAU;
use synth_dsp::{env::Adsr, fm::pair::{IndexEnvelope, PairSet}, osc::Sub, unit::{Host, Hz, Pitch, Rate, Twice}, value::Position};

const SR: f32 = 96000.0;
const HOST: Rate<Host> = Rate::host(0.5 * SR);
const MAKE: Make = Make { sample_rate: 48000.0, voice: 0 };

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
}
fn play(o: &mut dyn Oscillator, n: Note) -> Vec<Sound> {
    (0..9600).map(|_| o.next(&n)).collect()
}
/// An A, unless `wanted` changes it.
fn note(wanted: impl Fn(Note) -> Note) -> Note {
    wanted(Note { step: Hz(220.0) / HOST.doubled(), wave: Wave::Saw, width: 0.3, sub: Sub::Oct1, sync: None, pair: PairSet { index: 0.6, ..Note::NO_PAIR }, clock: None })
}
/// What `f` gives for so many samples at `SR`, counted.
fn fast(samples: usize, mut f: impl FnMut(Rate<Twice>, usize) -> f32) -> Vec<f32> {
    (0..samples).map(|n| f(HOST.doubled(), n)).collect()
}

/// Patches save numbers. If this fails, a part was put anywhere but at the end of its list.
#[test]
fn numbers_never_change() {
    fn ids<T: ?Sized, H>(l: &[Info<T, H>]) -> Vec<&'static str> {
        l.iter().map(|i| i.id).collect()
    }
    assert_eq!(ids(OSCILLATORS), ["monor82", "polys78", "monom70", "polyr82", "duoa78", "quadr78", "digiy83", "stringa74", "tablep82", "gride71"]);
    assert_eq!(ids(HIGH_PASSES), ["off", "polyr82", "duoa78", "quadr78", "monok78", "monok78late"]);
    assert_eq!(ids(FILTERS), ["monom70", "monor82", "polys78", "duoa78", "octaob80", "bassr81", "monok78", "monok78late", "twiny77", "gride71", "monoob74"]);
    assert_eq!(ids(ENVELOPES), ["monor82", "monom70", "polyr82", "duoa78"]);
    assert_eq!(ids(LFOS), ["monor82", "polys78", "polyr82", "duoa78", "quadr78"]);
    assert_eq!(ids(SAMPLERS), ["duoa78", "quadr78"]);
    assert_eq!(ids(AMPS), ["polys78", "quadr78"]);
    assert_eq!(ids(CHORUSES), ["off", "polyr82", "quadr78", "stringa74", "twiny77"]);
    assert_eq!(ids(RING_MODS), ["off", "twiny77"]);
    assert_eq!(Wave::ALL.iter().map(|w| w.name()).collect::<Vec<_>>(), ["Saw", "Triangle", "Square", "Pulse", "Shark", "Wide", "Narrow", "Saw+Pulse", "Sine", "8'", "4'", "8'+4'", "Opens", "Synced", "Folds", "Vowels", "Choir", "Bells"]);
    assert_eq!(LfoWave::ALL.iter().map(|w| w.name()).collect::<Vec<_>>(), ["Triangle", "Square", "Random", "Noise", "Sine", "Saw", "Fall"]);
}

#[test]
fn every_oscillator_plays_every_wave_in_tune_and_at_one_level() {
    for i in OSCILLATORS {
        assert!(Wave::ALL.iter().all(|w| i.has.waves.contains(&i.has.wave(*w))));
        for &wave in i.has.waves {
            let mut o = (i.make)(&MAKE);
            o.key(Key::First);
            let s = play(&mut *o, note(|n| Note { wave, ..n }));
            let level = rms(&s.iter().map(|s| s.wave).collect::<Vec<_>>());
            assert!((0.4..1.3).contains(&level), "{} {wave:?}: {level}", i.id);
            let cycles = s.iter().filter(|s| s.wrap.is_some()).count();
            assert!((21..=23).contains(&cycles), "{} {wave:?}: {cycles} cycles", i.id);
            assert!(s.iter().all(|s| s.pulse.abs() < 1.5 && s.wrap.is_none_or(|w| (0.0..=1.0).contains(&w))));
            let mean = s.iter().map(|s| s.wave).sum::<f32>() / s.len() as f32;
            assert!(mean.abs() < 0.1, "{} {wave:?}: mean {mean}", i.id);
        }
        for &sub in i.has.subs {
            let s = play(&mut *(i.make)(&MAKE), note(|n| Note { sub, ..n }));
            assert!(rms(&s.iter().map(|s| s.sub).collect::<Vec<_>>()) > 0.3, "{} {sub:?}", i.id);
        }
        let mut o = (i.make)(&MAKE);
        assert!(!i.has.subs.is_empty() || play(&mut *o, note(|n| n)).iter().all(|s| s.sub == 0.0));
        assert!((1200.0 * (o.hz(Pitch(69.0)).0 / 440.0).log2()).abs() < 5.0);
    }
}

#[test]
fn width_and_sync_are_where_the_list_says() {
    let changes = |i: &Info<dyn Oscillator, OscillatorHas>, wave, a: Note| {
        let (x, y) = (play(&mut *(i.make)(&MAKE), note(|n| Note { wave, ..n })), play(&mut *(i.make)(&MAKE), Note { wave, ..a }));
        x.iter().zip(&y).any(|(x, y)| (x.wave - y.wave).abs() > 0.01)
    };
    for i in OSCILLATORS {
        assert_eq!(changes(i, i.has.wave(Wave::Pulse), note(|n| Note { width: 0.9, ..n })), i.has.width, "{}", i.id);
        assert_eq!(changes(i, i.has.wave(Wave::Saw), note(|n| Note { sync: Some(0.5), ..n })), i.has.syncs, "{}", i.id);
    }
}

/// Its waves are sampled and its places jump, so it names the tables it takes by number.
#[test]
fn the_wavetables_are_the_ones_they_are_called() {
    use synth_dsp::wavetable::NAMES;
    assert_eq!([0, 4, 7, 16, 17, 23].map(|t| NAMES[t]), ["Saw Opens", "Sync Saw", "Folding", "Vowels", "Choir", "Bells"]);
    let i = OSCILLATORS.iter().find(|i| i.id == "tablep82").unwrap();
    let bright = |width| {
        let s = play(&mut *(i.make)(&MAKE), note(|n| Note { wave: Wave::Opens, width, ..n }));
        rms(&s[200..].windows(2).map(|w| w[1].wave - w[0].wave).collect::<Vec<_>>())
    };
    assert!(bright(0.9) > 3.0 * bright(0.0), "it opens");
}

#[test]
fn keys_of_one_clock_keep_their_octaves_in_step() {
    use synth_dsp::divider::Divider;
    let part = OSCILLATORS.iter().find(|i| i.id == "stringa74").unwrap();
    assert!(OSCILLATORS.iter().filter(|i| i.has.clocked()).count() == 1);
    let mut clock = Divider::default();
    clock.tune(-12.0, SR);
    let at = |c: &Divider, key: u8, off| Clock { phase: c.phase(key), rate: c.rate(key), key, off, apart: false };
    let (mut low, mut high) = ((part.make)(&MAKE), (part.make)(&MAKE));
    let mut last = 0.0;
    for n in 0..96000 {
        let bend = if (20000..30000).contains(&n) { 0.3 } else { 0.0 };
        let a = low.next(&note(|n| Note { wave: Wave::Four, width: 0.0, clock: Some(at(&clock, 45, bend)), ..n })).wave;
        // the higher key comes later, and is the same wave as the lower one's 4' all the same, also after both were bent
        if n > 5000 {
            let b = high.next(&note(|n| Note { wave: Wave::Eight, width: 0.0, clock: Some(at(&clock, 57, bend)), ..n })).wave;
            assert!((a - b).abs() < 1e-2, "{n}: {a} {b}");
        }
        clock.advance(1);
        last = a;
    }
    // another key without a new start: no step beyond the wave's own
    clock.advance(1);
    let next = low.next(&note(|n| Note { wave: Wave::Four, width: 0.0, clock: Some(at(&clock, 46, 0.0)), ..n })).wave;
    assert!((next - last).abs() < 0.3, "{last} {next}");
}

#[test]
fn a_pair_hears_its_settings_and_its_keys() {
    let bright = |s: &[Sound]| rms(&s.windows(2).map(|w| w[1].wave - w[0].wave).collect::<Vec<_>>());
    for i in OSCILLATORS.iter().filter(|i| i.has.pair) {
        let sound = |pair| {
            let mut o = (i.make)(&MAKE);
            o.key(Key::First);
            play(&mut *o, note(|n| Note { wave: i.has.waves[0], pair, ..n }))
        };
        let base = bright(&sound(Note::NO_PAIR));
        let set = PairSet { index: 0.7, ..Note::NO_PAIR };
        assert!(bright(&sound(set)) > 1.5 * base);
        assert!(bright(&sound(PairSet { ratio: 7.0, ..set })) > 1.5 * bright(&sound(set)));
        assert!(bright(&sound(PairSet { feedback: 1.0, ..set })) > 1.2 * bright(&sound(set)));
        // it plucks: the index falls while the key is held
        let s = sound(PairSet { env: IndexEnvelope { attack_s: 0.001, decay_s: 0.05, sustain: 0.0 }, ..set });
        assert!(bright(&s[..960]) > 1.2 * bright(&s[7200..]));
    }
}

#[test]
fn every_filter_passes_the_same_level_and_opens_at_its_cutoff() {
    for i in FILTERS {
        let through = |hz: f32, cutoff, level: f32, res| {
            let mut f = (i.make)(&MAKE);
            let y: Vec<f32> = fast(19200, |rate, n| f.next(level * (TAU * hz * n as f32 / SR).sin(), Hz(cutoff), res, rate));
            rms(&y[9600..]) / (level * std::f32::consts::FRAC_1_SQRT_2)
        };
        let small = through(200.0, 10000.0, 0.02, 0.0);
        assert!((0.8..1.25).contains(&small), "{}: {small}", i.id);
        let loud = through(200.0, 10000.0, 1.0, 0.0);
        assert!((0.55..1.2).contains(&loud), "{}: loud {loud}", i.id);
        let above = through(4000.0, 500.0, 0.02, 0.0);
        // 12 dB per octave leaves 1/64, 24 dB next to nothing
        assert!(above < if ["octaob80", "monok78", "monok78late", "twiny77", "monoob74"].contains(&i.id) { 0.02 } else { 0.01 }, "{}: three octaves above {above}", i.id);
    }
}

#[test]
fn only_a_pair_has_a_high_pass_of_its_own() {
    for i in FILTERS {
        let through = |high| {
            let mut f = (i.make)(&MAKE);
            rms(&fast(19200, |rate, n| f.next_pair(0.1 * (TAU * 200.0 * n as f32 / SR).sin(), high, Hz(5000.0), 0.0, rate))[9600..])
        };
        let [open, shut, peak] = [(4.0, 0.0), (11.0, 0.0), (200f32.log2(), 1.0)].map(|(log_hz, resonance)| through(HighHalf { log_hz, resonance }));
        if i.id == "twiny77" {
            assert!(shut < 0.02 * open && (4.0..6.0).contains(&(peak / open)), "{open} {shut} {peak}");
        } else { assert!(open == shut && open == peak, "{}", i.id) }
    }
}

#[test]
fn every_filter_rings_at_its_cutoff_when_resonance_is_full() {
    for i in FILTERS {
        // these only answer a knock
        let dies = ["octaob80", "bassr81", "twiny77", "monoob74"].contains(&i.id);
        for cutoff in [200.0, 1000.0, 4000.0] {
            // the capacitors in this one's loop leave it hardly any resonance so low
            if i.id == "bassr81" && cutoff < 1000.0 { continue }
            let mut f = (i.make)(&MAKE);
            let y: Vec<f32> = fast(96000, |rate, n| f.next(if n < 50 { 0.5 } else { 0.0 }, Hz(cutoff), 1.0, rate));
            let (first, last) = (&y[100..100 + (SR * 10.0 / cutoff) as usize], &y[48000..]);
            let y = if dies { first } else { last };
            let hz = y.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32 * SR / y.len() as f32;
            let level = rms(y);
            assert!((hz / cutoff).log2().abs() < 0.12, "{} at {cutoff}: {hz} Hz", i.id);
            assert!((if dies { 0.01 } else { 0.1 }..3.0).contains(&level), "{} at {cutoff}: level {level}", i.id);
            // with a Q of about 90 so low, it dies away more slowly
            let left = if i.id == "monoob74" && cutoff < 1000.0 { 0.03 } else { 0.01 };
            assert!(!dies || rms(last) < left * level, "{} at {cutoff} goes on: {}", i.id, rms(last));
        }
    }
}

#[test]
fn a_high_pass_works_only_on_its_side() {
    for i in HIGH_PASSES {
        let mut h = (i.make)(&MAKE);
        let worked: Vec<bool> = [Side::Before, Side::After].iter().map(|s| *fast(5000, |rate, _| h.next(*s, 1.0, Hz(500.0), 0.0, rate)).last().unwrap() < 0.01).collect();
        let want = match i.id { "off" => [false, false], "quadr78" | "monok78" | "monok78late" => [true, false], _ => [false, true] };
        assert_eq!(worked, want, "{}", i.id);
    }
}

#[test]
fn a_high_pass_rings_only_if_the_list_says_so() {
    for i in HIGH_PASSES {
        let mut h = (i.make)(&MAKE);
        let y: Vec<f32> = fast(96000, |rate, n| h.next(Side::Before, if n < 50 { 0.5 } else { 0.0 }, Hz(1000.0), 1.0, rate));
        assert_eq!((0.1..3.0).contains(&rms(&y[48000..])), i.has.resonance, "{}", i.id);
    }
}

const SET: EnvelopeSet = EnvelopeSet { adsr: Adsr { attack_s: 0.01, decay_s: 0.2, sustain: 0.5, release_s: 0.1 }, tail: false };

#[test]
fn every_envelope_opens_holds_and_ends() {
    for (n, i) in ENVELOPES.iter().enumerate() {
        let mut s = EnvelopeSlot::new(&MAKE);
        s.choose(n);
        assert!(!s.active() && s.next(&SET, 48000.0) == 0.0);
        s.trigger();
        let held = (0..48000).map(|_| s.next(&SET, 48000.0)).last().unwrap();
        assert!((0.49..=1.0).contains(&held) && s.active(), "{}: {held}", i.id);
        s.release();
        let left = (0..48000).find(|_| { s.next(&SET, 48000.0); !s.active() });
        assert!(left.is_some_and(|n| n < 24000), "{}: {left:?}", i.id);
    }
}

#[test]
fn a_change_of_envelope_makes_no_step() {
    for from in 0..ENVELOPES.len() {
        for to in 0..ENVELOPES.len() {
            for (wait, release) in [(200, false), (3000, false), (20000, false), (20000, true)] {
                let mut s = EnvelopeSlot::new(&MAKE);
                s.choose(from);
                s.trigger();
                (0..wait).for_each(|_| { s.next(&SET, 48000.0); });
                if release { s.release() }
                let mut last = s.next(&SET, 48000.0);
                s.choose(to);
                for _ in 0..4800 {
                    let v = s.next(&SET, 48000.0);
                    assert!((v - last).abs() < 0.03, "{from} to {to} after {wait}: {last} to {v}");
                    last = v;
                }
                s.release();
                (0..96000).for_each(|_| { s.next(&SET, 48000.0); });
                assert!(!s.active(), "{from} to {to} never ends");
            }
        }
    }
}

#[test]
fn every_lfo_keeps_its_rate_and_range() {
    for i in LFOS {
        assert!(LfoWave::ALL.iter().all(|w| i.has.waves.contains(&i.has.wave(*w))));
        for &wave in i.has.waves {
            let mut l = (i.make)(&MAKE);
            let v: Vec<_> = (0..48000).map(|_| l.next(5.0, wave, 48000.0)).collect();
            let cycles = v.iter().filter(|v| v.1).count();
            assert!((4..=6).contains(&cycles), "{} {wave:?}: {cycles}", i.id);
            assert!(v.iter().all(|v| v.0.abs() <= 1.001), "{} {wave:?}", i.id);
            assert!(v.iter().map(|v| v.0).fold(0.0, f32::max) > 0.4, "{} {wave:?}", i.id);
        }
        if let Some(delay) = i.has.delay {
            assert!(delay(10.0, 0.0) == 1.0 && delay(0.0, 1.0) < 1e-6, "{}", i.id);
            assert!(delay(100.0, 1.0) > 0.99);
        }
    }
}

#[test]
fn every_sampler_steps() {
    for i in SAMPLERS {
        let mut s = (i.make)(&MAKE);
        let mut last = 0.0;
        let mut steps = 0;
        for n in 0..48000 {
            let cycle = n % 4800 == 0;
            let v = s.next(&Sample { source: Source::Noise, osc: [0.0; 2], cycle, key: false, by_key: false, rate_hz: 10.0, lag_s: 0.0005 }, 48000.0);
            assert!(v.abs() < 2.5);
            if n % 4800 == 4700 {
                steps += ((v - last) as f32).abs().gt(&0.001) as u32;
                last = v;
            }
        }
        assert!(steps >= 8, "{}: {steps}", i.id);
    }
}

#[test]
fn amps_and_choruses_keep_the_level() {
    let tone: Vec<f32> = (0..24000).map(|n| 0.05 * (TAU * 300.0 * n as f32 / SR).sin()).collect();
    for i in AMPS {
        let mut a = (i.make)(&MAKE);
        let g = rms(&tone.iter().map(|&x| a.next([x; 2], 0.5)[0]).collect::<Vec<_>>()) / rms(&tone);
        assert!((0.9..1.1).contains(&g), "{}: {g}", i.id);
    }
    let mut noise = synth_dsp::Noise::new(1);
    let mut soft = 0.0;
    let noise: Vec<f32> = (0..96000).map(|_| { soft += 0.1 * (noise.next() - soft); soft }).collect();
    for i in CHORUSES {
        for setting in 0..i.has.len().max(1) {
            let mut c = (i.make)(&MAKE);
            let g = rms(&noise.iter().map(|&x| c.next([x; 2], setting)[0]).collect::<Vec<_>>()) / rms(&noise);
            assert!((0.8..1.2).contains(&g), "{} {setting}: {g}", i.id);
        }
    }
}

#[test]
fn a_ring_modulator_moves_a_tone_to_both_sides_and_sweeps_with_the_key() {
    let tone: Vec<f32> = (0..96000).map(|n| (TAU * 1000.0 * n as f32 / SR).sin()).collect();
    let level = |x: &[f32], hz: f32| {
        let (a, b) = x.iter().enumerate().fold((0.0, 0.0), |(a, b), (n, v)| {
            let t = std::f64::consts::TAU * hz as f64 * n as f64 / SR as f64;
            (a + *v as f64 * t.cos(), b + *v as f64 * t.sin())
        });
        2.0 * (a * a + b * b).sqrt() / x.len() as f64
    };
    for i in RING_MODS {
        let play = |set: RingSet, key| {
            let mut r = (i.make)(&MAKE);
            if key { r.key() }
            tone.iter().map(|&x| r.next([x, -x], &set)).inspect(|y| assert!(y[0] == -y[1])).map(|y| y[0]).collect::<Vec<_>>()
        };
        let set = RingSet { mix: 1.0, log_hz: 200f32.log2(), depth: 0.0, attack_s: 0.001, decay_s: 1.0 };
        assert_eq!(play(RingSet { mix: 0.0, ..set }, true), tone, "{}: passes the sound when it is down", i.id);
        if i.id == "off" { assert_eq!(play(set, true), tone); continue }
        let x = play(set, true);
        assert!(level(&x, 1000.0) < 0.01 && [800.0, 1200.0].iter().all(|hz| (level(&x, *hz) - 0.5).abs() < 0.01), "{}", i.id);
        // half the depth is up to 2.75 octaves, and it comes back
        let swept = play(RingSet { depth: 0.5, decay_s: 0.2, ..set }, true);
        assert!(level(&swept[..9600], 1200.0) < 0.3 && level(&swept[76800..], 1200.0) > 0.4, "{}", i.id);
        assert!(level(&play(RingSet { depth: 0.5, ..set }, false), 1200.0) > 0.4, "{}: no key", i.id);
    }
}

#[test]
fn a_slot_fades_and_makes_one_change_at_a_time() {
    struct Level(f32);
    impl Part for Level {}
    const LIST: &[Info<Level>] = &[
        Info { id: "a", from: "", has: (), make: |_| Box::new(Level(0.0)) },
        Info { id: "b", from: "", has: (), make: |_| Box::new(Level(1.0)) },
        Info { id: "c", from: "", has: (), make: |_| Box::new(Level(-1.0)) },
    ];
    let mut s = Slot::new(LIST, &MAKE, 48000.0);
    let mut last = 0.0;
    for n in 0..2000 {
        s.choose(if n < 100 { 1 } else { 2 }, false);
        let v = s.run(|_, p| p.0);
        assert!((v - last).abs() < 0.005, "{n}: {last} to {v}");
        last = v;
    }
    assert_eq!(last, -1.0);
    s.choose(1, true);
    assert_eq!(s.run(|_, p| p.0), 1.0);
    s.choose(99, true);
    assert_eq!(s.run(|_, p| p.0), -1.0, "a part from a later version: the last there is");
}

#[test]
fn a_high_pass_is_on_the_side_its_line_says() {
    for i in HIGH_PASSES {
        let side = (i.make)(&Make { sample_rate: 48000.0, voice: 0 }).side();
        assert_eq!(side == Some(Side::After), i.has.after, "{}", i.id);
    }
}
