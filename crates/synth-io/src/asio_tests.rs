//! With a driver that doesn't exist: an object like a real one, which hands the blocks over when a test says so.

use super::*;
use std::sync::MutexGuard;

/// One test at a time, as there is one driver at a time.
static TURN: Mutex<()> = Mutex::new(());
fn alone() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the driver is like, and what has been done with it.
#[derive(Clone)]
struct Plan {
    init: i32,
    channels: [i32; 2],
    rate: f64,
    /// Least, most, best, step.
    sizes: [i32; 4],
    /// The only block that it really takes, if that isn't what it says.
    only: Option<i32>,
    kind: i32,
    ready: i32,
    start: i32,
    /// How long it takes to stop.
    slow: Duration,
    /// How long its window stays open.
    window: Duration,
    /// It likes best what it was last given.
    follows: bool,
}
const PLAN: Plan = Plan { init: 1, channels: [2, 4], rate: 48000.0, sizes: [32, 1024, 128, 32], only: None, kind: 18, ready: 0, start: 0, slow: Duration::ZERO, window: Duration::ZERO, follows: false };

struct Made {
    plan: Plan,
    size: usize,
    /// For each channel, inputs first, both halves.
    buffers: Vec<[Vec<u8>; 2]>,
    callbacks: Option<&'static Callbacks>,
    did: Vec<&'static str>,
}
static MADE: Mutex<Option<Made>> = Mutex::new(None);

fn made<T>(f: impl FnOnce(&mut Made) -> T) -> T {
    f(MADE.lock().unwrap_or_else(|e| e.into_inner()).as_mut().unwrap())
}
fn did(what: &'static str) {
    made(|m| m.did.push(what))
}

unsafe extern "system" fn query(_: Object, _: *const c_void, _: *mut Object) -> i32 { -1 }
unsafe extern "system" fn add_ref(_: Object) -> u32 { 2 }
unsafe extern "system" fn release(_: Object) -> u32 { did("release"); 0 }
unsafe extern "system" fn init(_: Object, _: *mut c_void) -> i32 { did("init"); made(|m| m.plan.init) }
unsafe extern "system" fn name(_: Object, _: *mut c_char) {}
unsafe extern "system" fn version(_: Object) -> i32 { 1 }
unsafe extern "system" fn error(_: Object, t: *mut c_char) { unsafe { t.cast::<u8>().copy_from_nonoverlapping(b"no lamp\0".as_ptr(), 8) } }
unsafe extern "system" fn start(_: Object) -> i32 { did("start"); made(|m| m.plan.start) }
unsafe extern "system" fn stop(_: Object) -> i32 {
    did("stop");
    std::thread::sleep(made(|m| m.plan.slow));
    0
}
unsafe extern "system" fn channels(_: Object, i: *mut i32, o: *mut i32) -> i32 { unsafe { [*i, *o] = made(|m| m.plan.channels) }; 0 }
unsafe extern "system" fn latencies(_: Object, i: *mut i32, o: *mut i32) -> i32 {
    let n = made(|m| m.size as i32);
    unsafe { (*i, *o) = (n + 30, n + 50) };
    0
}
unsafe extern "system" fn sizes(_: Object, a: *mut i32, b: *mut i32, c: *mut i32, d: *mut i32) -> i32 { unsafe { [*a, *b, *c, *d] = made(|m| m.plan.sizes) }; 0 }
unsafe extern "system" fn can_rate(_: Object, _: f64) -> i32 { 0 }
unsafe extern "system" fn rate(_: Object, r: *mut f64) -> i32 { unsafe { *r = made(|m| m.plan.rate) }; 0 }
unsafe extern "system" fn set_rate(_: Object, r: f64) -> i32 { made(|m| m.plan.rate = r); 0 }
unsafe extern "system" fn clocks(_: Object, _: *mut c_void, _: *mut i32) -> i32 { -1000 }
unsafe extern "system" fn set_clock(_: Object, _: i32) -> i32 { -1000 }
unsafe extern "system" fn position(_: Object, _: *mut c_void, _: *mut c_void) -> i32 { -1000 }
unsafe extern "system" fn channel(_: Object, c: *mut ChannelInfo) -> i32 {
    let c = unsafe { &mut *c };
    c.kind = made(|m| m.plan.kind);
    let t = format!("{} {}", if c.is_input == 1 { "In" } else { "Out" }, c.channel + 1);
    c.name[..t.len()].copy_from_slice(t.as_bytes());
    0
}
unsafe extern "system" fn create(_: Object, infos: *mut BufferInfo, n: i32, size: i32, callbacks: *const Callbacks) -> i32 {
    did("create");
    made(|m| {
        if m.plan.only.is_some_and(|o| o != size) { return -997 }
        let bytes = kind(m.plan.kind).unwrap().bytes() * size as usize;
        m.size = size as usize;
        if m.plan.follows { m.plan.sizes[2] = size }
        // what was there before is noise
        m.buffers = (0..n).map(|_| [vec![0x55; bytes], vec![0x55; bytes]]).collect();
        m.callbacks = Some(unsafe { &*callbacks });
        for (k, b) in m.buffers.iter_mut().enumerate() {
            let i = unsafe { &mut *infos.add(k) };
            i.buffers = [b[0].as_mut_ptr(), b[1].as_mut_ptr()];
        }
        0
    })
}
unsafe extern "system" fn dispose(_: Object) -> i32 { did("dispose"); made(|m| m.callbacks = None); 0 }
unsafe extern "system" fn panel(_: Object) -> i32 {
    did("panel");
    std::thread::sleep(made(|m| m.plan.window));
    0
}
unsafe extern "system" fn future(_: Object, _: i32, _: *mut c_void) -> i32 { -1000 }
unsafe extern "system" fn ready(_: Object) -> i32 { did("ready"); made(|m| m.plan.ready) }

static CALLS: Calls = Calls {
    query, add_ref, release, init, name, version, error, start, stop, channels, latencies, sizes, can_rate, rate, set_rate, clocks, set_clock, position, channel, create, dispose, panel, future, ready,
};
struct Address(#[allow(dead_code)] *const Calls);
// Safety: it never changes
unsafe impl Sync for Address {}
static OBJECT: Address = Address(&CALLS);

fn open_with(plan: Plan, frames: u32, call: Call) -> Result<(Box<dyn Stream>, About), String> {
    open_again(plan, None, frames, call)
}
fn open_again(plan: Plan, before: Option<&About>, frames: u32, call: Call) -> Result<(Box<dyn Stream>, About), String> {
    *MADE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Made { plan, size: 0, buffers: Vec::new(), callbacks: None, did: Vec::new() });
    // Safety: it is made like a driver
    open(|| Ok(unsafe { Driver::new((&raw const OBJECT).cast_mut().cast()) }), before, frames, call)
}
fn silent() -> Call {
    Box::new(|_, _, _| ())
}
/// What the calls amount to: the first input goes to every output, each louder than the one before.
fn louder() -> Call {
    Box::new(|ins, outs, n| for k in 0..n {
        let x = ins[0].samples[k * ins[0].channels];
        for c in 0..outs[0].channels { outs[0].samples[k * outs[0].channels + c] = x * (c + 1) as f32 / 8.0 }
    })
}
/// A block as the driver's own thread brings it. Its lock isn't held meanwhile, for the call comes back to it.
fn block(which: i32) {
    let c = made(|m| m.callbacks).expect("it has buffers");
    (c.switch)(which, 1);
}
fn done() -> Vec<&'static str> {
    made(|m| m.did.clone())
}
fn error_of(r: Result<(Box<dyn Stream>, About), String>) -> String {
    match r { Ok(_) => panic!("it opened"), Err(e) => e }
}

#[test]
fn the_structures_are_as_long_as_the_drivers_take_them() {
    assert_eq!(size_of::<ChannelInfo>(), 52);
    assert_eq!((size_of::<BufferInfo>(), std::mem::offset_of!(BufferInfo, buffers)), (24, 8));
    assert_eq!((size_of::<Callbacks>(), size_of::<Calls>()), (4 * 8, 24 * 8));
    assert_eq!(std::mem::offset_of!(Calls, create), 19 * 8);
}

#[test]
fn the_block_is_one_that_the_driver_has() {
    for ((want, least, most, best, step), got) in [
        ((64, 32, 1024, 256, 32), 64), ((70, 32, 1024, 256, 32), 64), ((90, 32, 1024, 256, 32), 96), ((16, 32, 1024, 256, 32), 32), ((4096, 32, 1000, 256, 32), 992),
        ((64, 64, 2048, 512, -1), 64), ((48, 64, 2048, 512, -1), 64), ((300, 48, 2048, 512, -1), 256), ((64, 100, 120, 110, -1), 110),
        ((64, 256, 256, 256, 0), 256), ((64, 32, 512, 256, 0), 256), ((64, 0, 0, 480, 0), 480), ((64, 0, 0, 0, 0), 0), ((64, 1, 8192, 448, 1), 64),
    ] { assert_eq!(nearest(want, least, most, best, step), got, "{want} of {least} to {most}, step {step}") }
}

#[test]
fn a_block_goes_through_in_every_kind() {
    let _alone = alone();
    for number in [16, 17, 18, 19, 20, 24, 25, 26, 27] {
        let (mut s, about) = open_with(Plan { kind: number, ..PLAN }, 64, louder()).unwrap();
        assert_eq!((about.rate, about.frames, about.inputs.len(), about.outputs.len()), (48000.0, 64, 2, 4));
        assert_eq!((about.inputs[1].as_str(), about.outputs[3].as_str()), ("In 2", "Out 4"));
        assert_eq!(s.delay(), Delay { input: 30, output: 50, blocks: 128 });
        s.start().unwrap();
        let k = kind(number).unwrap();
        assert!(made(|m| m.buffers[2..].iter().flatten().flatten().all(|b| *b == 0)), "nothing is heard before the first block");
        for which in [0, 1] {
            let wave = |n: usize| (n as f32 * 0.1 + which as f32).sin() * 0.9;
            made(|m| for (n, b) in m.buffers[0][which].chunks_mut(k.bytes()).enumerate() { unsafe { k.put(b.as_mut_ptr(), wave(n)) } });
            block(which as i32);
            made(|m| for c in 0..4 {
                for (n, b) in m.buffers[2 + c][which].chunks(k.bytes()).enumerate() {
                    let (x, want) = (unsafe { k.get(b.as_ptr()) }, wave(n) * (c + 1) as f32 / 8.0);
                    assert!((x - want).abs() < 1e-4, "kind {number}, half {which}, output {c}, sample {n}: {x} instead of {want}");
                }
            });
        }
        // a half that there isn't
        block(2);
        block(-1);
        drop(s);
        assert_eq!(done(), ["init", "create", "ready", "start", "ready", "ready", "stop", "dispose", "release"]);
    }
}

#[test]
fn a_driver_that_needs_no_word_gets_none() {
    let _alone = alone();
    let (mut s, _) = open_with(Plan { ready: -1000, ..PLAN }, 64, silent()).unwrap();
    s.start().unwrap();
    block(0);
    drop(s);
    assert_eq!(done().iter().filter(|d| **d == "ready").count(), 1, "only the question");
}

#[test]
fn what_it_says_while_it_runs_is_heard() {
    let _alone = alone();
    let (mut s, _) = open_with(PLAN, 64, silent()).unwrap();
    s.start().unwrap();
    let c = made(|m| m.callbacks).unwrap();
    let say = |what| (c.message)(what, 0, std::ptr::null_mut(), std::ptr::null_mut());
    assert_eq!((say(ENGINE_VERSION), (c.message)(SUPPORTED, RESET, std::ptr::null_mut(), std::ptr::null_mut()), (c.message)(SUPPORTED, 7, std::ptr::null_mut(), std::ptr::null_mut())), (2, 1, 0));
    let late = s.late();
    say(OVERLOAD);
    assert_eq!(s.late(), late + 1);
    (c.rate)(48000.0);
    assert!(!s.lost(), "the rate that it has is no news");
    (c.rate)(44100.0);
    assert!(s.lost());
    drop(s);
    for what in [RESET, NEW_SIZE] {
        let (s, _) = open_with(PLAN, 64, silent()).unwrap();
        assert!(!s.lost(), "the last one's trouble is gone");
        assert_eq!(say(what), (what == RESET) as i32);
        assert!(s.lost());
    }
}

#[test]
fn what_goes_wrong_is_said_and_undone() {
    let _alone = alone();
    let e = error_of(open_with(Plan { init: 0, ..PLAN }, 64, silent()));
    assert!(e.contains("no lamp"), "{e}");
    assert_eq!(done(), ["init", "release"]);
    assert!(error_of(open_with(Plan { channels: [0, 2], ..PLAN }, 64, silent())).contains("0 inputs"));
    assert!(error_of(open_with(Plan { kind: 32, ..PLAN }, 64, silent())).contains("kind 32"));
    assert!(error_of(open_with(Plan { only: Some(7), ..PLAN }, 64, silent())).contains("its buffers"));
    assert_eq!(done(), ["init", "create", "create", "release"], "no buffers to give back");
    assert!(error_of(open(|| Err("not there".into()), None, 64, silent())).contains("not there"));
    let (mut s, _) = open_with(Plan { start: -999, ..PLAN }, 64, silent()).unwrap();
    assert!(s.start().unwrap_err().contains("fails"));
    drop(s);
    assert_eq!(done(), ["init", "create", "ready", "start", "dispose", "release"]);
}

#[test]
fn a_driver_that_insists_gets_its_own_block() {
    let _alone = alone();
    let (s, about) = open_with(Plan { only: Some(128), ..PLAN }, 64, silent()).unwrap();
    assert_eq!((about.frames, s.frames()), (128, 128));
}

#[test]
fn a_driver_without_a_rate_gets_one() {
    let _alone = alone();
    let (s, _) = open_with(Plan { rate: 0.0, ..PLAN }, 64, silent()).unwrap();
    assert_eq!(s.rate(), 48000.0);
}

#[test]
fn there_is_one_at_a_time() {
    let _alone = alone();
    let (s, _) = open_with(PLAN, 64, silent()).unwrap();
    assert!(error_of(open(|| unreachable!(), None, 64, silent())).contains("hasn't let go"));
    drop(s);
    assert!(open_with(PLAN, 64, silent()).is_ok());
}

#[test]
fn its_window_opens_and_the_sound_goes_on() {
    let _alone = alone();
    let (mut s, _) = open_with(PLAN, 64, silent()).unwrap();
    s.start().unwrap();
    assert!(s.has_panel());
    s.show_panel();
    let since = Instant::now();
    while !done().contains(&"panel") { assert!(since.elapsed() < Duration::from_secs(5)); std::thread::sleep(Duration::from_millis(1)) }
    assert!(!s.lost());
}

#[test]
fn a_driver_that_hangs_doesnt_keep_the_window_or_call_the_board() {
    let _alone = alone();
    let calls = Arc::new(AtomicU32::new(0));
    let c = calls.clone();
    let (mut s, _) = open_with(Plan { slow: ENDS + Duration::from_secs(1), ..PLAN }, 64, Box::new(move |_, _, _| { c.fetch_add(1, Relaxed); })).unwrap();
    s.start().unwrap();
    block(0);
    assert_eq!(calls.load(Relaxed), 1);
    let since = Instant::now();
    drop(s);
    assert!(since.elapsed() < ENDS + Duration::from_millis(800));
    block(1);
    assert_eq!(calls.load(Relaxed), 1, "the board is another's now");
    assert!(error_of(open(|| unreachable!(), None, 64, silent())).contains("hasn't let go"));
    let since = Instant::now();
    while NOW.taken.load(Acquire) { assert!(since.elapsed() < Duration::from_secs(5), "it lets go in the end"); std::thread::sleep(Duration::from_millis(5)) }
}

#[test]
fn a_board_that_panics_is_lost_and_silent() {
    let _alone = alone();
    let (mut s, _) = open_with(PLAN, 64, Box::new(|_, _, _| panic!("on purpose"))).unwrap();
    s.start().unwrap();
    block(0);
    assert!(s.lost());
    assert!(made(|m| m.buffers[2..].iter().flatten().flatten().all(|b| *b == 0)));
}

fn say(what: i32) -> i32 {
    message(what, 0, std::ptr::null_mut(), std::ptr::null_mut())
}

#[test]
fn a_block_chosen_in_the_drivers_window_counts() {
    let _alone = alone();
    *STARTED.lock().unwrap() = None;
    let (s, first) = open_with(PLAN, 64, silent()).unwrap();
    assert_eq!(s.frames(), 64);
    // without having asked for a new start
    drop(s);
    let (s, _) = open_again(Plan { sizes: [32, 1024, 256, 32], ..PLAN }, Some(&first), 64, silent()).unwrap();
    assert_eq!(s.frames(), 64);
    drop(s);
    let (s, last) = open_with(PLAN, 64, silent()).unwrap();
    say(RESET);
    drop(s);
    // the first try comes too early
    assert!(open_again(Plan { init: 0, ..PLAN }, Some(&last), 64, silent()).is_err());
    let (s, now) = open_again(Plan { sizes: [32, 1024, 256, 32], ..PLAN }, Some(&last), 64, silent()).unwrap();
    assert_eq!(s.frames(), 256);
    // another driver's request is none of this one's
    say(RESET);
    drop(s);
    let (s, _) = open_again(PLAN, Some(&first), 64, silent()).unwrap();
    assert_eq!(s.frames(), 64);
    drop(s);
    let (s, now) = open_again(Plan { sizes: [32, 1024, 256, 32], ..PLAN }, Some(&now), 64, silent()).unwrap();
    // something else has changed: the player's own choice stays
    say(RESET);
    drop(s);
    let (s, _) = open_again(Plan { sizes: [32, 1024, 256, 32], ..PLAN }, Some(&now), 64, silent()).unwrap();
    assert_eq!(s.frames(), 64);
}

#[test]
fn a_driver_that_objects_at_once_gets_the_block_that_it_likes() {
    let _alone = alone();
    let (mut s, first) = open_with(PLAN, 64, silent()).unwrap();
    s.start().unwrap();
    say(RESET);
    assert!(s.lost());
    drop(s);
    let (s, _) = open_again(PLAN, Some(&first), 64, silent()).unwrap();
    assert_eq!(s.frames(), 128);
}

#[test]
fn while_its_window_is_open_it_isnt_opened_again() {
    let _alone = alone();
    let (mut s, _) = open_with(Plan { window: Duration::from_millis(300), ..PLAN }, 64, silent()).unwrap();
    s.start().unwrap();
    s.show_panel();
    while !done().contains(&"panel") { std::thread::sleep(Duration::from_millis(1)) }
    say(RESET);
    assert!(!s.lost(), "it couldn't come back yet");
    block(0);
    std::thread::sleep(Duration::from_millis(500));
    assert!(s.lost());
}

#[test]
fn blocks_may_come_from_another_thread_until_the_last_moment() {
    let _alone = alone();
    let calls = Arc::new(AtomicU32::new(0));
    for _ in 0..50 {
        let c = calls.clone();
        let (mut s, _) = open_with(PLAN, 64, Box::new(move |_, _, _| { c.fetch_add(1, Relaxed); })).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        s.start().unwrap();
        let t = { let stop = stop.clone(); std::thread::spawn(move || while !stop.load(Relaxed) { switched(0, 1); switched(1, 1) }) };
        std::thread::sleep(Duration::from_millis(1));
        drop(s);
        let n = calls.load(Relaxed);
        std::thread::sleep(Duration::from_millis(1));
        assert_eq!(calls.load(Relaxed), n, "no call after the end");
        stop.store(true, Relaxed);
        t.join().unwrap();
    }
    assert!(calls.load(Relaxed) > 50);
}

#[test]
fn only_a_board_that_takes_too_long_is_late() {
    let _alone = alone();
    let slow = Arc::new(AtomicBool::new(false));
    let w = slow.clone();
    let (mut s, _) = open_with(PLAN, 1024, Box::new(move |_, _, _| if w.load(Relaxed) { std::thread::sleep(Duration::from_millis(40)) })).unwrap();
    s.start().unwrap();
    block(0);
    std::thread::sleep(Duration::from_millis(60));
    block(1);
    assert_eq!(s.late(), 0, "the driver may bring them as it likes");
    slow.store(true, Relaxed);
    block(0);
    assert_eq!(s.late(), 1);
}

#[test]
fn a_driver_that_likes_what_it_was_given_can_still_say_otherwise() {
    let _alone = alone();
    *STARTED.lock().unwrap() = None;
    let plan = Plan { follows: true, sizes: [32, 1024, 64, 32], ..PLAN };
    let (s, first) = open_with(plan.clone(), 128, silent()).unwrap();
    // the player goes back to 64 in its window
    say(RESET);
    drop(s);
    let (s, _) = open_again(plan, Some(&first), 128, silent()).unwrap();
    assert_eq!(s.frames(), 64);
}
