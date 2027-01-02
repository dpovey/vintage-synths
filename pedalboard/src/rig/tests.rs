//! The whole board but its window, played through devices that don't exist, with nothing listening.

use super::*;
use crate::made_up::{MadeUp, Nature, strum};
use std::alloc::{GlobalAlloc, Layout, System as Heap};
use std::cell::Cell;
use std::f32::consts::TAU;
use std::path::PathBuf;

/// Counts what the calls to the player ask of the memory allocator, on this thread.
struct Counting;
thread_local! {
    static COUNT: Cell<Option<usize>> = const { Cell::new(None) };
    static ASKED: Cell<usize> = const { Cell::new(0) };
}
fn note() {
    let _ = COUNT.try_with(|c| c.set(c.get().map(|n| n + 1)));
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { note(); unsafe { Heap.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { note(); unsafe { Heap.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { note(); unsafe { Heap.realloc(p, l, n) } }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn counted(f: &mut dyn FnMut()) {
    COUNT.set(Some(0));
    f();
    ASKED.set(ASKED.get() + COUNT.take().unwrap());
}

/// A board with its devices. Each has a folder of its own, gone afterwards.
struct Bench {
    world: MadeUp,
    rig: Option<Rig>,
    dir: PathBuf,
    /// Samples since the start.
    at: usize,
}

const BOX: &str = "box";

impl Bench {
    fn new(name: &str, devices: Vec<Nature>) -> Self {
        let dir = std::env::temp_dir().join(format!("pedalboard-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let world = MadeUp::new(devices);
        world.world().around = counted;
        ASKED.set(0);
        let mut b = Self { world, rig: None, dir, at: 0 };
        b.begin();
        b
    }

    /// With one interface of two inputs and two outputs, which is chosen and heard.
    fn playing(name: &str) -> Self {
        let mut b = Self::new(name, vec![Nature::new("Box", 2, 2, 48000.0)]);
        b.r().choose(Some(BOX.into()), Some(BOX.into()));
        b.r().sound(true);
        b.r().choose_level(Level::Own(0.0));
        b.r().set_volume(0.0);
        b.silent(0.3);
        b
    }

    /// Starts the program, again if it ran.
    fn begin(&mut self) {
        self.rig = None;
        let mut r = Rig::new(Store::new(self.dir.clone()), Box::new(self.world.clone()));
        r.hears_midi = false;
        self.rig = Some(r);
    }

    fn r(&mut self) -> &mut Rig {
        self.rig.as_mut().unwrap()
    }

    /// As if more than a second had passed since the last look at devices and files.
    fn later(&mut self) {
        let r = self.r();
        (r.tried, r.looked) = (r.tried - Duration::from_secs(2), r.looked - Duration::from_secs(2));
        r.tick();
    }

    /// Left and right of these seconds, with `guitar(seconds)` at the first input.
    fn play(&mut self, seconds: f32, mut guitar: impl FnMut(f32) -> f32) -> Vec<[f32; 2]> {
        let (at, rate) = (self.at, self.rig.as_ref().unwrap().player_rate() as f32);
        let out = self.world.play((seconds * rate) as usize, &mut |c, k| if c == 0 { guitar((at + k) as f32 / rate) } else { 0.0 });
        self.at += out.first().map_or(0, Vec::len);
        self.r().tick();
        out.first().map_or(Vec::new(), |l| l.iter().zip(&out[1]).map(|(l, r)| [*l, *r]).collect())
    }
    fn silent(&mut self, seconds: f32) -> Vec<[f32; 2]> {
        self.play(seconds, |_| 0.0)
    }

    fn add(&mut self, id: &str) -> u32 {
        let (k, at) = (kind(id), self.r().order.on.len());
        self.r().add(k, at).unwrap()
    }

    /// What the audio thread has is what the board shows.
    fn agrees(&mut self) {
        self.silent(0.2);
        self.silent(0.2);
        let r = self.r();
        assert_eq!(r.player.borrow().chain.order(), r.order.on);
        assert_eq!(r.sent, r.order.on);
        assert!(r.items.iter().all(|i| i.home.is_some() != r.order.on.contains(&i.id)), "each is on the board or at home");
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.rig = None;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn kind(id: &str) -> &'static Kind {
    pedals::ALL.iter().find(|k| k.id == id).unwrap()
}
fn sine(hz: f32, level: f32) -> impl Fn(f32) -> f32 + Copy {
    move |t| level * (TAU * (hz * t).fract()).sin()
}
fn peak(x: &[[f32; 2]]) -> f32 {
    x.iter().flatten().fold(0.0, |m, x| m.max(x.abs()))
}
fn rms(x: &[[f32; 2]]) -> f32 {
    (x.iter().flatten().map(|x| x * x).sum::<f32>() / (2 * x.len()) as f32).sqrt()
}
/// The largest step from one sample to the next.
fn jump(x: &[[f32; 2]]) -> f32 {
    x.windows(2).flat_map(|w| [w[1][0] - w[0][0], w[1][1] - w[0][1]]).fold(0.0, |m, d| m.max(d.abs()))
}
fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

// --- the start

#[test]
fn nothing_is_heard_before_the_player_says_so_and_then_it_rises_to_a_quiet_level() {
    let mut b = Bench::new("start", vec![Nature::new("Box", 2, 2, 48000.0)]);
    b.r().choose(Some(BOX.into()), Some(BOX.into()));
    assert_eq!(b.r().silence, Some(Silence::First));
    let tone = sine(440.0, 0.2);
    assert_eq!(peak(&b.play(0.5, tone)), 0.0);
    b.r().sound(true);
    let x = b.play(0.5, tone);
    let steady = peak(&x[12000..]);
    // the trim of the interface that is taken for granted, and the quiet start
    let want = db(0.2) + Level::default().trim() + QUIET;
    assert!((db(steady) - want).abs() < 0.1, "{} dB instead of {want}", db(steady));
    assert!(peak(&x[..480]) < 0.3 * steady && peak(&x) <= 1.001 * steady, "it rises and never passes what it rises to");
    // and at the next start the volume is low again, and it is heard at once, but not with a burst
    b.r().set_volume(0.0);
    b.begin();
    assert_eq!((b.r().silence.clone(), b.r().volume().round()), (None, QUIET));
    let x = b.play(0.5, tone);
    assert!(peak(&x[..2400]) < 0.01 * steady && peak(&x) <= 1.001 * steady);
}

#[test]
fn the_computers_microphone_stays_silent_until_it_is_asked_for_each_time() {
    let mut mac = Nature::new("Mac", 1, 2, 48000.0);
    mac.device.built_in = true;
    let mut b = Bench::new("microphone", vec![mac, Nature::new("Box", 2, 2, 48000.0)]);
    b.r().settings.started = true;
    b.r().choose(Some("mac".into()), Some("mac".into()));
    assert_eq!(b.r().silence, Some(Silence::Microphone));
    assert_eq!(peak(&b.play(0.5, strum_f)), 0.0);
    b.r().sound(true);
    assert!(peak(&b.play(0.5, strum_f)) > 0.01);
    b.begin();
    assert_eq!(b.r().silence, Some(Silence::Microphone));
    assert_eq!(peak(&b.play(0.5, strum_f)), 0.0);
    // the other way round is for headphones and can't howl
    b.r().choose(Some(BOX.into()), Some("mac".into()));
    b.r().sound(true);
    assert!(peak(&b.play(0.5, strum_f)) > 0.01);
}

fn strum_f(t: f32) -> f32 {
    strum(t as f64)
}

#[test]
fn a_board_opens_without_a_burst() {
    let mut b = Bench::playing("open");
    for id in ["tape70", "fuzzeh70", "drivepc79", "chorusr82"] { b.add(id); }
    b.play(1.0, strum_f);
    let loud = peak(&b.play(4.0, strum_f));
    b.r().save_board("loud");
    b.r().new_board();
    b.play(0.5, strum_f);
    let plain = peak(&b.play(4.0, strum_f));
    assert!(loud > 1.5 * plain, "the board does something: {loud} against {plain}");
    for _ in 0..3 {
        b.r().open_board("loud");
        let x = b.play(2.0, strum_f);
        // the old one goes, and the new one is unheard for a moment and then rises
        let silent = x.iter().filter(|x| **x == [0.0; 2]).count();
        assert!((1900..5000).contains(&silent), "{silent} samples of silence between");
        assert!(peak(&x) < 1.1 * loud, "{} against {loud}", peak(&x));
        assert_eq!(b.r().order.on.len(), 4);
        b.r().new_board();
        assert!(peak(&b.play(2.0, strum_f)) < 1.1 * loud);
    }
    b.agrees();
    assert!(b.r().items.is_empty(), "the boards before are gone");
    assert_eq!(ASKED.get(), 0);
}

// --- changes while it plays

#[test]
fn every_change_to_the_board_is_smooth_and_takes_no_memory_on_the_audio_thread() {
    for group in pedals::ALL.chunks(4) {
        let mut b = Bench::playing(&format!("change-{}", group[0].id));
        let tone = sine(110.0, 0.1);
        for k in group {
            let what = k.id;
            let first = b.add("phasecm74");
            b.play(0.3, tone);
            let mut before = b.play(0.3, tone);
            let mut changed = |b: &mut Bench, change: &str| {
                let x = b.play(0.1, tone);
                b.play(0.4, tone);
                let after = b.play(0.3, tone);
                let mut most = jump(&before).max(jump(&after));
                // a pedal that is moved is out for a moment, and then the tone itself is heard, which may be louder than it is before and after
                if change.starts_with("moved") { most = most.max(0.1 * TAU * 110.0 / 48000.0) }
                // the way from one sound to the other takes 10 ms, or 480 steps
                let way = (peak(&before) + peak(&after)) / 480.0;
                assert!(jump(&x) < 1.15 * most + 2.0 * way, "{what}, {change}: a step of {} between sounds with {most}", jump(&x));
                let gap = x.windows(40).filter(|w| w.iter().all(|x| *x == [0.0; 2])).count();
                assert_eq!(gap, 0, "{what}, {change}: a gap");
                before = after;
            };
            let id = b.r().add(k, 1).unwrap();
            changed(&mut b, "added");
            b.r().shift(id, -1);
            changed(&mut b, "moved before the other");
            b.r().step_on(id);
            changed(&mut b, "stepped on");
            b.r().step_on(id);
            changed(&mut b, "stepped on again");
            b.r().hide(id);
            changed(&mut b, "hidden");
            b.r().undo();
            changed(&mut b, "back again");
            b.r().new_board();
            b.agrees();
            let _ = first;
        }
        assert_eq!(ASKED.get(), 0);
    }
}

#[test]
fn any_row_of_changes_ends_with_the_board_as_it_is_shown() {
    let mut b = Bench::playing("random");
    let mut x = 88172645463325252_u64;
    let mut random = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 20) as usize % n.max(1)
    };
    let light = ["phasecm74", "chorusr82", "ensemblea74", "phasese68"];
    for i in 0..400 {
        let r = b.r();
        let (on, off) = (r.order.on.clone(), r.order.hidden.clone());
        match random(8) {
            0 | 1 if on.len() < 8 => { r.add(kind(light[random(4)]), random(9)); }
            2 if !on.is_empty() => r.hide(on[random(on.len())]),
            3 if !off.is_empty() => r.show(off[random(off.len())].0, None),
            4 if !on.is_empty() => r.shift(on[random(on.len())], random(7) as isize - 3),
            5 => r.undo(),
            6 => r.redo(),
            7 if !on.is_empty() => r.step_on(on[random(on.len())]),
            _ => {}
        }
        // often before the audio thread has done the last one
        if random(3) > 0 { b.play(0.002 * random(9) as f32, sine(200.0, 0.1)); }
        if i % 50 == 49 { b.agrees() }
    }
    b.agrees();
    assert_eq!(ASKED.get(), 0);
}

#[test]
fn hiding_keeps_the_settings_and_undo_brings_everything_back() {
    let mut b = Bench::playing("undo");
    let (wah, fuzz, chorus) = (b.add("wahdu82"), b.add("fuzzeh70"), b.add("chorusr82"));
    b.r().step_on(fuzz);
    b.silent(0.1);
    assert!(!b.r().item(fuzz).unwrap().is_on());
    b.r().hide(fuzz);
    b.silent(0.1);
    assert_eq!(b.r().order, Places { on: vec![wah, chorus], hidden: vec![(fuzz, 1)] });
    b.r().show(fuzz, None);
    b.silent(0.1);
    assert_eq!(b.r().order.on, [wah, fuzz, chorus]);
    assert!(!b.r().item(fuzz).unwrap().is_on(), "as it was");
    b.r().shift(wah, 2);
    assert_eq!(b.r().order.on, [fuzz, chorus, wah]);
    for want in [vec![wah, fuzz, chorus], vec![wah, chorus], vec![wah, fuzz, chorus], vec![wah, fuzz], vec![wah], vec![]] {
        b.r().undo();
        b.silent(0.05);
        assert_eq!(b.r().order.on, want);
    }
    assert_eq!(b.r().can_undo(), (false, true));
    for _ in 0..6 { b.r().redo() }
    assert_eq!(b.r().order.on, [fuzz, chorus, wah]);
    assert!(!b.r().item(fuzz).unwrap().is_on());
    b.agrees();
    // one that nothing can bring back is gone
    b.r().hide(wah);
    b.r().forget(wah);
    b.agrees();
    assert!(b.r().item(wah).is_some(), "undo can still bring it");
    for _ in 0..20 { b.r().undo() }
    b.add("phasecm74");
    b.agrees();
    assert_eq!(b.r().items.len(), 1);
}

#[test]
fn a_pedal_that_is_off_costs_nothing_and_passes_the_sound_as_it_is() {
    let mut b = Bench::playing("off");
    let tone = sine(330.0, 0.2);
    // the foot switches of these two, as the originals', only take the echoes away
    let echoes = ["echoeh78", "echobo81"];
    // and this one's leaves the dry sound in its circuit
    let chorus = "chorusbo79";
    let ids: Vec<u32> = pedals::ALL.iter().filter(|k| k.id != chorus && !echoes.contains(&k.id)).map(|k| b.add(k.id)).collect();
    b.silent(0.3);
    for id in ids { b.r().step_on(id) }
    // the echo and the reverb ring out first
    for _ in 0..8 { b.silent(4.0); }
    b.play(0.5, tone);
    let at = b.at;
    let x = b.play(0.5, tone);
    for (k, x) in x.iter().enumerate() {
        let want = tone((at + k) as f32 / 48000.0);
        assert!((x[0] - want).abs() < 2e-4 && x[0] == x[1], "sample {k}: {x:?} instead of {want}");
    }
    let id = b.add(chorus);
    b.r().step_on(id);
    b.silent(1.0);
    let dry = rms(&b.play(1.0, tone)[24_000..]) / rms(&x);
    assert!((0.94..0.98).contains(&dry), "{dry} of the sound through the chorus that is off");
    b.r().hide(id);
    b.silent(1.0);
    for id in echoes {
        let echo = b.add(id);
        for on in [true, false] {
            b.silent(4.0);
            assert!(rms(&b.play(0.2, tone)) > 0.05);
            b.silent(0.1);
            assert_eq!(peak(&b.silent(1.0)) > 0.01, on, "an echo of {id}");
            b.r().step_on(echo);
        }
        b.r().hide(echo);
    }
}

// --- each pedal

#[test]
fn a_soft_note_is_heard_at_once_after_exact_silence() {
    for k in pedals::ALL {
        let mut b = Bench::playing(&format!("soft-{}", k.id));
        b.add(k.id);
        b.play(1.0, sine(220.0, 0.2));
        // longer than any of them has an echo
        for _ in 0..4 { b.silent(4.0); }
        let from = b.at as f32 / 48000.0;
        let x = b.play(1.0, |t| sine(220.0, 0.003)(t - from) * ((t - from) * 500.0).min(1.0));
        // against the same time right after it: a phaser's sweep has gone on through the silence, and may be anywhere by now
        let (first, next, steady) = (rms(&x[240..1440]), rms(&x[1440..2640]), rms(&x[9600..]));
        println!("{}: {:.1} dB, then {:.1}, steady {:.1}; step {:.5} and {:.5}", k.id, db(first), db(next), db(steady), jump(&x[..1440]), jump(&x[9600..]));
        assert!(steady > 0.0003, "{}: {steady}", k.id);
        assert!(first > 0.4 * next, "{}: the start has {first}, what follows {next}", k.id);
        assert!(jump(&x[..1440]) < 1.5 * jump(&x[9600..]) + 1e-4, "{}: a click of {} against {}", k.id, jump(&x[..1440]), jump(&x[9600..]));
        assert_eq!(ASKED.get(), 0, "{}", k.id);
    }
}

#[test]
fn a_pedal_is_as_loud_with_a_hot_guitar_as_the_output_can_take() {
    // nothing that comes out is above 1, or not a number, whatever goes in
    let mut b = Bench::playing("hot");
    for k in pedals::ALL { b.add(k.id); }
    b.r().choose_level(Level::Own(50.0));
    let mut x = b.play(1.0, sine(110.0, 1.0));
    x.extend(b.play(0.5, |t| if (t * 90.0).fract() < 0.5 { 1.0 } else { f32::NAN }));
    assert!(x.iter().flatten().all(|x| x.abs() <= 1.0));
    assert!(peak(&b.play(0.5, sine(110.0, 0.5))) > 0.05, "and it goes on");
}

/// An echo of half a second that comes back at half its level each time: 10 s until nothing is left.
mod echo {
    use super::bad::Knobs;
    use synth_plugin::outboard::{Fitted, Unit};
    use synth_surface::Shared;

    struct Echo;
    impl Unit for Echo {
        const NAME: &'static str = "Echo-Xx00";
        const CLAP_ID: &'static str = "dev.dpvy.echo";
        const DESCRIPTION: &'static str = "";
        const IDS: &'static [&'static str] = &["fault"];
        type Params = Knobs;
        type Sound = (Vec<f32>, usize);
        fn panel() -> synth_panel::Panel {
            synth_panel::Panel { name: "Echo", tagline: "", size: (200, 200), style: synth_panel::STOMP, rows: vec![] }
        }
        fn make(rate: f32) -> Self::Sound { (vec![0.0; rate as usize / 2], 0) }
        fn clear(s: &mut Self::Sound) { s.0.fill(0.0) }
        fn run(s: &mut Self::Sound, _: &dyn Fn(usize) -> f32, _: &synth_dsp::tape::Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
            for (l, r) in left.iter_mut().zip(right) {
                let was = s.0[s.1];
                s.0[s.1] = 0.5 * (*l + was);
                s.1 = (s.1 + 1) % s.0.len();
                *l += was;
                *r = *l;
            }
        }
        fn tail_s(_: &Self::Sound) -> Option<f32> { Some(10.0) }
    }
    pub static KIND: crate::pedals::Kind = crate::pedals::Kind { id: "echo", effect: Fitted::new::<Echo>(), size: 1.0, rings: true };
}

#[test]
fn an_echo_rings_out_when_it_is_switched_off_and_goes_at_once_when_it_is_hidden() {
    let mut b = Bench::playing("echo");
    let id = b.r().add(&echo::KIND, 0).unwrap();
    let tone = sine(220.0, 0.2);
    b.play(3.0, tone);
    b.r().step_on(id);
    let x = b.play(0.1, tone);
    assert!(jump(&x) < 1.3 * 0.4 * TAU * 220.0 / 48000.0, "no click: {}", jump(&x));
    let (first, later) = (rms(&b.silent(0.3)), rms(&b.silent(3.0)[72000..]));
    assert!(first > 0.05 && later > 0.002 && later < 0.3 * first, "it dies away by itself: {first}, {later}");
    // what is played now isn't repeated
    b.play(0.2, tone);
    let clean = b.play(0.1, |_| 0.0);
    for _ in 0..5 { b.silent(3.0); }
    assert!(peak(&clean) < 0.1);
    b.play(0.2, tone);
    assert_eq!(peak(&b.silent(1.5)[960..]), 0.0, "it is over, and costs nothing");
    // on again, from nothing, and then hidden
    b.r().step_on(id);
    b.play(2.0, tone);
    b.r().hide(id);
    b.silent(0.1);
    assert_eq!(peak(&b.silent(1.0)), 0.0);
    assert_eq!(ASKED.get(), 0);
}

mod bad {
    //! An effect that fails.
    use nih_plug::prelude::*;
    use synth_plugin::outboard::{Fitted, Unit};
    use synth_surface::Shared;

    #[derive(Params)]
    pub struct Knobs {
        #[id = "fault"]
        fault: FloatParam,
    }
    impl Default for Knobs {
        fn default() -> Self { Self { fault: FloatParam::new("Fault", 0.0, FloatRange::Linear { min: 0.0, max: 3.0 }) } }
    }
    struct Bad;
    impl Unit for Bad {
        const NAME: &'static str = "Bad-Xx00";
        const CLAP_ID: &'static str = "dev.dpvy.bad";
        const DESCRIPTION: &'static str = "";
        const IDS: &'static [&'static str] = &["fault"];
        type Params = Knobs;
        type Sound = ();
        fn panel() -> synth_panel::Panel {
            synth_panel::Panel { name: "Bad", tagline: "", size: (200, 200), style: synth_panel::STOMP, rows: vec![] }
        }
        fn make(_: f32) {}
        fn clear(_: &mut ()) {}
        fn run(_: &mut (), read: &dyn Fn(usize) -> f32, _: &synth_dsp::tape::Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
            left.iter_mut().for_each(|x| *x += 0.3);
            right.iter_mut().for_each(|x| *x += 0.3);
            let i = left.len() / 2;
            match read(0).round() {
                1.0 => right[i..].fill(f32::NAN),
                2.0 => left[0] = f32::INFINITY,
                3.0 => left[i] = 1e9,
                _ => {}
            }
        }
        fn tail_s(_: &()) -> Option<f32> { None }
    }
    pub static KIND: crate::pedals::Kind = crate::pedals::Kind { id: "bad", effect: Fitted::new::<Bad>(), size: 1.0, rings: false };
}

/// What isn't a number never leaves a plug-in of ours: it is silent for that block and starts as new.
#[test]
fn a_pedal_that_mends_itself_stays_on_the_board() {
    for fault in [1.0, 2.0] {
        let mut b = Bench::playing(&format!("mends-{fault}"));
        let id = b.r().add(&bad::KIND, 0).unwrap();
        let tone = sine(220.0, 0.2);
        let before = b.play(0.5, tone);
        b.r().item(id).unwrap().drawn.set("fault", fault);
        let x = b.play(0.2, tone);
        // what it added, 0.3, dies away in 2 ms and comes back in 10
        let usual = 0.2 * TAU * 220.0 / 48000.0;
        assert!(x.iter().flatten().all(|x| x.is_finite()) && peak(&x) <= 1.01 * peak(&before) && jump(&x) < 1.1 * usual + 0.3 / 80.0, "a step of {}", jump(&x));
        assert_eq!(b.r().news, ["Bad-Xx00 cut out for a moment and has started anew."], "once");
        b.r().item(id).unwrap().drawn.set("fault", 0.0);
        b.play(0.1, tone);
        let after = b.play(0.2, tone);
        assert!((peak(&after) / peak(&before[19200..]) - 1.0).abs() < 0.02, "{} and {}", peak(&after), peak(&before[19200..]));
        assert!(b.r().order.on == [id] && !b.r().item(id).unwrap().broken);
        assert_eq!(ASKED.get(), 0);
    }
}

#[test]
fn a_pedal_that_fails_leaves_the_sound_smoothly_and_says_so() {
    let fault = 3.0;
    let mut b = Bench::playing("bad");
    b.add("phasecm74");
    let id = b.r().add(&bad::KIND, 0).unwrap();
    b.add("fuzzeh70");
    let fuzz = b.r().order.on[2];
    b.silent(0.1);
    b.r().step_on(fuzz);
    let tone = sine(220.0, 0.2);
    b.play(0.5, tone);
    let before = b.play(0.1, tone);
    b.r().item(id).unwrap().drawn.set("fault", fault);
    let x = b.play(0.2, tone);
    assert!(x.iter().flatten().all(|x| x.is_finite()));
    assert!(jump(&x) < jump(&before) + 0.3 / 80.0, "a step of {} where {} is usual", jump(&x), jump(&before));
    let mean = x[4800..].iter().map(|x| x[0]).sum::<f32>() / (x.len() - 4800) as f32;
    assert!(mean.abs() < 0.02, "what it added is gone: {mean}");
    // another with the same settings takes its place. That fails in the same way, and then it stays out
    let new = b.r().order.on[0];
    assert!(new != id && !b.r().item(new).unwrap().broken);
    assert!(b.r().news.iter().any(|n| n == "Bad-Xx00 failed and has started again."), "{:?}", b.r().news);
    let x = b.play(0.5, tone);
    assert!(x.iter().flatten().all(|x| x.is_finite()) && peak(&x[9600..]) > 0.1);
    assert!(b.r().order.on[0] == new && b.r().item(new).unwrap().broken && !b.r().item(new).unwrap().is_on());
    assert!(b.r().news.iter().any(|n| n.contains("keeps failing")), "{:?}", b.r().news);
    assert_eq!(ASKED.get(), 0);
    b.r().step_on(new);
    let x = b.play(0.5, tone);
    assert!(x.iter().flatten().all(|x| x.is_finite()) && peak(&x[9600..]) > 0.1);
    assert_eq!(b.r().order.on.len(), 3);
}

#[test]
fn damaged_settings_of_any_pedal_do_no_harm() {
    let all: Vec<_> = pedals::ALL.iter().map(|k| k.effect.linked).collect();
    synth_host::trials::unreadable_settings_leave_the_defaults(&all);
    synth_host::trials::what_is_not_a_number_changes_nothing(&all);
    synth_host::trials::the_host_is_told_to_read_the_values_after_a_load(&all);
}

#[test]
fn wrong_values_of_any_pedal_become_right_ones() {
    let all: Vec<_> = pedals::ALL.iter().map(|k| k.effect.linked).collect();
    synth_host::trials::wrong_values_become_right_ones(&all);
}

#[test]
fn a_pedal_that_failed_is_well_again_when_it_comes_back() {
    let mut b = Bench::playing("well");
    let id = b.r().add(&bad::KIND, 0).unwrap();
    b.r().item(id).unwrap().drawn.set("fault", 3.0);
    let tone = sine(220.0, 0.2);
    for _ in 0..5 { b.play(0.2, tone); }
    let now = b.r().order.on[0];
    assert!(b.r().item(now).unwrap().broken);
    b.r().item(now).unwrap().drawn.set("fault", 0.0);
    b.r().hide(now);
    b.play(0.3, tone);
    b.r().undo();
    b.play(0.3, tone);
    assert!(!b.r().item(now).unwrap().broken && b.r().item(now).unwrap().is_on());
    assert!(peak(&b.play(0.3, tone)) > 0.45, "and heard");
}

/// Effects that the tests need: one whose sides differ, and one that starts with a burst.
mod odd {
    use super::bad::Knobs;
    use synth_plugin::outboard::{Fitted, Unit};
    use synth_surface::Shared;

    struct Odd<const SIDES: bool>;
    impl<const SIDES: bool> Unit for Odd<SIDES> {
        const NAME: &'static str = "Odd-Xx00";
        const CLAP_ID: &'static str = if SIDES { "dev.dpvy.sides" } else { "dev.dpvy.early" };
        const DESCRIPTION: &'static str = "";
        const IDS: &'static [&'static str] = &["fault"];
        type Params = Knobs;
        type Sound = usize;
        fn panel() -> synth_panel::Panel {
            synth_panel::Panel { name: "Odd", tagline: "", size: (200, 200), style: synth_panel::STOMP, rows: vec![] }
        }
        fn make(_: f32) -> usize { 0 }
        fn clear(s: &mut usize) { *s = 0 }
        fn run(s: &mut usize, _: &dyn Fn(usize) -> f32, _: &synth_dsp::tape::Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
            for (l, r) in left.iter_mut().zip(right) {
                if SIDES { *r *= -0.5 } else if *s < 240 { (*l, *r) = (*l + 0.8, *r + 0.8) }
                *s += 1;
            }
        }
        fn tail_s(_: &usize) -> Option<f32> { None }
    }
    pub static SIDES: crate::pedals::Kind = crate::pedals::Kind { id: "sides", effect: Fitted::new::<Odd<true>>(), size: 1.0, rings: false };
    pub static EARLY: crate::pedals::Kind = crate::pedals::Kind { id: "early", effect: Fitted::new::<Odd<false>>(), size: 1.0, rings: false };
}

#[test]
fn a_pedal_that_starts_with_a_burst_plays_it_unheard() {
    let mut b = Bench::playing("early");
    b.r().add(&odd::EARLY, 0).unwrap();
    assert!(peak(&b.play(0.3, sine(110.0, 0.1))) < 0.101);
}

// --- howling

#[test]
fn a_loop_through_the_mixer_is_cut_and_stays_cut() {
    for (gain, late) in [(1.3, 400), (2.0, 1400), (6.0, 700)] {
        let mut box_ = Nature::new("Box", 2, 2, 48000.0);
        box_.loops = Some((0, gain / 2.0, late)); // both outputs are added
        let mut b = Bench::new(&format!("howl-{late}"), vec![box_]);
        b.r().choose(Some(BOX.into()), Some(BOX.into()));
        b.r().choose_level(Level::Own(0.0));
        b.r().sound(true);
        b.r().set_volume(0.0);
        let mut heard = Vec::new();
        for _ in 0..90 { heard.extend(b.play(0.1, |t| 0.02 * strum_f(t))); }
        let on = heard.iter().rposition(|x| x[0] != 0.0).unwrap() as f32 / 48000.0;
        println!("gain {gain}, {late} samples: silent after {on:.2} s, {:.2} s of them loud", loud(&heard));
        assert_eq!(b.r().silence, Some(Silence::Howled));
        assert!(on < 7.0 && loud(&heard) < 2.0);
        assert_eq!(ASKED.get(), 0);
        assert_eq!(peak(&b.play(1.0, strum_f)), 0.0, "until the player turns it on");
        // without the loop it then goes on
        b.world.world().devices[0].loops = None;
        b.r().sound(true);
        assert!(peak(&b.play(1.0, strum_f)) > 0.01);
        b.play(3.0, strum_f);
        assert_eq!(b.r().silence, None);
    }
}

/// Seconds of it that are over half of full scale.
fn loud(x: &[[f32; 2]]) -> f32 {
    x.iter().filter(|x| x[0].abs() > 0.5 || x[1].abs() > 0.5).count() as f32 / 48000.0
}

#[test]
fn a_loop_after_a_held_note_is_cut_all_the_same() {
    // into the input that was believed, at full scale and at a quarter of it, and into another one of a mixer
    for (trim, back, other) in [(0.0, 1.5, false), (30.0, 0.25, false), (12.8, 1.0, true)] {
        let mut b = Bench::new(&format!("believed-{trim}"), vec![Nature::new("Box", 4, 2, 48000.0)]);
        b.r().choose(Some(BOX.into()), Some(BOX.into()));
        b.r().choose_level(Level::Own(trim));
        b.r().sound(true);
        b.r().set_volume(0.0);
        b.play(4.0, sine(330.0, 0.01));
        assert_eq!(b.r().silence, None);
        b.world.world().devices[0].loops = Some((if other { 2 } else { 0 }, back / 2.0, 700));
        if other { b.r().choose_channel(2) }
        let mut heard = Vec::new();
        while heard.len() < 20 * 48000 && b.r().silence.is_none() {
            let at = b.at;
            let out = b.world.play(9600, &mut |_, k| 0.001 * strum_f((at + k) as f32 / 48000.0));
            b.at += out[0].len();
            b.r().tick();
            heard.extend(out[0].iter().zip(&out[1]).map(|(l, r)| [*l, *r]));
        }
        println!("trim {trim}, back {back}: {:?} after {:.1} s, {:.2} s of them loud", b.r().silence, heard.len() as f32 / 48000.0, loud(&heard));
        assert_eq!(b.r().silence, Some(Silence::Howled));
        assert!(loud(&heard) < if other { 0.5 } else { 1.8 }, "{}", loud(&heard));
    }
}

#[test]
fn a_loop_that_comes_back_small_is_cut_as_soon() {
    for (trim, back) in [(30.0, 0.25), (30.0, 0.1), (12.8, 0.5)] {
        let mut box_ = Nature::new("Box", 2, 2, 48000.0);
        box_.loops = Some((0, back / 2.0, 700));
        let mut b = Bench::new(&format!("small-{trim}-{back}"), vec![box_]);
        b.r().choose(Some(BOX.into()), Some(BOX.into()));
        b.r().choose_level(Level::Own(trim));
        b.r().sound(true);
        b.r().set_volume(0.0);
        let mut heard = Vec::new();
        for _ in 0..90 { heard.extend(b.play(0.1, |t| 0.02 * strum_f(t))); }
        println!("trim {trim}, back {back}: {:.2} s loud", loud(&heard));
        assert_eq!(b.r().silence, Some(Silence::Howled));
        assert!(loud(&heard) < 0.7, "{}", loud(&heard));
    }
}

/// A loop with these pedals in it, at their usual settings, and nobody playing but the noise of a guitar.
#[derive(Clone, Copy)]
struct Loop<'a> {
    pedals: &'a [&'a str],
    trim: f32,
    volume: f32,
    /// How much of what comes out goes back in, how many samples later, and whether the devices say so.
    back: f32,
    late: usize,
    told: bool,
    /// Seconds of a held note before, which the guard believes.
    held: f32,
    /// How loud somebody plays chords all the while.
    along: f32,
    /// What a limiter on the way back holds it at.
    limit: f32,
}
const LOOP: Loop = Loop { pedals: &[], trim: 12.8, volume: 0.0, back: 1.0, late: 700, told: true, held: 0.0, along: 0.0, limit: 1e9 };

impl Loop<'_> {
    /// Seconds of it that were loud, and whether it was cut, in so many. `set` may turn knobs.
    fn run(self, name: &str, seconds: usize, set: impl FnOnce(&mut Rig, &[u32])) -> (f32, bool) {
        let mut box_ = Nature::new("Box", 2, 2, 48000.0);
        if self.told { box_.delay = (self.late as u32 / 2, self.late as u32 / 2) }
        let mut b = Bench::new(name, vec![box_]);
        b.r().choose(Some(BOX.into()), Some(BOX.into()));
        b.r().choose_level(Level::Own(self.trim));
        b.r().sound(true);
        b.r().set_volume(self.volume);
        let ids: Vec<u32> = self.pedals.iter().map(|p| b.add(p)).collect();
        set(b.r(), &ids);
        b.silent(0.3);
        if self.held > 0.0 {
            b.play(self.held, sine(330.0, 0.2));
            b.silent(0.3);
            assert_eq!(b.r().silence, None, "{name}: a held note");
        }
        (b.world.world().devices[0].loops, b.world.world().devices[0].limit) = (Some((0, self.back / 2.0, self.late)), self.limit);
        let mut heard = Vec::new();
        while heard.len() < seconds * 48000 && b.r().silence.is_none() { heard.extend(b.play(0.1, |t| 0.0003 * noise((t * 48000.0) as u32) + self.along * strum_f(t))) }
        let of_volume = 10.0_f32.powf(self.volume / 20.0);
        let loud = heard.chunks(960).filter(|w| peak(w) > 0.5 * of_volume).count() as f32 * 0.02;
        (loud, b.r().silence == Some(Silence::Howled))
    }
}
/// Random, within 1.
fn noise(k: u32) -> f32 {
    let x = (k ^ 0x9E37_79B9).wrapping_mul(0x85EB_CA6B);
    (x ^ (x >> 15)).wrapping_mul(0xC2B2_AE35) as f32 / u32::MAX as f32 * 2.0 - 1.0
}
/// Does each of these, and then fails with all that is wrong. On threads of their own: as many as the tests may have, or a third of the computer's.
fn side_by_side<T: Sync>(all: &[T], one: impl Fn(usize, &T) -> Result<(), String> + Sync) {
    let bad = std::sync::Mutex::new(Vec::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let told = std::env::var("RUST_TEST_THREADS").ok().and_then(|n| n.parse().ok());
    let threads = told.unwrap_or_else(|| std::thread::available_parallelism().map_or(2, |n| n.get().div_ceil(3)));
    std::thread::scope(|s| for _ in 0..threads { s.spawn(|| while let Some((i, x)) = { let i = next.fetch_add(1, Relaxed); all.get(i).map(|x| (i, x)) } { if let Err(e) = one(i, x) { bad.lock().unwrap().push(e) } }); });
    assert!(bad.lock().unwrap().is_empty(), "{}", bad.lock().unwrap().join("\n"));
}

#[test]
fn a_loop_is_cut_whatever_pedals_are_in_it() {
    let alone: Vec<[&str; 1]> = pedals::ALL.iter().map(|k| [k.id]).collect();
    let boards: [&[&str]; 2] = [&["wahdu82", "driveib79", "phasemx74", "chorusr82"], &["compte62", "chorusr82", "plateet57"]];
    let mut all = Vec::new();
    for held in [0.0, 4.0] {
        for pedals in &alone { all.push(Loop { pedals, held, ..LOOP }) }
        for pedals in boards { for (volume, back) in [(-12.0, 1.0), (-12.0, 4.0), (0.0, 1.0)] { all.push(Loop { pedals, held, volume, back, trim: 10.8, ..LOOP }) } }
    }
    side_by_side(&all, |i, l| {
        let (loud, cut) = l.run(&format!("through-{i}"), 60, |_, _| {});
        println!("{:?} after {} s, volume {}, back {}: {loud:.1} s loud, {}", l.pedals, l.held, l.volume, l.back, if cut { "cut" } else { "still on" });
        // what never gets loud may go on
        if if cut { loud < 10.0 } else { loud < 0.5 } { Ok(()) } else { Err(format!("{:?} after {} s: {loud} s loud, cut: {cut}", l.pedals, l.held)) }
    });
}

#[test]
fn a_loop_is_cut_that_dies_down_or_jumps_or_has_somebody_playing_along() {
    // dies down altogether when it is asked; jumps by 20 dB from one look to the next; and never falls below what somebody plays
    let all = [
        Loop { volume: -12.0, back: 6.0, trim: 0.0, late: 450, held: 4.0, ..LOOP }, Loop { back: 3.0, trim: 6.0, late: 450, held: 4.0, ..LOOP }, Loop { pedals: &["phasecm74"], back: 1.5, late: 200, ..LOOP }, Loop { pedals: &["ensemblea74"], trim: 0.0, back: 1.5, late: 200, held: 4.0, ..LOOP },
        Loop { pedals: &["filterma74"], trim: 0.0, back: 1.5, held: 4.0, ..LOOP }, Loop { pedals: &["filterma74"], back: 0.5, late: 1700, ..LOOP }, Loop { pedals: &["filterma74", "pitchev75", "phaseeh74"], back: 6.0, late: 200, held: 4.0, ..LOOP },
        Loop { along: 1.0, ..LOOP }, Loop { along: 1.0, held: 4.0, ..LOOP },
    ];
    side_by_side(&all, |i, l| {
        let (loud, cut) = l.run(&format!("hard-{i}"), 30, |_, _| {});
        println!("{:?} after {} s, volume {}, back {}, along {}: {loud:.1} s loud, {}", l.pedals, l.held, l.volume, l.back, l.along, if cut { "cut" } else { "still on" });
        if cut && loud < 7.0 { Ok(()) } else { Err(format!("{i}, {:?}: {loud} s loud, cut: {cut}", l.pedals)) }
    });
}

#[test]
fn a_loop_is_cut_that_a_limiter_or_a_full_input_hides_from_the_dips() {
    let mut all = Vec::new();
    for held in [0.0, 4.0] {
        for late in [200, 700, 2400] { for (volume, back) in [(0.0, 10.0), (-12.0, 40.0), (0.0, 40.0)] { all.push(Loop { trim: 0.0, late, held, volume, back, ..LOOP }) } }
        for pedals in [&[][..], &["compte62"], &["fuzzse73"]] { for limit in [0.1, 0.25] { for volume in [0.0, -12.0] { all.push(Loop { pedals, limit, held, volume, back: 4.0, ..LOOP }) } } }
    }
    side_by_side(&all, |i, l| {
        let (loud, cut) = l.run(&format!("hidden-{i}"), 40, |_, _| {});
        println!("{:?} after {} s, {} samples late, volume {}, back {}, held at {}: {loud:.1} s loud, {}", l.pedals, l.held, l.late, l.volume, l.back, l.limit, if cut { "cut" } else { "still on" });
        if cut && loud < if l.limit < 1.0 { 16.0 } else { 4.0 } { Ok(()) } else { Err(format!("{i}, {:?}, after {} s, {} late, held at {}: {loud} s loud, cut: {cut}", l.pedals, l.held, l.late, l.limit)) }
    });
}

#[test]
fn a_loop_that_comes_back_late_is_cut_whether_the_devices_say_so_or_not() {
    let mut all = Vec::new();
    for late in [4800, 9600, 14_400] { for told in [true, false] { for held in [0.0, 4.0] { for back in [1.5, 1.0] { all.push(Loop { late, told, held, back, trim: if back > 1.0 { 0.0 } else { 12.8 }, ..LOOP }) } } } }
    side_by_side(&all, |i, l| {
        let (loud, cut) = l.run(&format!("late-{i}"), 60, |_, _| {});
        println!("{} samples late, told: {}, after {} s, back {}: {loud:.1} s loud", l.late, l.told, l.held, l.back);
        if cut && loud < 5.0 { Ok(()) } else { Err(format!("{} samples late, told: {}, after {} s, back {}: {loud} s loud, cut: {cut}", l.late, l.told, l.held, l.back)) }
    });
}

/// Every dip in a tone that is held: by how many dB, and for how many seconds.
fn dips(x: &[[f32; 2]]) -> Vec<(f32, f32)> {
    // three waves of 330 Hz are 436 samples
    let level: Vec<f32> = x.windows(436).step_by(48).map(|w| (w.iter().map(|x| x[0] * x[0]).sum::<f32>() / 436.0).sqrt()).collect();
    let most = level.iter().fold(0.0_f32, |m, x| m.max(*x));
    level.chunk_by(|a, b| (*a < 0.8 * most) == (*b < 0.8 * most)).filter(|c| c[0] < 0.8 * most).map(|c| (db(c.iter().fold(most, |m, x| m.min(*x)) / most), c.len() as f32 / 1000.0)).collect()
}

#[test]
fn a_held_note_is_asked_about_with_one_dip_and_no_silence() {
    let mut b = Bench::playing("held-note");
    b.silent(0.3);
    let d = dips(&b.play(3.0, sine(330.0, 0.05))[4800..]);
    assert!(d.len() == 1 && (d[0].0 + 5.0).abs() < 0.2 && (d[0].1 - 0.13).abs() < 0.02, "{d:?}");
    // the input counts as the device gives it: this one is full only after the level has been raised
    b.r().choose_level(Level::Own(12.0));
    b.silent(0.3);
    let d = dips(&b.play(1.0, sine(330.0, 0.5))[4800..]);
    assert!(!d.is_empty() && d.iter().all(|d| d.0 > -6.0), "{d:?}");
}

#[test]
fn a_silence_lasts_for_as_long_as_the_devices_take() {
    for (late, want) in [(200, 0.97), (9600, 1.12)] {
        let mut box_ = Nature::new("Box", 2, 2, 48000.0);
        box_.delay = (late / 2, late / 2);
        box_.loops = Some((0, 1.0, 200));
        let mut b = Bench::new(&format!("as-long-{late}"), vec![box_]);
        b.r().choose(Some(BOX.into()), Some(BOX.into()));
        b.r().choose_level(Level::Own(0.0));
        b.r().set_volume(0.0);
        b.r().sound(true);
        let x = b.play(4.0, |t| 0.01 * strum_f(t));
        let silent = x[9600..].chunk_by(|a, b| (*a == [0.0; 2]) == (*b == [0.0; 2])).find(|c| c[0] == [0.0; 2] && c.len() > 2400).map_or(0.0, |c| c.len() as f32 / 48000.0);
        assert!((silent - want).abs() < 0.05, "{late} samples: {silent} s");
    }
}

#[test]
fn a_faint_loop_that_a_distortion_makes_loud_is_cut() {
    for back in [0.002, 0.005] {
        let up = |r: &mut Rig, ids: &[u32]| for k in ["volume", "distortion"] { r.item(ids[0]).unwrap().drawn.set(k, 1e6) };
        let (loud, cut) = Loop { pedals: &["drivepc79"], back, ..LOOP }.run(&format!("faint-{back}"), 20, up);
        println!("{:.0} dB back: {loud:.1} s loud", db(back));
        assert!(cut && loud < 5.0, "{loud} s, cut: {cut}");
    }
}

#[test]
fn more_volume_or_another_level_ends_the_belief_in_a_player() {
    // a note that is held is asked about after two seconds, and then not for ten; and a guard that doubts asks about what it has heard so far
    for (what, change, asks) in [
        ("nothing", &(|_: &mut Rig| {}) as &dyn Fn(&mut Rig), false), ("softer", &|r| r.set_volume(-30.0), false),
        ("louder", &|r| r.set_volume(-10.0), true), ("another level", &|r| r.choose_level(Level::Own(1.0)), true),
    ] {
        let mut b = Bench::playing(&format!("belief-{what}"));
        b.r().set_volume(-20.0);
        let note = sine(330.0, 0.05);
        b.silent(0.3);
        assert!(dips(&b.play(3.0, note)[4800..]).len() == 1 && dips(&b.play(2.5, note)).is_empty());
        change(b.r());
        // once the change itself is over
        b.play(0.03, note);
        assert_eq!(dips(&b.play(0.5, note)).len(), asks as usize, "{what}");
    }
}

#[test]
fn howling_is_not_forgotten_when_another_block_is_chosen_at_once() {
    let mut box_ = Nature::new("Box", 2, 2, 48000.0);
    box_.loops = Some((0, 1.0, 700));
    let mut b = Bench::new("howled-at-once", vec![box_]);
    b.r().choose(Some(BOX.into()), Some(BOX.into()));
    b.r().choose_level(Level::Own(0.0));
    b.r().sound(true);
    b.r().set_volume(0.0);
    // nobody looks meanwhile
    for _ in 0..9000 {
        let at = b.at;
        b.world.play(64, &mut |_, k| 0.02 * strum_f((at + k) as f32 / 48000.0));
        b.at += 64;
        if b.r().link.howled.load(Acquire) { break }
    }
    b.r().choose_frames(128);
    assert_eq!((b.r().silence.clone(), b.r().frames()), (Some(Silence::Howled), Some(128)));
    assert_eq!(peak(&b.play(1.0, strum_f)), 0.0);
}

/// Echo-Bo81 with the echo all the way up, at this place of REPEAT RATE.
fn runs_away(r: &mut Rig, id: u32, rate: f32) {
    for (knob, v) in [("intensity", 1.0), ("echo", 1.0), ("rate", rate)] { r.item(id).unwrap().drawn.set(knob, v) }
}

#[test]
fn a_loop_through_what_turns_or_rings_by_itself_is_cut() {
    let sets: [(&str, &[(&str, f32)]); 4] = [
        ("rotorle63", &[("speed", 0.0)]), ("rotorle63", &[("speed", 1.0)]), ("phasemu75", &[("input_b", 0.0), ("sync", 1.0), ("feedback_a", 1.0), ("feedback_b", 1.0)]), ("echobo81", &[("intensity", 1.0), ("echo", 1.0), ("rate", 0.5)]),
    ];
    let mut all = Vec::new();
    for set in sets { for held in [0.0, 4.0] { for late in [300, 2400] { all.push((set, Loop { held, late, volume: -12.0, back: 4.0, ..LOOP })) } } }
    side_by_side(&all, |i, ((pedal, set), l)| {
        let (loud, cut) = Loop { pedals: &[pedal], ..*l }.run(&format!("moving-{i}"), 40, |r, ids| for (k, v) in *set { r.item(ids[0]).unwrap().drawn.set(k, *v) });
        println!("{pedal} {set:?} after {} s, {} samples late: {loud:.1} s loud, {}", l.held, l.late, if cut { "cut" } else { "still on" });
        if cut && loud < 10.0 { Ok(()) } else { Err(format!("{i}, {pedal} {set:?}: {loud} s loud, cut: {cut}")) }
    });
}

#[test]
fn an_echo_that_runs_away_stays_within_the_volume_and_is_not_taken_for_a_loop() {
    for rate in [0.0, 0.5, 1.0] {
        let mut b = Bench::playing(&format!("runaway-{rate}"));
        let id = b.add("echobo81");
        runs_away(b.r(), id, rate);
        b.silent(0.3);
        b.play(1.0, strum_f);
        // by itself, then under somebody who plays loudly
        let mut over = 0.0_f32;
        for along in [0.0, 1.0] {
            for second in 0..20 {
                let x = b.play(1.0, |t| 0.0003 * noise((t * 48000.0) as u32) + along * strum_f(t));
                assert!(peak(&x) <= 1.0);
                assert!(second < 15 || peak(&x) > 0.7, "it goes on: {}", peak(&x));
                over = over.max(b.r().link.over.take());
            }
            assert_eq!(b.r().silence, None, "rate {rate}, along {along}");
        }
        println!("rate {rate}: the output's limit takes off up to {:.1} dB", db(over));
        // its foot switch ends it
        b.silent(0.5);
        b.r().step_on(id);
        b.silent(0.1);
        assert!(peak(&b.silent(0.5)) < 0.001);
    }
}

#[test]
fn playing_is_not_taken_for_a_loop() {
    // chords, a note that swells, one held by a magnetic bow, and a clipped one
    let swell = |t: f32| 0.5 * sine(196.0, 1.0)(t) * (t % 4.0 / 4.0).powi(2);
    let held = sine(330.0, 0.3);
    let clipped = |t: f32| (20.0 * strum_f(t)).clamp(-1.0, 1.0);
    for (name, guitar) in [("chords", &strum_f as &dyn Fn(f32) -> f32), ("swell", &swell), ("held", &held), ("clipped", &clipped)] {
        let mut b = Bench::playing(&format!("playing-{name}"));
        b.add("fuzzeh70");
        let x = b.play(25.0, guitar);
        let quiet = x.windows(2).filter(|w| w.iter().all(|x| *x == [0.0; 2])).count() as f32 / 48000.0;
        println!("{name}: {quiet:.2} s silent of 25");
        assert_eq!(b.r().silence, None, "{name}");
        assert!(quiet < 0.5, "{name}");
    }
}

#[test]
fn two_phasers_side_by_side_come_out_as_two_sides() {
    let mut b = Bench::playing("sides");
    let id = b.add("phasemu75");
    for (input_b, two) in [(1.0, false), (0.0, true), (2.0, true)] {
        for (k, v) in [("input_b", input_b), ("sync", 1.0)] { b.r().item(id).unwrap().drawn.set(k, v) }
        b.silent(0.5);
        let x = b.play(2.0, strum_f);
        let apart = rms(&x.iter().map(|[l, r]| [l - r; 2]).collect::<Vec<_>>()) / rms(&x);
        println!("input {input_b}: {apart:.3}");
        assert_eq!(apart > 0.1, two, "input {input_b}: {apart}");
    }
}

// --- devices

/// Steps of `x`, which is a tone that usually has steps of `usual`: nothing jumps. A fade of 10 ms from `most` has 480 steps of its own.
#[track_caller]
fn smooth(x: &[f32], usual: f32, what: &str) {
    let most = x.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
    let j = x.windows(2).fold(0.0_f32, |m, w| m.max((w[1] - w[0]).abs()));
    assert!(j < 1.1 * usual + 3.0 * most / 480.0, "{what}: a step of {j}, {usual} is usual");
}

#[test]
fn the_sound_its_level_and_its_volume_change_without_a_click() {
    let mut b = Bench::playing("switch");
    let tone = sine(110.0, 0.3);
    for (what, change) in [
        ("off", &(|r: &mut Rig| r.sound(false)) as &dyn Fn(&mut Rig)), ("on", &|r| r.sound(true)), ("softer", &|r| r.set_volume(-30.0)), ("louder", &|r| r.set_volume(0.0)),
        ("a higher level", &|r| r.choose_level(Level::Own(9.0))), ("a lower one", &|r| r.choose_level(Level::Own(-9.0))),
    ] {
        // the change comes at the top of the wave, where a step shows: 11 and a quarter of 33 waves
        let mut x = b.play(11.25 / 110.0, tone);
        change(b.r());
        x.extend(b.play(21.75 / 110.0, tone));
        let left: Vec<f32> = x.iter().map(|x| x[0]).collect();
        // at its loudest, 0.3 raised by 9 dB
        smooth(&left, 0.3 * 2.82 * TAU * 110.0 / 48000.0, what);
    }
    // another board too
    b.r().choose_level(Level::Own(0.0));
    b.add("phasecm74");
    b.play(0.5, tone);
    b.r().save_board("one");
    for _ in 0..2 {
        let mut x = b.play(0.1, tone);
        b.r().open_board("one");
        x.extend(b.play(0.4, tone));
        smooth(&x.iter().map(|x| x[0]).collect::<Vec<_>>(), 1.3 * 0.3 * TAU * 110.0 / 48000.0, "another board");
    }
    assert_eq!(ASKED.get(), 0);
}

#[test]
fn another_input_other_outputs_and_another_block_come_in_after_a_fade() {
    let mut b = Bench::new("fades", vec![Nature::new("Box", 2, 4, 48000.0)]);
    b.r().choose(Some(BOX.into()), Some(BOX.into()));
    b.r().sound(true);
    b.r().choose_level(Level::Own(0.0));
    b.r().set_volume(0.0);
    let tone = |c: usize, k: usize| { let w = TAU * 110.0 * (k % 4800) as f32 / 48000.0; if c == 0 { 0.3 * w.sin() } else { 0.8 * w.cos() } };
    let mut all = vec![Vec::new(); 4];
    let mut go = |b: &mut Bench| {
        let mut last = Vec::new();
        // the window looks 30 times a second; the change comes at no special place of the wave
        for _ in 0..13 {
            let at = b.at;
            let o = b.world.play(1700, &mut |c, k| tone(c, at + k));
            b.at += o[0].len();
            b.r().tick();
            for (a, o) in all.iter_mut().zip(&o) { a.extend(o) }
            last = o;
        }
        [0, 1, 2, 3].map(|c: usize| (last[c].iter().fold(0.0_f32, |m, x| m.max(x.abs())) * 10.0).round() / 10.0)
    };
    assert_eq!(go(&mut b), [0.3, 0.3, 0.0, 0.0]);
    b.r().choose_channel(1);
    assert_eq!(go(&mut b), [0.8, 0.8, 0.0, 0.0]);
    b.r().choose_pair([2, 3]);
    assert_eq!(go(&mut b), [0.0, 0.0, 0.8, 0.8]);
    for frames in [1024, 32, 64] {
        b.r().choose_frames(frames);
        assert_eq!(go(&mut b), [0.0, 0.0, 0.8, 0.8]);
        assert_eq!((b.r().frames(), b.r().silence.clone()), (Some(frames), None));
    }
    for (c, x) in all.iter().enumerate() { smooth(x, 0.8 * TAU * 110.0 / 48000.0, &format!("output {c}")) }
    // and no long silence
    let silent = all[2].split(|x| x.abs() > 1e-4).map(<[f32]>::len).skip(1).max().unwrap();
    assert!(silent < 48000 / 4, "{silent} samples");
}

#[test]
fn another_device_is_heard_when_the_player_says_so() {
    let mut b = Bench::new("other", vec![Nature::new("Box", 2, 2, 48000.0), Nature::new("Desk", 2, 2, 48000.0)]);
    b.r().choose(Some(BOX.into()), Some(BOX.into()));
    b.r().sound(true);
    for (input, output, volume) in [(BOX, "desk", QUIET), ("desk", "desk", -3.0)] {
        b.r().set_volume(-3.0);
        assert!(peak(&b.play(0.3, strum_f)) > 0.01);
        b.r().choose(Some(input.into()), Some(output.into()));
        assert_eq!((b.r().silence.clone(), b.r().volume().round()), (Some(Silence::Asked), volume));
        b.play(0.1, strum_f);
        assert_eq!(peak(&b.play(0.5, strum_f)), 0.0);
        assert!(b.world.runs() && b.r().opening.is_none());
        b.r().sound(true);
        assert!(peak(&b.play(0.5, strum_f)) > 0.01);
    }
}

#[test]
fn the_volume_is_the_loudest_that_comes_out() {
    let mut b = Bench::playing("ceiling");
    b.r().set_volume(6.0);
    assert_eq!(b.r().volume(), 0.0);
    b.r().choose_level(Level::Own(20.0));
    for volume in [0.0, QUIET, -30.0] {
        b.r().set_volume(volume);
        b.silent(0.5);
        let from = b.at as f32 / 48000.0;
        // 7 V and dying away, as strings do: a tone that never falls would be taken for our own sound
        let string = |t: f32| sine(110.0, 0.7)(t) * (-0.7 * (t - from)).exp();
        b.play(0.2, string);
        b.r().link.over.take();
        let x = b.play(0.5, string);
        // it is turned down and not clipped
        assert!((db(peak(&x)) - volume).abs() < 0.01 && (db(rms(&x)) - volume + 3.0).abs() < 0.3, "{} dB, {} on average", db(peak(&x)), db(rms(&x)));
        assert!(b.r().link.over.take() > 5.0);
    }
}

#[test]
fn a_device_that_stops_calling_holds_nothing_up() {
    let mut b = Bench::playing("stalled");
    let id = b.add("phasecm74");
    b.add("chorusr82");
    let since = Instant::now();
    for i in 0..300 { b.r().shift(id, if i % 2 == 0 { 1 } else { -1 }); }
    assert!(since.elapsed() < Duration::from_secs(4), "{:?}", since.elapsed());
    assert!(matches!(&b.r().silence, Some(Silence::Trouble(t)) if t.starts_with("Box has stopped")), "{:?}", b.r().silence);
    // it is tried again, and then plays as before
    b.later();
    assert_eq!(b.r().silence, None);
    b.agrees();
    assert!(peak(&b.play(0.5, strum_f)) > 0.01);
    // and it is seen without any change to the board
    b.r().called.1 -= Duration::from_secs(4);
    b.r().tick();
    assert!(matches!(b.r().silence, Some(Silence::Trouble(_))));
}

#[test]
fn blocks_of_any_size_over_strips_of_any_width_go_from_one_input_to_two_outputs() {
    for split in [14_usize, 1, 2] {
        for pair in [[1, 3], [2, 2]] {
            let (player, link) = (Arc::new(AtomicRefCell::new(Player::default())), Arc::<Link>::default());
            link.input.store(9, Relaxed);
            for (to, n) in link.outputs.iter().zip(pair) { to.store(n, Relaxed) }
            player.borrow_mut().chain.start(48000.0, &link);
            link.volume.set(1.0);
            link.sound.store(true, Relaxed);
            let mut synth = Synth::new(&odd::SIDES.effect.linked);
            synth.activate(48000.0);
            let _ = link.orders.push(Order::Add(Pedal::new(1, synth, true, false), 0));
            let mut call = io::call(player.clone(), link.clone());
            let guitar = |k: usize| 0.3 * (k as f32 * 0.02).sin();
            let mut at = 0;
            for n in [4096, 4096, 4096, 1, 63, 64, 1023, 1024, 1025, 4096, 7, 0, 333, 5000] {
                let x = |c: usize, k: usize| if c == 9 { guitar(at + k) } else { 0.9 };
                let ins: Vec<(Vec<f32>, usize)> = (0..14).step_by(split).map(|f| { let w = split.min(14 - f); ((0..n * w).map(|i| x(f + i % w, i / w)).collect(), w) }).collect();
                let w = split.min(4);
                let mut outs: Vec<Vec<f32>> = (0..4).step_by(w).map(|_| vec![f32::NAN; n * w]).collect();
                let strips: Vec<Strip> = ins.iter().map(|(s, c)| Strip { samples: s, channels: *c }).collect();
                let mut to: Vec<StripMut> = outs.iter_mut().map(|o| StripMut { samples: o, channels: w }).collect();
                counted(&mut || call(&strips, &mut to, n));
                for k in 0..n {
                    for c in 0..4 {
                        let (got, g) = (outs[c / w][k * w + c % w], guitar(at + k));
                        // the right side is half of the left, turned over; both on one output are added at half
                        let want = match (pair, c) { ([1, 3], 1) => g, ([1, 3], 3) => -0.5 * g, ([2, 2], 2) => 0.25 * g, _ => 0.0 };
                        if at >= 12288 { assert!((got - want).abs() < 2e-4, "strips of {split}, block of {n}, sample {k}, output {c}: {got} instead of {want}") }
                    }
                }
                at += n;
            }
            assert!((link.inputs[9].get() - 0.3).abs() < 1e-3 && link.inputs[13].get() == 0.9);
            for mut p in player.borrow_mut().chain.empty() { p.synth.deactivate() }
        }
    }
    assert_eq!(ASKED.take(), 0);
}

#[test]
fn a_mixer_with_many_inputs_gives_the_channel_that_was_chosen() {
    for rate in [44100.0, 48000.0] {
        let mut b = Bench::new(&format!("mixer-{rate}"), vec![Nature::new("Mixer", 28, 8, rate)]);
        b.r().choose(Some("mixer".into()), Some("mixer".into()));
        b.r().choose_level(Level::Own(0.0));
        b.r().choose_channel(20);
        b.r().choose_pair([4, 7]);
        b.r().sound(true);
        b.r().set_volume(0.0);
        // every input has something else, 1 to 28 hundredths
        let level = |c: usize| (c + 1) as f32 / 100.0;
        let out = b.world.play(rate as usize, &mut |c, k| level(c) * (TAU * 440.0 * k as f32 / rate as f32).sin());
        b.r().tick();
        for (c, o) in out.iter().enumerate() {
            let most = o[rate as usize / 2..].iter().fold(0.0_f32, |m, x| m.max(x.abs()));
            let want = if c == 4 || c == 7 { level(20) } else { 0.0 };
            assert!((most - want).abs() < 0.001, "output {c}: {most} instead of {want}");
        }
        for c in 0..28 { assert!((b.r().link.inputs[c].get() - level(c)).abs() < 0.001, "the meter of input {c}") }
        let (d, _, r) = b.r().delay().unwrap();
        assert_eq!((d.input, d.output, d.blocks, r), (118, 73, 128, rate));
        // and it is the same at the next start
        b.begin();
        assert_eq!((b.r().channel(), b.r().pair(), b.r().silence.clone()), (20, [4, 7], None));
        // the mixer now has fewer channels: no other one is taken in its place
        b.rig = None;
        b.world.world().devices[0].device.inputs.truncate(16);
        b.begin();
        assert_eq!(b.r().silence, Some(Silence::NoChannel(21)));
        b.r().sound(true);
        let x = b.world.play(rate as usize, &mut |_, _| 0.5);
        assert!(x.iter().flatten().all(|x| *x == 0.0));
        b.r().choose_channel(3);
        assert_eq!(b.r().silence, Some(Silence::Asked));
        b.r().sound(true);
        assert_eq!(b.r().silence, None);
    }
}

#[test]
fn the_mixers_own_mix_is_not_taken_for_the_guitar() {
    let mut zoom = Nature::new("ZOOM L-12", 14, 4, 48000.0);
    zoom.device.id = "zoom".into();
    let mut b = Bench::new("zoom", vec![zoom]);
    b.r().settings.started = true;
    b.r().choose(Some("zoom".into()), Some("zoom".into()));
    b.r().sound(true);
    assert!((b.r().level().trim() - 10.8).abs() < 0.1, "{}", b.r().level().trim());
    assert_eq!(b.r().silence, None);
    b.r().choose_channel(12);
    assert_eq!(b.r().silence, Some(Silence::OwnMix));
    assert_eq!(peak(&b.play(0.5, strum_f)), 0.0);
    b.r().choose_channel(0);
    assert_eq!(b.r().silence, Some(Silence::Asked));
}

#[test]
fn unplugging_while_playing_leaves_the_board_and_it_comes_back_by_itself() {
    let mut b = Bench::playing("unplug");
    for id in ["fuzzeh70", "chorusr82"] { b.add(id); }
    b.play(0.5, strum_f);
    let before = peak(&b.play(4.0, strum_f));
    for rate in [48000.0, 44100.0, 96000.0] {
        let gone = b.world.unplug("Box");
        b.later();
        assert_eq!(b.r().silence, Some(Silence::Gone("Box".into())));
        // the board goes on working meanwhile
        let id = b.add("phasecm74");
        b.r().shift(id, -1);
        b.r().hide(id);
        for _ in 0..100 {
            if b.r().items.iter().filter(|i| i.home.is_none()).count() == 2 { break }
            std::thread::sleep(Duration::from_millis(10));
            b.r().tick();
        }
        b.later();
        assert_eq!(b.r().silence, Some(Silence::Gone("Box".into())));
        b.world.world().devices.push(Nature { rate, ..gone });
        b.later();
        assert_eq!((b.r().silence.clone(), b.r().player_rate()), (None, rate));
        b.at = 0;
        let x = b.play(4.0, strum_f);
        assert!(peak(&x[..(0.05 * rate) as usize]) < 0.01 * before, "it doesn't come back with a burst");
        assert!((0.8..1.25).contains(&(peak(&x) / before)), "{} at {rate} Hz, {before} before", peak(&x));
    }
    // somebody sets another rate elsewhere
    b.world.set_rate("Box", 44100.0);
    b.r().tick();
    assert_eq!((b.r().silence.clone(), b.r().player_rate()), (None, 44100.0));
    // one that the player had turned off stays off when it comes back
    b.r().sound(false);
    let gone = b.world.unplug("Box");
    b.later();
    b.world.world().devices.push(gone);
    b.later();
    assert_eq!(b.r().silence, Some(Silence::Asked));
}

#[test]
fn a_guitar_in_one_device_and_speakers_on_another() {
    let mut b = Bench::new("two", vec![Nature::new("Box", 1, 0, 48000.0), Nature::new("Speakers", 0, 2, 48000.0)]);
    b.r().choose(Some(BOX.into()), Some("speakers".into()));
    b.r().sound(true);
    assert!(peak(&b.play(0.5, strum_f)) > 0.01);
    b.world.unplug("Speakers");
    b.later();
    assert_eq!(b.r().silence, Some(Silence::Gone("Speakers".into())));
}

#[test]
fn a_refusal_is_said_and_taken_back_without_a_new_start() {
    let mut b = Bench::new("refused", vec![Nature::new("Box", 2, 2, 48000.0)]);
    b.world.world().allowed = Allowed::No;
    b.r().settings.started = true;
    b.r().choose(Some(BOX.into()), Some(BOX.into()));
    assert_eq!(b.r().silence, Some(Silence::Refused));
    assert!(!b.r().can_sound());
    b.world.world().allowed = Allowed::Yes;
    b.later();
    assert!(b.r().can_sound());
}

#[test]
fn playing_hard_finds_the_level_and_the_player_takes_it() {
    let mut b = Bench::playing("measure");
    b.r().choose_level(Level::Own(12.0));
    let over = |b: &mut Bench| if let Some((Some(since), _)) = &mut b.r().measuring { *since -= Duration::from_secs(6) } else { panic!("it hasn't begun") };
    b.r().measure();
    // hum doesn't begin it, and nothing is heard meanwhile
    b.play(0.1, sine(50.0, 0.004));
    assert_eq!(peak(&b.play(0.5, sine(50.0, 0.004))), 0.0);
    b.r().guitar();
    assert!(matches!(b.r().measuring, Some((None, _))));
    assert_eq!(peak(&b.play(1.0, sine(110.0, 0.05))), 0.0);
    assert!((b.r().guitar() - 0.05).abs() < 1e-3);
    over(&mut b);
    b.r().guitar();
    let want = 20.0 * (levels::HARD / 0.05).log10();
    let Some(Found::Level(l, _)) = b.r().found.clone() else { panic!("{:?}", b.r().found) };
    assert!((l.trim() - want).abs() < 0.1 && b.r().level() == Level::Own(12.0) && b.r().measuring.is_none(), "it is found, and not yet used");
    b.play(0.5, sine(110.0, 0.05));
    assert!(peak(&b.play(0.5, sine(110.0, 0.05))) > 0.1, "the sound is back");
    b.r().take_found();
    assert!((b.r().level().trim() - want).abs() < 0.1 && b.r().found.is_none());
    assert_eq!(b.r().volume().round(), QUIET, "much louder, so the volume starts again where it does");
    assert!((db(peak(&b.play(0.5, sine(110.0, 0.05))[12000..])) - db(levels::HARD) - QUIET).abs() < 0.1);
    // only hum, until it gives up; and too much
    b.r().measure();
    b.play(0.1, sine(50.0, 0.004));
    b.r().guitar();
    b.r().began = b.r().began.map(|t| t - Duration::from_secs(16));
    b.r().guitar();
    assert!(matches!(b.r().found, Some(Found::Soft(_))), "{:?}", b.r().found);
    b.r().measure();
    b.play(0.1, sine(110.0, 1.0));
    b.r().guitar();
    over(&mut b);
    b.r().guitar();
    assert_eq!(b.r().found, Some(Found::Full));
    b.r().take_found();
    assert!((b.r().level().trim() - want).abs() < 0.1);
}

// --- between runs

#[test]
fn the_board_is_there_again_with_all_its_settings() {
    let mut b = Bench::playing("again");
    let ids: Vec<u32> = pedals::ALL.iter().map(|k| b.add(k.id)).collect();
    b.silent(0.1);
    b.r().step_on(ids[1]);
    b.r().step_on(ids[6]); // one without a footswitch of its own
    b.r().shift(ids[0], 5);
    b.r().hide(ids[4]);
    b.r().items[2].midi = Some([0xB0, 64]);
    b.silent(0.1);
    let was = b.r().board();
    assert!(was.pedals.iter().all(|p| p.state.is_object()));
    b.r().save_board("Sunday / slow");
    b.r().step_on(ids[2]);
    b.silent(0.1);
    b.later();
    assert!(b.r().changed());
    let was_last = b.r().board();
    b.begin();
    assert_eq!(b.r().board(), was_last);
    assert_eq!(b.r().settings.board.as_deref(), Some("Sunday / slow"));
    b.later();
    assert!(b.r().changed());
    assert_eq!(b.r().boards(), ["Sunday / slow"]);
    b.r().open_board("Sunday / slow");
    assert_eq!(b.r().board(), was);
    assert!(b.r().news.is_empty(), "{:?}", b.r().news);
    b.agrees();
    // nothing is undone into another board
    b.r().undo();
    assert_eq!(b.r().board(), was);
    b.r().forget_board("Sunday / slow");
    assert!(b.r().boards().is_empty());
}

#[test]
fn a_fuzz_from_before_it_had_two_circuits_opens_with_the_newer() {
    let mut b = Bench::playing("circuits");
    let id = b.add("fuzzty75");
    b.r().item(id).unwrap().drawn.set("circuit", 1.0);
    b.silent(0.1);
    b.r().save_board("older");
    let file = b.dir.join("boards/older.json");
    let mut v: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let circuit = |b: &mut Bench| { b.r().open_board("older"); b.silent(0.2); let id = b.r().order.on[0]; b.r().item(id).unwrap().drawn.get("circuit") };
    b.r().new_board();
    assert_eq!(circuit(&mut b), Some(1.0));
    fn forget(v: &mut serde_json::Value) -> usize {
        match v {
            serde_json::Value::Object(o) => o.remove("circuit").is_some() as usize + o.values_mut().map(forget).sum::<usize>(),
            serde_json::Value::Array(a) => a.iter_mut().map(forget).sum(),
            _ => 0,
        }
    }
    assert_eq!(forget(&mut v), 1);
    std::fs::write(&file, v.to_string()).unwrap();
    assert_eq!(circuit(&mut b), Some(0.0));
}

#[test]
fn a_level_with_an_old_name_opens_with_one_from_the_list() {
    let mut b = Bench::playing("old-name");
    b.r().choose_level(Level::Known("Focusrite Scarlett Solo or 2i2, 4th gen".into(), 7.0));
    b.rig = None;
    b.begin();
    let levels: Vec<_> = b.r().settings.levels.values().cloned().collect();
    assert_eq!(levels, [Level::Known(crate::levels::KNOWN[0].name.into(), 7.0)]);
}

#[test]
fn damaged_files_are_kept_aside_and_the_program_starts() {
    let mut b = Bench::playing("damaged");
    b.add("fuzzeh70");
    b.r().save_board("one");
    b.rig = None;
    for (file, was) in ["now.json", "pedalboard.json", "boards/one.json"].iter().zip([1, 1, 2]) {
        let path = b.dir.join(file);
        let good = std::fs::read(&path).unwrap();
        for bad in [&b""[..], b"{", b"[1, 2]", b"\xff\xfe\x00", &good[..good.len() / 2], b"{\"pedals\": 3, \"frames\": \"x\"}"] {
            std::fs::write(&path, bad).unwrap();
            b.begin();
            if file.contains("one") { b.r().open_board("one") }
            assert!(!b.r().news.is_empty(), "{file} with {bad:?}");
            b.rig = None;
            let _ = std::fs::remove_file(&path);
        }
        let kept = std::fs::read_dir(path.parent().unwrap()).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().contains(".bad")).count();
        assert!(kept >= 6 * was.min(1), "none is thrown away: {kept}");
        std::fs::write(&path, &good).unwrap();
    }
    // files that are in order but say nonsense
    for state in ["3", "{}", "{\"params\": {\"gain\": 1e99, \"on\": null}}", "null"] {
        b.rig = None; // it writes its own at the end
        std::fs::write(b.dir.join("now.json"), format!(
            "{{\"pedals\": [{{\"effect\": \"nosuch\"}}, {{\"effect\": \"fuzzeh70\", \"state\": {state}}}, {{\"effect\": \"{}\", \"hidden\": 99999}}]}}", kind("chorusr82").kept())).unwrap();
        b.begin();
        assert_eq!((b.r().order.on.len(), b.r().order.hidden.len()), (1, 1));
        assert!(b.r().news.iter().any(|n| n.contains("nosuch")));
        let id = b.r().order.hidden[0].0;
        b.r().show(id, None);
        assert_eq!(b.r().order.on.len(), 2);
        b.r().set_volume(0.0);
        assert!(peak(&b.play(1.0, strum_f)) > 0.001);
        b.agrees();
    }
}

#[test]
fn a_full_board_takes_no_more_and_plays() {
    let mut b = Bench::playing("full");
    for _ in 0..MOST { b.add("phasecm74"); }
    assert_eq!(b.r().add(kind("phasecm74"), 0), None);
    b.agrees();
    let id = b.r().order.on[3];
    b.r().hide(id);
    b.add("chorusr82");
    b.r().show(id, None);
    assert_eq!(b.r().order.on.len(), MOST);
    b.agrees();
    assert!(peak(&b.play(0.5, strum_f)) > 0.01);
}

#[test]
fn a_board_is_found_however_its_name_is_spelt() {
    let mut b = Bench::playing("names");
    b.add("phasecm74");
    b.r().save_board("Blues");
    assert_eq!((b.r().same_board("blues"), b.r().same_board("Blues"), b.r().same_board("Blue")), (Some("Blues".into()), Some("Blues".into()), None));
    // the window has asked: the new spelling takes its place
    b.r().new_board();
    b.r().save_board("blues");
    assert_eq!(b.r().boards(), ["blues"]);
    b.r().open_board("blues");
    assert!(b.r().order.on.is_empty());
    for n in ["Live 2.0", "Rock+roll", "100%", "a%b"] {
        std::fs::write(b.dir.join("boards").join(format!("{n}.json")), format!("{{\"pedals\": [{{\"effect\": \"{}\"}}]}}", kind("phasecm74").kept())).unwrap();
        assert!(b.r().boards().contains(&n.to_string()), "{n} among {:?}", b.r().boards());
        b.r().open_board(n);
        assert_eq!((b.r().settings.board.clone(), b.r().order.on.len()), (Some(n.into()), 1));
        b.r().save_board(n);
        assert_eq!(b.r().boards().iter().filter(|m| *m == n).count(), 1);
        b.r().forget_board(n);
        assert!(!b.r().boards().contains(&n.to_string()));
    }
}

// --- feet

#[test]
fn a_midi_switch_steps_on_its_pedal_and_a_treadle_moves_the_wah() {
    let mut b = Bench::playing("midi");
    // an expression pedal moves the pedals that have one, whatever its channel
    for (id, knobs) in [("wahdu82", &[][..]), ("phasemu75", &[("sweep_a", 1.0), ("sweep_b", 2.0)])] {
        let id = b.add(id);
        for (k, v) in knobs { b.r().item(id).unwrap().drawn.set(k, *v) }
        let mut at = |k, v| {
            b.r().ears.send([0xB5, k, v]);
            b.play(0.5, sine(500.0, 0.05));
            rms(&b.play(0.5, sine(500.0, 0.05)))
        };
        let [heel, toe, again] = [at(4, 0), at(11, 127), at(4, 0)];
        println!("{:.1}, {:.1} and {:.1} dB", db(heel), db(toe), db(again));
        assert!((db(toe) - db(heel)).abs() > 2.0 && (db(again) - db(heel)).abs() < 0.5);
        b.r().hide(id);
        b.silent(0.1);
    }
    let (wah, chorus) = (b.add("wahdu82"), b.add("chorusr82"));
    let hit = |b: &mut Bench, m: [u8; 3]| {
        b.r().ears.send(m);
        b.silent(0.05);
    };
    b.r().learning = Some(chorus);
    hit(&mut b, [0xB3, 80, 0]); // let go: not yet
    assert_eq!(b.r().learning, Some(chorus));
    hit(&mut b, [0xB3, 80, 127]);
    assert_eq!((b.r().learning, b.r().item(chorus).unwrap().midi), (None, Some([0xB0, 80])));
    assert!(b.r().item(chorus).unwrap().is_on(), "that press was only to learn it");
    hit(&mut b, [0xB3, 80, 0]);
    hit(&mut b, [0xB3, 80, 127]);
    assert!(!b.r().item(chorus).unwrap().is_on());
    hit(&mut b, [0xB3, 81, 127]);
    assert!(!b.r().item(chorus).unwrap().is_on());
    hit(&mut b, [0xB3, 80, 100]);
    assert!(b.r().item(chorus).unwrap().is_on());
    // the same one for another pedal: it leaves the first
    b.r().learning = Some(wah);
    hit(&mut b, [0xB3, 80, 127]);
    assert_eq!((b.r().item(wah).unwrap().midi, b.r().item(chorus).unwrap().midi), (Some([0xB0, 80]), None));
}

#[test]
fn more_midi_than_a_block_has_room_for_takes_no_memory() {
    let mut b = Bench::playing("flood");
    for id in ["wahdu82", "filterma74"] { b.add(id); }
    b.silent(0.3);
    for i in 0..40 {
        for n in 0..700 { b.r().ears.send([0xB0, [4, 11, 1, 64][n % 4], ((n + i) % 128) as u8]); }
        assert!(peak(&b.play(0.02, sine(110.0, 0.5))) <= 1.0);
    }
    assert_eq!(ASKED.get(), 0);
}

#[test]
fn an_input_brings_its_own_interfaces_output_along() {
    // as Windows has them: an interface is an input and an output
    let half = |name: &str, unit: &str, i, o| { let mut n = Nature::new(name, i, o, 48000.0); n.device.unit = unit.into(); n };
    let all = vec![half("Box in", "box", 2, 0), half("Desk out", "desk", 0, 2), half("Box out", "box", 0, 2), half("Desk in", "desk", 2, 0), half("Lone in", "lone", 1, 0), Nature::new("Both", 2, 2, 48000.0)];
    let b = Bench::new("partner", all);
    let id = |n: &str| Some(n.to_lowercase());
    let rig = b.rig.as_ref().unwrap();
    let go = |to: &str, was: Option<String>, out: Option<String>| rig.partner(rig.device(&id(to)).unwrap(), &was, &out);
    assert_eq!(go("Box in", None, None), id("Box out"), "the first choice");
    assert_eq!(go("Desk in", id("Box in"), id("Box out")), id("Desk out"), "both move together");
    assert_eq!(go("Box in", id("Box in"), id("Desk out")), id("Desk out"), "the player has the sound go elsewhere");
    assert_eq!(go("Lone in", id("Box in"), id("Box out")), id("Box out"), "it has no output of its own");
    assert_eq!(go("Desk in", id("Gone in"), id("Gone out")), id("Desk out"), "the old one is unplugged");
    assert_eq!(go("Both", id("Box in"), id("Box out")), id("Both"), "one device that is both");
}

/// An ASIO driver beside the same interface as Windows has it, in two halves.
fn with_a_driver() -> Vec<Nature> {
    let half = |name: &str, i, o| { let mut n = Nature::new(name, i, o, 48000.0); n.device.unit = "box".into(); n };
    let mut driver = Nature::new("Driver", 1, 2, 48000.0);
    (driver.device.whole, driver.device.unread) = (true, true);
    driver.truly = (vec!["Mic".into(), "Inst".into()], (1..=4).map(|n| format!("Line {n}")).collect());
    vec![half("Box in", 2, 0), half("Box out", 0, 2), driver]
}

#[test]
fn a_driver_goes_with_nothing_else() {
    let b = Bench::new("whole", with_a_driver());
    let id = |n: &str| Some(n.to_lowercase());
    let rig = b.rig.as_ref().unwrap();
    let d = |n: &str| rig.device(&id(n)).unwrap();
    assert_eq!(rig.partner(d("Driver"), &id("Box in"), &id("Box out")), id("Driver"));
    assert_eq!(rig.partner(d("Box in"), &id("Driver"), &id("Driver")), id("Box out"));
    assert_eq!(rig.source(d("Driver"), &id("Box in")), id("Driver"));
    assert_eq!(rig.source(d("Box out"), &id("Driver")), id("Box in"));
    assert_eq!(rig.source(d("Box out"), &None), None, "the player hasn't chosen");
    let lone = Nature::new("Lone in", 1, 0, 48000.0).device;
    assert_eq!(rig.partner(&lone, &id("Driver"), &id("Driver")), None, "better none than one that can't be");
}

#[test]
fn a_driver_shows_its_channels_once_it_is_open() {
    let mut b = Bench::new("unread", with_a_driver());
    let id = || Some("driver".to_string());
    b.r().settings.channels.insert("driver".into(), 1);
    b.r().settings.pairs.insert("driver".into(), [2, 3]);
    b.r().settings.started = true;
    b.r().choose(id(), id());
    let d = b.r().device(&id()).cloned().unwrap();
    assert!(!d.unread && d.inputs == ["Mic", "Inst"] && d.outputs.len() == 4, "{d:?}");
    assert_ne!(b.r().silence, Some(Silence::NoChannel(2)), "its second input is there after all");
    b.r().sound(true);
    b.r().set_volume(0.0);
    b.silent(0.3);
    let out = b.world.play(9600, &mut |c, k| if c == 1 { 0.3 * (k as f32 * 0.05).sin() } else { 0.0 });
    let top = |c: usize| out[c].iter().fold(0.0_f32, |m, x| m.max(x.abs()));
    assert!(top(0) == 0.0 && top(1) == 0.0 && top(2) > 0.01 && top(3) > 0.01, "the chosen input goes to the chosen outputs");
    // another block for it is for it alone
    let usual = b.r().settings.frames;
    b.r().choose_frames(256);
    b.silent(0.3);
    assert_eq!((b.r().block(), b.r().frames(), b.r().settings.frames), (256, Some(256), usual));
    // it comes back with fewer inputs than it had
    { let mut w = b.world.world(); let d = w.devices.iter_mut().find(|d| d.device.whole).unwrap(); d.device.inputs.pop(); }
    b.r().open();
    assert_eq!(b.r().silence, Some(Silence::NoChannel(2)));
    b.r().choose_channel(5);
    b.r().open();
    assert_eq!(b.r().silence, Some(Silence::NoChannel(6)));
}

#[test]
fn a_refused_microphone_doesnt_stop_a_driver() {
    let mut b = Bench::new("past", with_a_driver());
    b.world.world().allowed = Allowed::No;
    b.r().choose(Some("box in".into()), Some("box out".into()));
    assert_eq!(b.r().silence, Some(Silence::Refused));
    b.r().choose(Some("driver".into()), Some("driver".into()));
    assert!(b.r().can_sound());
}

#[test]
fn a_driver_that_cant_isnt_loaded_again_and_again() {
    let mut b = Bench::new("stubborn", with_a_driver());
    b.world.world().fails = Some("no lamp");
    b.r().settings.started = true;
    b.r().choose(Some("driver".into()), Some("driver".into()));
    let first = b.world.world().opens;
    // every try stirs the devices up, which the next look sees at once
    let passes = |b: &mut Bench| {
        b.r().looked -= Duration::from_secs(2);
        b.r().tick();
        b.r().tried -= Duration::from_secs(60);
        b.r().tick();
    };
    for _ in 0..10 { passes(&mut b) }
    assert_eq!(b.world.world().opens, first + 1, "once more by itself");
    assert!(!b.r().tries());
    // something is plugged in
    b.world.world().devices.push(Nature::new("Other", 1, 1, 48000.0));
    for _ in 0..10 { passes(&mut b) }
    assert_eq!(b.world.world().opens, first + 2);
    b.world.world().fails = None;
    b.r().try_again();
    assert!(b.world.runs() && b.r().can_sound());
    // another device is tried for as long as it takes
    b.r().choose(Some("box in".into()), Some("box out".into()));
    b.world.world().fails = Some("busy");
    b.r().open();
    let before = b.world.world().opens;
    for _ in 0..4 { passes(&mut b) }
    assert!(b.world.world().opens >= before + 4);
}

#[test]
fn a_driver_that_took_the_program_down_waits_for_the_player() {
    let mut b = Bench::new("wary", with_a_driver());
    b.r().choose(Some("driver".into()), Some("driver".into()));
    b.r().settings.started = true;
    assert_eq!(b.r().settings.loading.as_deref(), Some("driver"), "it may still fall over");
    b.later();
    assert_eq!(b.r().settings.loading, None);
    b.r().open();
    b.begin();
    assert!(b.world.runs(), "after a good end it is opened");
    // as the file is while a driver is loaded
    b.rig = None;
    let store = Store::new(b.dir.clone());
    let mut s = store.settings().0;
    s.loading = Some("driver".into());
    store.keep_settings(&s).unwrap();
    let n = b.world.world().opens;
    b.begin();
    assert!(!b.world.runs() && matches!(&b.r().silence, Some(Silence::Trouble(t)) if t.contains("loaded Driver")), "{:?}", b.r().silence);
    for _ in 0..3 { b.later(); }
    // nor at the start after that, if the player has done nothing
    b.begin();
    b.later();
    assert_eq!(b.world.world().opens, n);
    b.r().try_again();
    assert!(b.world.runs());
}

#[test]
fn a_device_that_stops_as_soon_as_it_starts_is_not_opened_again_and_again() {
    let mut b = Bench::playing("stops");
    for _ in 0..3 {
        assert!(b.world.runs());
        b.world.set_rate("Box", 48000.0);
        b.r().tick();
    }
    assert!(!b.world.runs() && matches!(&b.r().silence, Some(Silence::Trouble(e)) if e.contains("as soon as it starts")), "{:?}", b.r().silence);
    b.r().tick();
    assert!(!b.world.runs(), "it waits");
    let since = Instant::now();
    while !b.world.runs() && since.elapsed() < Duration::from_secs(20) { b.r().tick(); std::thread::sleep(Duration::from_millis(20)); }
    assert!(b.world.runs() && b.r().silence.is_none() && since.elapsed() > Duration::from_secs(2), "it comes back by itself");
}

#[test]
fn two_devices_that_arent_kept_in_step_play_and_it_is_said_once() {
    let mut b = Bench::new("apart", vec![Nature::new("Box", 2, 2, 48000.0), Nature::new("Phones", 0, 2, 48000.0)]);
    b.world.world().apart = true;
    b.r().choose(Some(BOX.into()), Some(BOX.into()));
    assert!(b.world.runs() && b.r().news.is_empty(), "one device is always in step with itself");
    b.r().choose(Some(BOX.into()), Some("phones".into()));
    assert!(b.world.runs());
    assert_eq!(std::mem::take(&mut b.r().news), [APART]);
    b.r().reopen();
    assert!(b.world.runs() && b.r().news.is_empty());
}
