//! Calls the player as an output would, faster than real time and with nothing listening.

use super::*;
use crate::clap::Face;
use crate::synths::{self, Entry};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// Counts what the calls marked by `counted` ask of the memory allocator.
struct Counting;
thread_local! {
    static COUNT: Cell<Option<usize>> = const { Cell::new(None) };
}
fn note() {
    let _ = COUNT.try_with(|c| c.set(c.get().map(|n| n + 1)));
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { note(); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { note(); unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { note(); unsafe { System.realloc(p, l, n) } }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

struct Bench {
    link: Link,
    player: Player,
    allocations: usize,
}

impl Bench {
    fn new() -> Self {
        Self { link: Link::default(), player: Player::new(), allocations: 0 }
    }

    /// As `Audio::put`.
    fn put(&self, e: &Entry) -> Face {
        let mut s = Synth::new(&e.synth);
        let face = s.face();
        s.activate(48000.0);
        assert!(self.link.enter.push(s).is_ok());
        self.link.between.store(false, Release);
        face
    }

    /// The loudest sample of this many seconds, in blocks of 128.
    fn play(&mut self, seconds: f32) -> f32 {
        let (mut out, mut peak) = ([0.0; 256], 0.0_f32);
        for _ in 0..(seconds * 48000.0 / 128.0) as usize {
            COUNT.set(Some(0));
            self.player.render(&self.link, &mut out, 2);
            self.allocations += COUNT.take().unwrap();
            peak = out.iter().fold(peak, |p, x| p.max(x.abs()));
        }
        peak
    }

    /// As `Audio::take`.
    fn take(&mut self) -> Synth {
        self.link.between.store(true, Release);
        self.link.leave.store(true, Release);
        self.play(0.02);
        self.link.left.pop().expect("the synth has faded out within 20 ms")
    }
}

#[test]
fn every_synth_plays_without_allocating() {
    for e in synths::ALL {
        let mut b = Bench::new();
        b.put(e);
        assert!(b.play(0.2) < 1e-3, "{} is not silent at first", e.id);
        // a tom on most drum machines, but the CR-78 has none
        let key = if ["drumr78", "drumk66"].contains(&e.id) { 36 } else { 48 };
        b.link.send([0x90, key, 100]);
        assert!(b.play(0.5) > 0.02, "{} is silent", e.id);
        for m in [[0xE0, 0, 100], [0xB0, 1, 90], [0xB0, 74, 30], [0xB0, 64, 127], [0xD0, 80, 0], [0xA0, key, 80], [0x80, key, 0]] { b.link.send(m) }
        // a drum rings as long as it does, whatever the pedal
        assert!(b.play(0.2) > 1e-3 || e.id.starts_with("drum"), "{} ignores the pedal", e.id);
        b.link.release();
        b.play(8.0);
        assert!(b.play(0.2) < 1e-3, "{} doesn't let go", e.id);
        drop(b.take());
        assert_eq!(b.allocations, 0, "{} allocates on the audio thread", e.id);
    }
}

#[test]
fn a_reset_does_not_allocate() {
    for e in synths::ALL {
        let mut s = Synth::new(&e.synth);
        s.activate(48000.0);
        s.start();
        let (mut l, mut r) = ([0.0; 512], [0.0; 512]);
        s.process(&[[0x90, 48, 100], [0x90, 55, 100]], &mut l, &mut r);
        // as a host's: the wrapper resets the synth when processing starts again
        s.stop();
        COUNT.set(Some(0));
        s.start();
        assert_eq!(COUNT.take(), Some(0), "{} allocated", e.id);
        s.process(&[], &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|x| *x == 0.0), "{} sounds on", e.id);
    }
}

#[test]
fn changing_synth_leaves_no_note_behind() {
    let mut b = Bench::new();
    for e in synths::ALL {
        b.put(e);
        assert!(b.play(0.2) < 1e-3, "{} plays the last one's note", e.id);
        for n in [48, 52, 55] { b.link.send([0x90, n, 100]) }
        assert!(b.play(0.3) > 0.02, "{} is silent", e.id);
        drop(b.take());
        assert_eq!(b.play(0.1), 0.0, "{} still sounds", e.id);
    }
    // the last key played between two synths is for the next one
    b.link.send([0x90, 48, 100]);
    b.play(0.1);
    b.put(&synths::ALL[0]);
    assert!(b.play(0.3) > 0.02, "a note played during the change is lost");
}

#[test]
fn a_leaving_synth_fades_without_a_step() {
    let mut b = Bench::new();
    b.put(&synths::ALL[0]);
    b.link.send([0x90, 24, 127]);
    b.play(0.5);
    b.link.leave.store(true, Release);
    let mut out = [0.0; 1024 * 6];
    b.player.render(&b.link, &mut out, 6);
    let last = out.chunks(6).position(|f| f[0] != 0.0).map(|_| out.chunks(6).rposition(|f| f[0] != 0.0).unwrap()).unwrap();
    assert!((400..=480).contains(&last), "{last}");
    assert!(out.chunks(6).all(|f| f[2..] == [0.0; 4]), "only the first two channels sound");
}

#[test]
fn saved_state_comes_back_and_a_damaged_one_does_no_harm() {
    for e in synths::ALL {
        let b = Bench::new();
        let f = b.put(e);
        let fresh = f.save();
        let text = String::from_utf8(fresh[8..].to_vec()).unwrap();
        // another value for the volume, another window size, a binding
        let mut state: serde_json::Value = serde_json::from_str(&text).unwrap();
        let level = ["volume", "level1", "out1_level"].into_iter().find(|l| !state["params"][l].is_null()).expect(e.id);
        state["params"][level]["f32"] = 0.25.into();
        let (w, h) = f.size();
        state["fields"]["window"] = format!(r#"{{"size":[{},{}]}}"#, w * 3 / 4, h * 3 / 4).into();
        let body = serde_json::to_vec(&state).unwrap();
        let changed = [&(body.len() as u64).to_le_bytes()[..], &body].concat();
        assert!(f.load(&changed), "{}", e.id);
        let kept = f.save();
        assert_ne!(kept, fresh, "{}", e.id);
        let kept: serde_json::Value = serde_json::from_slice(&kept[8..]).unwrap();
        assert_eq!((&kept["params"][level], &kept["fields"]["window"]), (&state["params"][level], &state["fields"]["window"]), "{}", e.id);
        for bad in [&[][..], &changed[..5], &changed[..changed.len() - 1], &[0xff; 64], b"\x02\0\0\0\0\0\0\0{]"] { assert!(!f.load(bad), "{}", e.id) }
    }
}

/// Whether a note sounds, however late the computer gets to it.
fn heard(a: &Audio) -> bool {
    (0..12_000).any(|_| { std::thread::sleep(Duration::from_millis(10)); a.peak() > 0.02 })
}

#[test]
fn a_device_that_goes_is_replaced_and_the_synth_plays_on() {
    let mut a = Audio::new(Sound::Off, Some("coreaudio:gone".into()), 128);
    a.put(Synth::new(&synths::ALL[0].synth));
    a.link.send([0x90, 48, 100]);
    assert!(heard(&a), "silent");
    // the device stops calling without a word, and then says so
    a.output = Output::None;
    a.link.lost.store(true, Release);
    a.tried -= Duration::from_secs(2);
    a.tick();
    a.link.peak.store(0, Relaxed);
    a.link.send([0x90, 50, 100]);
    assert!(heard(&a), "silent after the change");
    // and one that stops without a word doesn't keep the synth
    a.output = Output::None;
    assert!(a.take().is_some());
}

#[test]
fn a_synth_still_on_its_way_follows_a_new_rate() {
    let mut a = Audio::new(Sound::Off, None, 128);
    a.output = Output::None;
    a.put(Synth::new(&synths::ALL[0].synth));
    a.set_rate(44100);
    assert_eq!(a.link.enter.pop().unwrap().rate(), Some(44100.0));
}
