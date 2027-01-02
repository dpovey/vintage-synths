//! Alone in its binary, because it counts every allocation of its thread.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use synth_dsp::breadboard::{Board, Workbench, read_changes};
use synth_dsp::fx::{Slot, every, rat};
use synth_dsp::shifter::{self, Shifter, Side};
use synth_dsp::tape::{Key, Machine, Settings, Song};

thread_local!(static COUNT: Cell<usize> = const { Cell::new(0) });
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

#[test]
fn effects_neither_allocate_nor_free_while_they_run() {
    for info in every() {
        let mut s = Slot::new(info, 48000.0);
        let settings: Vec<Vec<f32>> = [0.0, 1.0].iter().map(|t| info.knobs.iter().map(|k| k.min + t * (k.max - k.min)).collect()).collect();
        let (mut l, mut r) = ([0.1; 512], [0.1; 512]);
        let before = COUNT.get();
        // the silence from 600 on lasts 8.5 s, and up to 36 for an effect that takes longer to come to rest
        for i in 0..4000 {
            if i >= 1400 && !s.sounding() { break }
            s.process(i % 50 < 40 || i > 600, &settings[if i > 600 { 0 } else { i / 7 % 2 }], &mut l, &mut r);
            if i == 300 { s.clear() }
            (l, r) = ([if i < 400 { 0.1 } else { 0.0 }; 512], [if i < 600 { 0.1 } else { 0.0 }; 512]);
        }
        assert_eq!(COUNT.get(), before, "{}", info.name);
        // and it came to rest, where it goes another way
        assert!(!s.sounding(), "{}", info.name);
        // woken by a second note, with the knobs elsewhere; then once more as they were
        for v in [&settings[1], &settings[0]] {
            for _ in 0..4 { s.process(true, v, &mut [0.0; 512], &mut [0.0; 512]) }
            for _ in 0..8 { s.process(true, v, &mut [0.1; 512], &mut [-0.1; 512]) }
            for _ in 0..4000 { if !s.sounding() { break } s.process(true, &settings[0], &mut [0.0; 512], &mut [0.0; 512]) }
            assert!(!s.sounding(), "{}", info.name);
        }
        assert_eq!(COUNT.get(), before, "{}", info.name);
    }
}

/// The second of a kind is made from copies of what the first came to rest with, and a copied `Vec` has no room to spare. Loud noise and knobs that jump bring out what a circuit does
/// only when it is hard to solve.
#[test]
fn a_second_effect_neither_allocates_nor_frees_in_loud_noise() {
    let mut bad = vec![];
    for info in every() {
        let _first = Slot::new(info, 48000.0);
        let (mut s, mut noise) = (Slot::new(info, 48000.0), synth_dsp::Noise::new(3));
        let (mut v, mut l, mut r) = (vec![0.0; info.knobs.len()], [0.0; 128], [0.0; 128]);
        let before = COUNT.get();
        for i in 0..300 {
            if i % 10 == 0 { for (v, k) in v.iter_mut().zip(info.knobs) { *v = k.min + (k.max - k.min) * (0.5 + 0.5 * noise.next()) } }
            for x in l.iter_mut().chain(&mut r) { *x = if i % 40 < 30 { 8.0 * noise.next() } else { 0.0 } }
            s.process(true, &v, &mut l, &mut r);
        }
        if COUNT.get() != before { bad.push((info.name, COUNT.get() - before)) }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn the_tape_machine_neither_allocates_nor_frees_while_it_runs() {
    let mut m = Machine::new(48000.0);
    let base = Settings { key: Key::Stop, speed: 1.7, reverse: true, motor_s: 0.1, looped: true, wow: 1.0, drive: 1.0, input: 1.0, tape: 1.0, record_bar: 1, bars: 1, play_bar: 2 };
    let (mut l, mut r) = ([0.1; 512], [0.1; 512]);
    let before = COUNT.get();
    for i in 0..800 {
        let key = [Key::Record, Key::Play, Key::Stop, Key::Song][i / 100 % 4];
        let song = Song { playing: i % 400 < 390, beat: (i % 170) as f64 * 0.05, tempo: 280.0, beats_in_bar: 4.0 };
        m.process(&Settings { key, ..base.clone() }, &song, &mut l, &mut r);
        std::hint::black_box((m.reading(), m.busy()));
        if i == 450 { m.clear() }
        (l, r) = ([0.1; 512], [0.1; 512]);
    }
    assert_eq!(COUNT.get(), before);
}

#[test]
fn the_chip_echo_neither_allocates_nor_frees_while_it_runs() {
    use synth_dsp::chip_echo::{ChipEcho, Settings};
    let mut e = ChipEcho::new(48000.0);
    let (mut l, mut r) = ([0.1; 512], [0.1; 512]);
    let before = COUNT.get();
    for i in 0..1000 {
        let odd = i / 7 % 2 == 1;
        e.process(&Settings { level: if odd { 4.0 } else { 1.0 }, time: if odd { 0.05 } else { 0.5 }, feedback: if i < 300 { 1.0 } else { 0.2 }, depth: odd as u8 as f32, vibrato: odd, on: !odd, split: odd, ..Settings::default() }, &mut l, &mut r);
        std::hint::black_box((e.reading(), e.tail_s()));
        if i == 450 { e.clear() }
        // long enough in silence to rest
        (l, r) = ([if i < 500 { 0.1 } else { 0.0 }; 512], [0.0; 512]);
    }
    assert_eq!(COUNT.get(), before);
}

#[test]
fn the_pedal_chorus_neither_allocates_nor_frees_while_it_runs() {
    use synth_dsp::pedal_chorus::{PedalChorus, Settings};
    let mut c = PedalChorus::new(48000.0);
    let (mut l, mut r) = ([0.1; 512], [0.1; 512]);
    let before = COUNT.get();
    for i in 0..600 {
        let odd = i / 7 % 2 == 1;
        c.process(&Settings { rate: 1.0 - odd as u8 as f32, depth: odd as u8 as f32, on: i % 5 != 0 }, &mut l, &mut r);
        if i == 250 { c.clear() }
        // long enough in silence to rest
        (l, r) = ([if i < 300 { 0.1 } else { 0.0 }; 512], [0.0; 512]);
    }
    assert_eq!(COUNT.get(), before);
}

#[test]
fn the_pedal_echo_neither_allocates_nor_frees_while_it_runs() {
    use synth_dsp::pedal_echo::{PedalEcho, Settings};
    let mut e = PedalEcho::new(48000.0);
    let (mut l, mut r) = ([0.1; 512], [0.1; 512]);
    let before = COUNT.get();
    for i in 0..1000 {
        let odd = i / 7 % 2 == 1;
        e.process(&Settings { time: if odd { 0.05 } else { 0.25 }, intensity: if i < 300 { 1.0 } else { 0.2 }, echo: odd as u8 as f32, on: !odd }, &mut l, &mut r);
        std::hint::black_box(e.tail_s());
        if i == 450 { e.clear() }
        // long enough in silence to rest
        (l, r) = ([if i < 500 { 0.1 } else { 0.0 }; 512], [0.0; 512]);
    }
    assert_eq!(COUNT.get(), before);
}

#[test]
fn the_pitch_shifter_neither_allocates_nor_frees_while_it_runs() {
    let mut s = Shifter::new(48000.0);
    let side = |i: usize| Side { level: 1.0, feedback: 0.9, cents: [14.0, -1200.0, 1200.0][i % 3], wander: 5.0, delay_s: [0.0, 0.065, 0.12][i % 3] };
    let (mut l, mut r) = ([0.1; 512], [0.1; 512]);
    let before = COUNT.get();
    for i in 0..800 {
        let on = i % 200 < 180;
        s.process(&shifter::Settings { on, clean: i / 50 % 2 == 0, link: i / 70 % 2 == 0, sides: [side(i / 30), side(i / 40)], dry: 1.0, wet: 1.0 }, &mut l, &mut r);
        std::hint::black_box(s.reading());
        if i == 450 { s.clear() }
        (l, r) = ([if i < 700 { 0.1 } else { 0.0 }; 512], [0.1; 512]);
    }
    assert_eq!(COUNT.get(), before);
}

/// Taking a new circuit over, playing both and going on by itself, whatever was changed. Only the board, on its own thread, builds one and frees one.
#[test]
fn a_circuit_changes_without_the_player_allocating_or_freeing() {
    let rate = 192e3;
    let (mut board, mut player, _) = Board::<2>::new(rat::parts(), vec![], &[0.15; 2], rate, Some(rat::WRITTEN), false).unwrap();
    for changes in ["", "C8 = 10n", "D1 out", "X1 + capacitor 47n clipped ground", "C7.2 > nowhere", ""] {
        board.set(read_changes(changes, board.stock()).0).unwrap();
        let before = COUNT.get();
        for block in 0..20 {
            player.begin();
            player.turn(0, 0.02 * block as f64);
            for i in 0..512 { std::hint::black_box(player.process([0.2 * (i as f64 * 0.01).sin(); 2])); }
            if block == 1 { player.clear() }
        }
        assert_eq!(COUNT.get(), before, "{changes}");
    }
    // one that gets too dear gives way to the one before it, that one to the stock circuit, and the rests come and go meanwhile
    board.dearest(150.0);
    for (i, changes) in ["C8 = 10n", "C8 = 10n\nR8 = 1k", "C8 = 10n\nD1 out"].into_iter().enumerate() {
        board.set(read_changes(changes, board.stock()).0).unwrap();
        for _ in 0..2 { board.look(&[0.1 * (i + 1) as f64, 0.15]); }
        let (mut noise, before) = (synth_dsp::Noise::new(5), COUNT.get());
        let mut go_on = |blocks: usize, loud: f64| for _ in 0..blocks { player.begin(); for _ in 0..512 { std::hint::black_box(player.process([loud * noise.next() as f64, loud * noise.next() as f64])); } };
        go_on(20, 0.0);
        if changes.contains("D1") { go_on(100, 10.0) }
        player.clear();
        assert_eq!(COUNT.get(), before, "{changes}");
    }
    assert!(board.look(&[0.3, 0.15]).fell.is_some() && board.changes().is_empty());
    // a reset brings those back, and then takes one that waits
    for waits in [false, true] {
        if waits { board.set(read_changes("C8 = 33n", board.stock()).0).unwrap(); }
        let before = COUNT.get();
        for _ in 0..2 { player.renew(); for _ in 0..512 { std::hint::black_box(player.process([0.1; 2])); } }
        assert_eq!(COUNT.get(), before);
        assert!(board.look(&[0.3, 0.15]).fell.is_none() && board.changes() == read_changes(if waits { "C8 = 33n" } else { "C8 = 10n\nD1 out" }, board.stock()).0);
    }
}

/// The same as a plug-in has it, with the thread of its window, knobs that move where the circuit rests, and a reset by the host.
#[test]
fn a_pedal_whose_circuit_is_changed_neither_allocates_nor_frees() {
    let bench = Workbench::new(rat::parts());
    let knobs = |i: usize| [0.3 + 0.1 * (i / 40 % 5) as f32, 0.5, 0.7];
    let at = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let block = at.clone();
    bench.follow(Some(Box::new(move || rat::turns(&knobs(block.load(std::sync::atomic::Ordering::Relaxed))))));
    let mut slot = Slot::with(&rat::INFO, rat::live(&bench, 48000.0, &knobs(0)), 48000.0);
    for changes in ["D1 = red-LED", "D1 out\nX1 + resistor 100k chip-plus ground", ""] {
        assert!(bench.set(read_changes(changes, bench.stock()).0, true));
        let mut taken = 0;
        for i in 0..400 {
            let (mut l, mut r) = ([0.1; 256], [-0.1; 256]);
            let before = COUNT.get();
            at.store(i, std::sync::atomic::Ordering::Relaxed);
            slot.process(true, &knobs(i), &mut l, &mut r);
            if i % 130 == 129 { slot.clear() }
            assert_eq!(COUNT.get(), before, "{changes:?}, block {i}");
            if !bench.look().busy { taken += 1 } else { std::thread::sleep(std::time::Duration::from_millis(5)) }
        }
        assert!(taken > 100, "{changes:?} was never heard");
    }
    bench.stop();
}

#[test]
fn the_tape_echo_neither_allocates_nor_frees_while_it_runs() {
    use synth_dsp::{tape_echo::{Mode, Settings, TapeEcho}, value::Position};
    for rate in [48_000.0, 96_000.0] {
        let mut it = TapeEcho::new(rate);
        let (mut l, mut r) = ([0.1; 512], [0.1; 512]);
        let before = COUNT.get();
        for i in 0..400 {
            let (on, turn) = (i / 50 % 2 == 0, i as f32 / 400.0);
            let s = Settings {
                input: 2.0, direct: on, chorus: on, chorus_rate: turn, echo: i % 90 > 9, mode: Mode::ALL[i / 30 % 6], volume: turn, time: 0.2 + 0.5 * turn as f64, intensity: turn, single: !on,
                sound_on_sound: i > 200, reverb: turn, bass: turn, treble: 1.0 - turn, split: on, wear: turn,
            };
            it.process(&s, &mut l, &mut r);
            std::hint::black_box((it.reading(), it.tail_s()));
            if i == 250 { it.clear() }
            (l, r) = ([if i < 300 { 0.1 } else { 0.0 }; 512], [0.1; 512]);
        }
        assert_eq!(COUNT.get(), before);
    }
}
