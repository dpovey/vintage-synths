//! Alone in its binary, because it counts every allocation of its thread.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use synth_dsp::fx::{Slot, every};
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
    }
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
