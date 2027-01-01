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
    let tone = sine(440.0, 0.25);
    assert_eq!(peak(&b.play(0.5, tone)), 0.0);
    b.r().sound(true);
    let x = b.play(0.5, tone);
    let steady = peak(&x[12000..]);
    // the trim of the interface that is taken for granted, and the quiet start
    let want = db(0.25) + Level::default().trim() + QUIET;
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
                let most = jump(&before).max(jump(&after));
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
    let ids: Vec<u32> = pedals::ALL.iter().map(|k| b.add(k.id)).collect();
    b.silent(0.3);
    for id in ids { b.r().step_on(id) }
    b.play(0.5, tone);
    let at = b.at;
    let x = b.play(0.5, tone);
    for (k, x) in x.iter().enumerate() {
        let want = tone((at + k) as f32 / 48000.0);
        assert!((x[0] - want).abs() < 2e-4 && x[0] == x[1], "sample {k}: {x:?} instead of {want}");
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
        assert!(x.iter().flatten().all(|x| x.is_finite()) && peak(&x) <= 1.01 * peak(&before));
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
        for _ in 0..40 { heard.extend(b.play(0.1, |t| 0.02 * strum_f(t))); }
        let on = heard.iter().rposition(|x| x[0] != 0.0).unwrap() as f32 / 48000.0;
        println!("gain {gain}, {late} samples: silent after {on:.2} s, peak {:.2}", peak(&heard));
        assert_eq!(b.r().silence, Some(Silence::Howled));
        assert!(on < 3.0);
        assert_eq!(peak(&b.play(1.0, strum_f)), 0.0, "until the player turns it on");
        // without the loop it then goes on
        b.world.world().devices[0].loops = None;
        b.r().sound(true);
        assert!(peak(&b.play(1.0, strum_f)) > 0.01);
        b.play(3.0, strum_f);
        assert_eq!(b.r().silence, None);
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

// --- devices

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
fn playing_hard_sets_the_level() {
    let mut b = Bench::playing("measure");
    b.r().measuring = Some((None, 0.0));
    // quiet before: it waits
    b.silent(0.5);
    assert_eq!(b.r().guitar(), 0.0);
    b.play(2.0, sine(110.0, 0.05));
    assert!((b.r().guitar() - 0.05).abs() < 1e-3);
    if let Some((Some(since), _)) = &mut b.r().measuring { *since -= Duration::from_secs(6) } else { panic!("it began") }
    b.r().guitar();
    assert_eq!(b.r().measuring, None);
    let want = 20.0 * (levels::HARD / 0.05).log10();
    assert!((b.r().level().trim() - want).abs() < 0.1);
    assert!((peak(&b.play(0.5, sine(110.0, 0.05))[12000..]) - levels::HARD).abs() < 0.01);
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

// --- feet

#[test]
fn a_midi_switch_steps_on_its_pedal_and_a_treadle_moves_the_wah() {
    let mut b = Bench::playing("midi");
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
