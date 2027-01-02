//! Calls the player as an output would, faster than real time and with nothing listening.

use super::*;
use crate::clap::Face;
use crate::synths::{self, Entry};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use synth_io::made_up::{MadeUp, Nature};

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

/// Harmonics of 375 Hz, which fill a block of 128 exactly.
fn vowel(k: usize) -> f32 {
    (1..12).map(|h| (std::f32::consts::TAU * (h * k) as f32 / 128.0).sin() / h as f32).sum::<f32>() * 0.3
}

struct Bench {
    link: Link,
    player: Player,
    allocations: usize,
    /// What comes in, the same in every block.
    voice: [f32; 128],
}

impl Bench {
    fn new() -> Self {
        let link = Link::default();
        link.let_in.store(true, Relaxed);
        Self { link, player: Player::new(), allocations: 0, voice: [0.0; 128] }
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

    /// A vowel for a synth that hears, until it is told to stop.
    fn speak(&mut self, e: &Entry, on: bool) {
        self.voice = if on && e.kind == synths::Kind::Vocoder { std::array::from_fn(vowel) } else { [0.0; 128] };
    }

    /// The loudest sample of this many seconds, in blocks of 128.
    fn play(&mut self, seconds: f32) -> f32 {
        let (mut out, mut peak) = ([0.0; 256], 0.0_f32);
        for _ in 0..(seconds * 48000.0 / 128.0) as usize {
            COUNT.set(Some(0));
            self.player.render(&self.link, &self.voice, &mut out, 2);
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
        b.speak(e, true);
        b.link.send([0x90, key, 100]);
        assert!(b.play(0.5) > 0.02, "{} is silent", e.id);
        for m in [[0xE0, 0, 100], [0xB0, 1, 90], [0xB0, 74, 30], [0xB0, 64, 127], [0xD0, 80, 0], [0xA0, key, 80], [0x80, key, 0]] { b.link.send(m) }
        // a drum rings as long as it does, whatever the pedal
        assert!(b.play(0.2) > 1e-3 || e.id.starts_with("drum"), "{} ignores the pedal", e.id);
        b.link.release();
        b.speak(e, false);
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
        // what is in them is the voice, to a synth that hears
        l.fill(0.0);
        r.fill(0.0);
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
        b.speak(e, true);
        assert!(b.play(0.3) > 0.02, "{} is silent", e.id);
        drop(b.take());
        b.speak(e, false);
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
    b.player.render(&b.link, &[], &mut out, 6);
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
    let mut a = Audio::new(Sound::Off, Some("coreaudio:gone".into()), 128, None, 0);
    a.put(Synth::new(&synths::ALL[0].synth));
    a.link.send([0x90, 48, 100]);
    assert!(heard(&a), "silent");
    // the device stops calling without a word, and then says so
    a.output = Output::None;
    a.link.lost.store(true, Release);
    later(&mut a, 2);
    a.link.peak.store(0, Relaxed);
    a.link.send([0x90, 50, 100]);
    assert!(heard(&a), "silent after the change");
    // and one that stops without a word doesn't keep the synth
    a.output = Output::None;
    assert!(a.take().is_some());
}

#[test]
fn a_synth_still_on_its_way_follows_a_new_rate() {
    let mut a = Audio::new(Sound::Off, None, 128, None, 0);
    a.output = Output::None;
    a.put(Synth::new(&synths::ALL[0].synth));
    a.set_rate(44100);
    assert_eq!(a.link.enter.pop().unwrap().rate(), Some(44100.0));
}

fn vocoder() -> &'static Entry {
    synths::find("talke77").unwrap()
}

#[test]
fn a_vocoder_speaks_only_while_a_voice_is_let_in() {
    for e in synths::ALL.iter().filter(|e| e.kind == synths::Kind::Vocoder) {
        let mut b = Bench::new();
        b.put(e);
        b.link.send([0x90, 48, 100]);
        assert!(b.play(1.0) < 1e-3, "{} sounds without a voice", e.id);
        b.link.let_in.store(false, Relaxed);
        b.play(0.1);
        b.speak(e, true);
        assert!(b.play(1.0) < 1e-3, "{} hears what is kept out", e.id);
        assert!(f32::from_bits(b.link.voice.swap(0, Relaxed)) > 0.1, "the meter shows it all the same");
        b.link.let_in.store(true, Relaxed);
        assert!(b.play(0.5) > 0.02, "{} is silent", e.id);
        b.voice = [f32::NAN; 128];
        assert!(b.play(1.0).is_finite());
        b.speak(e, true);
        assert!(b.play(1.0) > 0.02, "{} is silent after what was no number", e.id);
    }
}

/// Looks again after so many seconds.
fn later(a: &mut Audio, seconds: u64) {
    let d = Duration::from_secs(seconds);
    (a.tried, a.looked) = (a.tried - d, a.looked - d);
    a.tick();
}

/// With a microphone of its own, an interface whose second channel has the voice, and loudspeakers.
fn studio() -> MadeUp {
    let mut mic = Nature::new("Computer", 1, 2, 48000.0);
    mic.device.built_in = true;
    MadeUp::new(vec![mic, Nature::new("Interface", 2, 4, 44100.0), Nature::new("Speakers", 0, 2, 48000.0)])
}

/// Opens no real device as long as the made-up ones open.
fn with(system: &MadeUp, input: Option<&str>) -> Audio {
    let mut a = Audio::new(Sound::Off, Some("made:interface".into()), 128, input.map(Into::into), 1);
    a.system = Some(Box::new(system.clone()));
    a
}

fn loudest(out: &[f32]) -> f32 {
    out.iter().fold(0.0, |m, x| m.max(x.abs()))
}

#[test]
fn a_vocoder_opens_the_input_and_another_synth_closes_it() {
    let s = studio();
    let mut a = with(&s, Some("interface"));
    assert_eq!(a.inputs().iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["Computer", "Interface"]);
    a.put(Synth::new(&synths::ALL[0].synth));
    assert!(!s.runs() && a.voice == Voice::Unwanted, "an input is open for a synth that doesn't hear");
    drop(a.take());
    a.put(Synth::new(&vocoder().synth));
    assert!(s.runs());
    assert_eq!((a.voice.clone(), a.rate), (Voice::Heard, 44100));
    a.link.send([0x90, 48, 100]);
    // the voice is on the second channel, and something else on the first
    let silent = s.play(44100, &mut |c, k| if c == 0 { vowel(k) } else { 0.0 });
    assert!(loudest(&silent[0]) < 1e-3, "it hears the wrong channel");
    let out = s.play(44100, &mut |c, k| if c == 1 { vowel(k) } else { 0.0 });
    assert!(loudest(&out[0]) > 0.02 && loudest(&out[1]) > 0.02, "silent");
    assert!(loudest(&out[2]) == 0.0 && loudest(&out[3]) == 0.0, "only the first two outputs sound");
    assert!(a.voice_delay().is_some_and(|d| d > 0.0) && a.voice_level() > 0.1);
    a.choose_input(Some("interface".into()), 0);
    let out = s.play(44100, &mut |c, k| if c == 0 { vowel(k) } else { 0.0 });
    assert!(loudest(&out[0]) > 0.02, "another channel isn't taken");
    a.choose_input(None, 0);
    assert!(!s.runs() && a.voice == Voice::Unchosen, "the input is still open");
    a.choose_input(Some("interface".into()), 0);
    assert!(s.runs());
    let from = std::thread::spawn({ let s = s.clone(); move || for _ in 0..200 { s.play(128, &mut |_, _| 0.0); std::thread::sleep(Duration::from_millis(1)) } });
    drop(a.take());
    from.join().unwrap();
    a.put(Synth::new(&synths::ALL[0].synth));
    assert!(!s.runs(), "the input is still open");
}

#[test]
fn what_keeps_the_voice_away_is_said_and_mended() {
    let s = studio();
    s.world().allowed = Allowed::Unasked;
    let mut a = with(&s, Some("interface"));
    a.put(Synth::new(&vocoder().synth));
    assert_eq!(a.voice, Voice::Unasked);
    s.world().allowed = Allowed::No;
    later(&mut a, 2);
    assert_eq!(a.voice, Voice::Refused);
    s.world().allowed = Allowed::Yes;
    later(&mut a, 2);
    assert_eq!(a.voice, Voice::Heard);
    let gone = s.unplug("Interface");
    later(&mut a, 2);
    assert_eq!(a.voice, Voice::Gone);
    s.world().devices.push(gone);
    later(&mut a, 2);
    assert_eq!(a.voice, Voice::Heard, "it isn't taken back");
    s.set_rate("Interface", 48000.0);
    later(&mut a, 2);
    assert_eq!((a.voice.clone(), a.rate), (Voice::Heard, 48000));
}

#[test]
fn the_computers_own_microphone_waits_for_headphones() {
    let s = studio();
    let mut a = with(&s, Some("computer"));
    a.choose_input(Some("computer".into()), 0);
    a.put(Synth::new(&vocoder().synth));
    assert_eq!(a.voice, Voice::Aloud);
    a.link.send([0x90, 48, 100]);
    assert!(loudest(&s.play(48000, &mut |_, k| vowel(k))[0]) < 1e-3, "it is let in");
    a.wear_headphones();
    assert_eq!(a.voice, Voice::Heard);
    assert!(loudest(&s.play(48000, &mut |_, k| vowel(k))[0]) > 0.02, "silent");
    // another input begins anew
    a.choose_input(Some("interface".into()), 0);
    a.choose_input(Some("computer".into()), 0);
    assert_eq!(a.voice, Voice::Aloud);
}

#[test]
fn headphones_are_asked_about_again_when_the_sound_moves() {
    let s = studio();
    let usual = Arc::new(std::sync::Mutex::new("computer".to_string()));
    let mut a = with(&s, Some("computer"));
    a.usual = Box::new({ let u = usual.clone(); move || Some(u.lock().unwrap().clone()) });
    a.choose_input(Some("computer".into()), 0);
    // the chosen output isn't there, so it is the system's
    a.device = Some("made:gone".into());
    a.put(Synth::new(&vocoder().synth));
    assert!(a.voice == Voice::Aloud && a.trouble.is_some());
    a.wear_headphones();
    *usual.lock().unwrap() = "speakers".into();
    later(&mut a, 2);
    assert_eq!((a.voice.clone(), a.place.as_str()), (Voice::Aloud, "Playing through Speakers"));
    a.link.send([0x90, 48, 100]);
    assert!(loudest(&s.play(48000, &mut |_, k| vowel(k))[0]) < 1e-3, "it is let in");
    *usual.lock().unwrap() = "computer".into();
    later(&mut a, 2);
    assert_eq!(a.voice, Voice::Aloud, "something else may be in the socket by now");
    a.wear_headphones();
    // as where one output is both the socket and the loudspeakers
    s.set_rate("Computer", 44100.0);
    later(&mut a, 2);
    assert_eq!((a.voice.clone(), a.rate), (Voice::Aloud, 44100));
    a.wear_headphones();
    a.choose(Some("made:speakers".into()), 128);
    assert_eq!(a.voice, Voice::Aloud);
    // the chosen one goes, and comes back
    let gone = s.unplug("Speakers");
    later(&mut a, 2);
    assert!(a.voice == Voice::Aloud && a.place == "Playing through Computer" && a.trouble.is_some());
    s.world().devices.push(gone);
    later(&mut a, 2);
    assert_eq!((a.voice.clone(), a.place.as_str(), &a.trouble), (Voice::Aloud, "Playing through Speakers", &None));
}

#[test]
fn an_input_that_fails_is_left_alone_until_something_changes() {
    let s = studio();
    s.world().fails = Some("it is in use");
    let mut a = with(&s, Some("interface"));
    a.put(Synth::new(&vocoder().synth));
    let trouble = Voice::Trouble("it is in use".into());
    // twice more, in case it was for a moment
    for _ in 0..10 { later(&mut a, 60) }
    assert_eq!((&a.voice, s.world().opens), (&trouble, 3));
    // the output may be reopened without it
    a.link.lost.store(true, Release);
    later(&mut a, 60);
    assert_eq!((&a.voice, s.world().opens), (&trouble, 3));
    // another device comes: once, and not at once after the failure
    s.world().devices.push(Nature::new("Other", 1, 0, 48000.0));
    a.tried = Instant::now();
    a.looked -= Duration::from_secs(2);
    a.tick();
    assert_eq!(s.world().opens, 3);
    for _ in 0..3 { later(&mut a, 60) }
    assert_eq!((&a.voice, s.world().opens), (&trouble, 4));
    a.again();
    s.world().fails = None;
    later(&mut a, 3);
    assert_eq!(a.voice, Voice::Heard, "a fault that passes");
}

#[test]
fn a_stream_that_keeps_stopping_is_given_up() {
    let s = studio();
    s.world().stops = true;
    let mut a = with(&s, Some("interface"));
    a.put(Synth::new(&vocoder().synth));
    for _ in 0..10 { later(&mut a, 5) }
    assert!(matches!(a.voice, Voice::Trouble(_)) && s.world().opens == 3, "{:?} {}", a.voice, s.world().opens);
    s.world().stops = false;
    a.again();
    // it stops calling without a word
    s.play(128, &mut |_, _| 0.0);
    later(&mut a, 2);
    assert_eq!(s.world().opens, 4);
    a.called.1 -= STALLED;
    later(&mut a, 20);
    assert_eq!((a.voice.clone(), s.world().opens), (Voice::Heard, 5));
}

#[test]
fn an_input_without_the_channel_or_any_says_so() {
    let s = studio();
    let mut a = with(&s, Some("interface"));
    a.choose_input(Some("interface".into()), 6);
    a.put(Synth::new(&vocoder().synth));
    assert!(a.voice == Voice::NoChannel(7) && !s.runs());
    a.choose_input(Some("interface".into()), 1);
    assert_eq!(a.voice, Voice::Heard);
    a.choose_input(Some("speakers".into()), 0);
    let opens = s.world().opens;
    for _ in 0..3 {
        a.looked -= Duration::from_secs(2);
        a.tried -= Duration::from_secs(60);
        assert!(!a.stale());
        a.tick();
    }
    assert_eq!((a.voice.clone(), s.world().opens), (Voice::Gone, opens));
}

#[test]
fn a_call_with_an_input_does_not_allocate() {
    let s = studio();
    s.world().around = |f| {
        COUNT.set(Some(0));
        f();
        assert_eq!(COUNT.take(), Some(0));
    };
    let mut a = with(&s, Some("interface"));
    a.put(Synth::new(&vocoder().synth));
    a.link.send([0x90, 48, 100]);
    assert!(loudest(&s.play(44100, &mut |_, k| vowel(k))[0]) > 0.02);
}

#[test]
fn a_dead_stream_gives_the_vocoder_back_and_opens_no_input_for_it() {
    let s = studio();
    let mut a = with(&s, Some("interface"));
    a.put(Synth::new(&vocoder().synth));
    s.play(128, &mut |_, _| 0.0);
    // nothing calls any more
    let given = a.take().expect("the synth is lost");
    assert!(given.hears() && !s.runs() && s.world().opens == 1);
    a.put(given);
    assert!(s.runs() && a.voice == Voice::Heard);
}
