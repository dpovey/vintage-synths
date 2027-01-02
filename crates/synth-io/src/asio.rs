//! ASIO behind `Stream`, for interfaces whose maker gives a driver of that kind: input and output come together in one call, by one clock, past Windows' own
//! sound system. Such a driver is a COM object that is loaded into this program. Its interface is described here in our own words: what each call is and what
//! the structures hold is from NAudio (THIRD-PARTY.txt), and nothing of Steinberg's kit is used. ASIO is a trademark of Steinberg Media Technologies GmbH.
//!
//! A driver's calls carry nothing by which to tell whose they are, so there is one at a time, and what its calls need is in `NOW` and `ENGINE`. It lives on a
//! thread of its own, which also passes on the messages for its windows. This is for 64-bit programs: in 32 bits these calls are made another way.

use crate::{Call, Delay, Stream, Strip, StripMut};
use crate::number::Kind;
use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*};
use std::sync::{Arc, Mutex, TryLockError, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Channels that are opened at most, each way: as many as the pedalboard shows.
const MOST: usize = 64;
/// How long a driver may take to load and open, and to end.
const OPENS: Duration = Duration::from_secs(10);
const ENDS: Duration = Duration::from_secs(2);
/// A driver that asks for a new start this soon doesn't want the block that it got.
const SOON: Duration = Duration::from_secs(2);

// --- what a driver looks like

type Object = *mut c_void;

/// The calls in their order. Most give 0 if all is well.
#[repr(C)]
pub struct Calls {
    query: unsafe extern "system" fn(Object, *const c_void, *mut Object) -> i32,
    add_ref: unsafe extern "system" fn(Object) -> u32,
    release: unsafe extern "system" fn(Object) -> u32,
    /// With a window, for what it shows. Gives 1 if all is well.
    init: unsafe extern "system" fn(Object, *mut c_void) -> i32,
    name: unsafe extern "system" fn(Object, *mut c_char),
    version: unsafe extern "system" fn(Object) -> i32,
    error: unsafe extern "system" fn(Object, *mut c_char),
    start: unsafe extern "system" fn(Object) -> i32,
    stop: unsafe extern "system" fn(Object) -> i32,
    channels: unsafe extern "system" fn(Object, *mut i32, *mut i32) -> i32,
    latencies: unsafe extern "system" fn(Object, *mut i32, *mut i32) -> i32,
    /// The least, the most, the one it likes best, and the step.
    sizes: unsafe extern "system" fn(Object, *mut i32, *mut i32, *mut i32, *mut i32) -> i32,
    can_rate: unsafe extern "system" fn(Object, f64) -> i32,
    rate: unsafe extern "system" fn(Object, *mut f64) -> i32,
    set_rate: unsafe extern "system" fn(Object, f64) -> i32,
    clocks: unsafe extern "system" fn(Object, *mut c_void, *mut i32) -> i32,
    set_clock: unsafe extern "system" fn(Object, i32) -> i32,
    position: unsafe extern "system" fn(Object, *mut c_void, *mut c_void) -> i32,
    channel: unsafe extern "system" fn(Object, *mut ChannelInfo) -> i32,
    create: unsafe extern "system" fn(Object, *mut BufferInfo, i32, i32, *const Callbacks) -> i32,
    dispose: unsafe extern "system" fn(Object) -> i32,
    panel: unsafe extern "system" fn(Object) -> i32,
    future: unsafe extern "system" fn(Object, i32, *mut c_void) -> i32,
    ready: unsafe extern "system" fn(Object) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ChannelInfo {
    channel: i32,
    is_input: i32,
    is_active: i32,
    group: i32,
    kind: i32,
    name: [u8; 32],
}

/// One channel's two buffers, which take turns.
#[repr(C)]
#[derive(Clone, Copy)]
struct BufferInfo {
    is_input: i32,
    channel: i32,
    buffers: [*mut u8; 2],
}

#[repr(C)]
struct Callbacks {
    switch: extern "system" fn(i32, i32),
    rate: extern "system" fn(f64),
    message: extern "system" fn(i32, i32, *mut c_void, *mut f64) -> i32,
    switch_time: extern "system" fn(*mut c_void, i32, i32) -> *mut c_void,
}

static CALLBACKS: Callbacks = Callbacks { switch: switched, rate: rate_changed, message, switch_time: switched_at };

const SUPPORTED: i32 = 1;
const ENGINE_VERSION: i32 = 2;
const RESET: i32 = 3;
const NEW_SIZE: i32 = 4;
const RESYNC: i32 = 5;
const LATENCIES: i32 = 6;
const OVERLOAD: i32 = 15;

/// None for what no interface on a PC sends: the high byte first, or single bits.
fn kind(number: i32) -> Option<Kind> {
    Some(match number {
        16 => Kind::I16, 17 => Kind::I24, 18 => Kind::I32, 19 => Kind::F32, 20 => Kind::F64,
        24 => Kind::Low(16), 25 => Kind::Low(18), 26 => Kind::Low(20), 27 => Kind::Low(24),
        _ => return None,
    })
}

fn text(t: &[u8]) -> String {
    let n = t.iter().position(|c| *c == 0).unwrap_or(t.len());
    String::from_utf8_lossy(&t[..n]).trim().into()
}

/// The block nearest to `want` that the driver has. A step of -1 stands for powers of two, and 0 for no choice.
fn nearest(want: i32, least: i32, most: i32, best: i32, step: i32) -> i32 {
    let usual = if best > 0 { best } else { most };
    if least <= 0 || most < least || step == 0 { return usual }
    if step < 0 {
        let all = (0..31).map(|k| 1_i32 << k).filter(|n| (least..=most).contains(n));
        return all.min_by_key(|n| (n - want).abs()).unwrap_or(usual);
    }
    let last = (most - least) / step;
    least + step * (((want - least).max(0) as f64 / step as f64).round() as i32).min(last)
}

/// Some calls have another number for success.
fn fine(e: i32) -> bool {
    e == 0 || e == 0x3f48_47a0
}

/// A driver that is loaded. Used and dropped on the thread that loaded it, but for `ready`, which its own calls make.
pub struct Driver(Object);

impl Driver {
    /// Safety: the object is a driver with these calls, and this has the one reference to it.
    pub unsafe fn new(p: *mut c_void) -> Self {
        Self(p)
    }
    /// They are part of the driver's file, which stays loaded.
    fn calls(&self) -> &'static Calls {
        // Safety: an object begins with the address of its calls
        unsafe { &**self.0.cast::<*const Calls>() }
    }
    fn says(&self) -> String {
        let mut t = [0_u8; 512];
        unsafe { (self.calls().error)(self.0, t.as_mut_ptr().cast()) };
        text(&t)
    }
    /// `what` went wrong, and why.
    fn wrong(&self, what: &str, e: i32) -> String {
        let why = match e {
            -1000 => "the interface isn't there".into(),
            -999 => "the interface fails".into(),
            -997 => "it can't do that now".into(),
            -995 => "it has no clock".into(),
            -994 => "no memory".into(),
            e => format!("error {e}"),
        };
        match self.says() { s if s.is_empty() => format!("{what}: {why}"), s => format!("{what}: {why} ({s})") }
    }
    fn check(&self, what: &str, e: i32) -> Result<(), String> {
        if fine(e) { Ok(()) } else { Err(self.wrong(what, e)) }
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        unsafe { (self.calls().release)(self.0) };
    }
}

// --- what its calls need

/// What the driver says while it runs. Reset for each.
struct Now {
    /// A driver is loaded, or hasn't let go.
    taken: AtomicBool,
    lost: AtomicBool,
    late: AtomicU32,
    /// Its delays are to be read again.
    moved: AtomicBool,
    rate: AtomicU64,
    /// It has asked for a new start, for another block or whatever else changed. Which one that was is kept for the next.
    reset: AtomicU32,
    /// Which this is, counted from 1.
    run: AtomicU32,
}
static NOW: Now = Now { taken: AtomicBool::new(false), lost: AtomicBool::new(false), late: AtomicU32::new(0), moved: AtomicBool::new(false), rate: AtomicU64::new(0), reset: AtomicU32::new(0), run: AtomicU32::new(0) };
/// When the last one was started.
static STARTED: Mutex<Option<Instant>> = Mutex::new(None);
static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);

struct Channel {
    buffers: [*mut u8; 2],
    kind: Kind,
}

/// What a block goes through: the driver's buffers, a channel each, and the board's strips.
struct Engine {
    call: Call,
    /// The stream is being dropped: the board isn't to be called any more, whatever the driver does.
    closed: Arc<AtomicBool>,
    ins: Vec<Channel>,
    outs: Vec<Channel>,
    heard: Vec<f32>,
    given: Vec<f32>,
    frames: usize,
    block: Duration,
    /// The driver, if it wants to be told that the output is filled.
    ready: Option<Object>,
}
// Safety: the buffers are the driver's, and are there until `Loaded` has taken this away; `ready` is a call for this thread
unsafe impl Send for Engine {}

impl Engine {
    fn turn(&mut self, which: usize) {
        // some drivers bring several blocks at once and none for a while, so only what the board takes can say that it is late
        let since = Instant::now();
        let (i, o) = (self.ins.len(), self.outs.len());
        // Safety: each buffer has `frames` numbers of its kind, and this half of them is ours until the next call
        unsafe {
            for (c, ch) in self.ins.iter().enumerate() {
                let (p, step) = (ch.buffers[which], ch.kind.bytes());
                for (k, x) in self.heard.iter_mut().skip(c).step_by(i).enumerate() { *x = ch.kind.get(p.add(k * step)) }
            }
            (self.call)(&[Strip { samples: &self.heard, channels: i }], &mut [StripMut { samples: &mut self.given, channels: o }], self.frames);
            for (c, ch) in self.outs.iter().enumerate() {
                let (p, step) = (ch.buffers[which], ch.kind.bytes());
                for (k, x) in self.given.iter().skip(c).step_by(o).enumerate() { ch.kind.put(p.add(k * step), *x) }
            }
        }
        if since.elapsed() > self.block { NOW.late.fetch_add(1, Relaxed); }
    }

    /// Nothing that the buffers happen to hold is to be heard.
    fn hush(&mut self) {
        for c in &self.outs {
            // Safety: as in `turn`; no call is made yet, or any more
            for b in c.buffers { unsafe { b.write_bytes(0, self.frames * c.kind.bytes()) } }
        }
    }
}

extern "system" fn switched(which: i32, _: i32) {
    // nobody else has it while blocks come, but for the moment when it is taken away
    let Ok(mut e) = ENGINE.try_lock() else { return };
    let (Some(engine), 0..=1) = (e.as_mut(), which) else { return };
    if engine.closed.load(Acquire) { return engine.hush() }
    let good = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.turn(which as usize))).is_ok();
    if !good {
        engine.hush();
        NOW.lost.store(true, Release);
    }
    let ready = engine.ready;
    // it may take its time, and then nobody is to wait for the lock
    drop(e);
    // Safety: the driver is in its own call, so it is still there
    if let Some(d) = ready { unsafe { ((**d.cast::<*const Calls>()).ready)(d) }; }
}
extern "system" fn switched_at(_: *mut c_void, which: i32, direct: i32) -> *mut c_void {
    switched(which, direct);
    std::ptr::null_mut()
}
extern "system" fn rate_changed(to: f64) {
    // some say at the start what it is already
    if to > 0.0 && (to - f64::from_bits(NOW.rate.load(Acquire))).abs() > 1.0 { NOW.lost.store(true, Release) }
}
extern "system" fn message(what: i32, value: i32, _: *mut c_void, _: *mut f64) -> i32 {
    match what {
        SUPPORTED => matches!(value, ENGINE_VERSION | RESET | RESYNC | LATENCIES | OVERLOAD) as i32,
        ENGINE_VERSION => 2,
        RESET => {
            NOW.reset.store(NOW.run.load(Acquire), Release);
            NOW.lost.store(true, Release);
            1
        }
        // not in the middle of everything: it is opened again, and then has the new size
        NEW_SIZE => {
            NOW.reset.store(NOW.run.load(Acquire), Release);
            NOW.lost.store(true, Release);
            0
        }
        RESYNC | OVERLOAD => {
            NOW.late.fetch_add(1, Relaxed);
            1
        }
        LATENCIES => {
            NOW.moved.store(true, Release);
            1
        }
        _ => 0,
    }
}

/// Takes the block's work away. No call of the board runs any more after that.
fn take_engine() -> Option<Engine> {
    match ENGINE.lock() { Ok(mut e) => e.take(), Err(e) => e.into_inner().take() }
}

// --- one stream

#[derive(Clone, Debug, PartialEq)]
pub struct About {
    pub rate: f64,
    pub frames: u32,
    /// What its channels are called.
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    /// The block that it liked best when it had its buffers, and which of all that were opened it was.
    best: u32,
    run: u32,
}

/// A driver with its buffers, not yet started. Lives on the driver's thread.
struct Loaded {
    driver: Driver,
    about: About,
    delay: Arc<[AtomicU32; 2]>,
    runs: bool,
}

/// What `open` is asked for.
struct Wish {
    frames: u32,
    call: Call,
    /// The same driver, as it was before it asked for a new start, and whether it did so at once.
    before: Option<(About, bool)>,
}

impl Loaded {
    fn new(driver: Driver, window: *mut c_void, wish: Wish, closed: Arc<AtomicBool>, delay: Arc<[AtomicU32; 2]>) -> Result<Self, String> {
        let (d, c) = (driver.0, driver.calls());
        unsafe {
            if (c.init)(d, window) != 1 {
                let why = driver.says();
                return Err(if why.is_empty() { "its driver doesn't start. Is the interface plugged in and switched on, and does no other program have it?".into() } else { format!("its driver doesn't start: {why}") });
            }
            let (mut i, mut o) = (0, 0);
            driver.check("its channels", (c.channels)(d, &mut i, &mut o))?;
            if i < 1 || o < 1 { return Err(format!("its driver has {} inputs and {} outputs now. Is the interface plugged in and switched on?", i.max(0), o.max(0))) }
            let mut rate = 0.0;
            let e = (c.rate)(d, &mut rate);
            if !fine(e) || rate < 1.0 {
                driver.check("its sample rate", (c.set_rate)(d, 48000.0))?;
                rate = 48000.0;
            }
            let (mut least, mut most, mut best, mut step) = (0, 0, 0, 0);
            driver.check("its block", (c.sizes)(d, &mut least, &mut most, &mut best, &mut step))?;

            let (i, o) = ((i as usize).min(MOST), (o as usize).min(MOST));
            let mut infos: Vec<BufferInfo> = (0..i + o).map(|n| BufferInfo { is_input: (n < i) as i32, channel: if n < i { n } else { n - i } as i32, buffers: [std::ptr::null_mut(); 2] }).collect();
            let (mut names, mut kinds) = (Vec::new(), Vec::new());
            for b in &infos {
                let mut about = ChannelInfo { channel: b.channel, is_input: b.is_input, is_active: 0, group: 0, kind: -1, name: [0; 32] };
                driver.check("its channels", (c.channel)(d, &mut about))?;
                kinds.push(kind(about.kind).ok_or(format!("its driver gives samples as numbers of kind {}, which this program doesn't know", about.kind))?);
                names.push(text(&about.name));
            }

            // after the player chose a block in the driver's own window, that one counts; nor does a driver take for ever what it doesn't want
            let own = best > 0 && wish.before.is_some_and(|(b, soon)| soon || b.best != best as u32);
            let mut size = if own { best } else { nearest(wish.frames as i32, least, most, best, step) };
            NOW.rate.store(f64::to_bits(rate), Release);
            let mut create = |size| (c.create)(d, infos.as_mut_ptr(), (i + o) as i32, size, &CALLBACKS);
            let mut e = create(size);
            // some take only the one that they like best, whatever they say
            if !fine(e) && best > 0 && best != size {
                size = best;
                e = create(size);
            }
            driver.check("its buffers", e)?;
            // from here on they have to be given back. Some now like best what they just got
            (c.sizes)(d, &mut least, &mut most, &mut best, &mut step);
            let outputs = names.split_off(i);
            let mut all = Self { driver, about: About { rate, frames: size.max(0) as u32, inputs: names, outputs, best: best.max(0) as u32, run: NOW.run.load(Acquire) }, delay, runs: false };
            if size < 1 || infos.iter().any(|b| b.buffers.iter().any(|p| p.is_null())) { return Err("its driver gave no buffers".into()) }
            let n = size as usize;
            let mut channels: Vec<Channel> = infos.iter().zip(kinds).map(|(b, kind)| Channel { buffers: b.buffers, kind }).collect();
            let outs = channels.split_off(i);
            let ready = fine((c.ready)(d)).then_some(d);
            let mut engine = Engine { call: wish.call, closed, ins: channels, outs, heard: vec![0.0; n * i], given: vec![0.0; n * o], frames: n, block: Duration::from_secs_f64(n as f64 / rate), ready };
            engine.hush();
            *ENGINE.lock().unwrap_or_else(|e| e.into_inner()) = Some(engine);
            all.ask_delay();
            Ok(all)
        }
    }

    /// What it says of both ways has the block in it.
    fn ask_delay(&mut self) {
        let (mut i, mut o) = (0, 0);
        if !fine(unsafe { (self.driver.calls().latencies)(self.driver.0, &mut i, &mut o) }) { return }
        for (to, n) in self.delay.iter().zip([i, o]) { to.store((n.max(0) as u32).saturating_sub(self.about.frames), Relaxed) }
    }

    fn start(&mut self) -> Result<(), String> {
        let e = unsafe { (self.driver.calls().start)(self.driver.0) };
        self.runs = fine(e);
        self.driver.check("its driver doesn't start", e)
    }
}

impl Drop for Loaded {
    fn drop(&mut self) {
        let (d, c) = (self.driver.0, self.driver.calls());
        unsafe {
            if self.runs { (c.stop)(d); }
            // before the buffers go
            drop(take_engine());
            (c.dispose)(d);
        }
    }
}

enum Ask {
    Start(mpsc::Sender<Result<(), String>>),
    Panel,
}

/// Opens the driver that `load` gives, on a thread of its own. `before`: what it was when it was last open.
pub fn open(load: impl FnOnce() -> Result<Driver, String> + Send + 'static, before: Option<&About>, frames: u32, call: Call) -> Result<(Box<dyn Stream>, About), String> {
    if NOW.taken.swap(true, AcqRel) { return Err("the driver that was open before hasn't let go. If it shows a window, close that; otherwise quit this program and start it again".into()) }
    /// Dropped last: the next may come.
    struct Taken;
    impl Drop for Taken {
        fn drop(&mut self) {
            NOW.taken.store(false, Release);
        }
    }
    let taken = Taken;
    (NOW.lost.store(false, Release), NOW.moved.store(false, Release), NOW.late.store(0, Release));
    let reset = NOW.reset.swap(0, AcqRel);
    NOW.run.fetch_add(1, AcqRel);
    let soon = STARTED.lock().is_ok_and(|s| s.is_some_and(|t| t.elapsed() < SOON));
    let wish = Wish { frames, call, before: before.filter(|b| b.run == reset).map(|b| (b.clone(), soon)) };
    let (delay, panel, closed) = (Arc::new([AtomicU32::new(0), AtomicU32::new(0)]), Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let ((tell, told), (ask, asked)) = (mpsc::channel(), mpsc::channel());
    let (d, p, over) = (delay.clone(), panel.clone(), closed.clone());
    let thread = std::thread::Builder::new().name("asio".into()).spawn(move || {
        let _taken = taken;
        let home = os::Home::new();
        let mut l = match load().and_then(|driver| Loaded::new(driver, home.window(), wish, over.clone(), d)) {
            Ok(l) => l,
            Err(e) => { let _ = tell.send(Err(e)); return }
        };
        // nobody waits any more: it took too long
        if tell.send(Ok(l.about.clone())).is_err() { return }
        loop {
            match asked.try_recv() {
                Ok(Ask::Start(answer)) => { let _ = answer.send(l.start()); }
                // asked for just before it was dropped, it would keep the next one waiting
                Ok(Ask::Panel) if over.load(Acquire) => {}
                Ok(Ask::Panel) => {
                    p.store(true, Release);
                    unsafe { (l.driver.calls().panel)(l.driver.0) };
                    p.store(false, Release);
                }
                Err(mpsc::TryRecvError::Disconnected) => break,
                Err(mpsc::TryRecvError::Empty) => os::wait(),
            }
            if NOW.moved.swap(false, AcqRel) { l.ask_delay() }
        }
    }).map_err(|e| e.to_string())?;
    let about: About = match told.recv_timeout(OPENS) {
        Ok(Ok(a)) => a,
        Ok(Err(e)) => {
            // until it has let go, so that the next can come at once
            wait_for(&thread, ENDS);
            // what the one before asked for is still to be done
            NOW.reset.store(reset, Release);
            return Err(e);
        }
        Err(_) => {
            closed.store(true, Release);
            NOW.reset.store(reset, Release);
            return Err("its driver doesn't answer".into());
        }
    };
    Ok((Box::new(Running { about: about.clone(), delay, panel, closed, ask: Some(ask), thread: Some(thread) }), about))
}

fn wait_for(thread: &JoinHandle<()>, limit: Duration) {
    let since = Instant::now();
    while !thread.is_finished() && since.elapsed() < limit { std::thread::sleep(Duration::from_millis(1)) }
}

/// What the main thread has of it.
struct Running {
    about: About,
    delay: Arc<[AtomicU32; 2]>,
    /// The driver's own window is open, and keeps its thread.
    panel: Arc<AtomicBool>,
    closed: Arc<AtomicBool>,
    ask: Option<mpsc::Sender<Ask>>,
    thread: Option<JoinHandle<()>>,
}

impl Stream for Running {
    fn rate(&self) -> f64 {
        self.about.rate
    }
    fn frames(&self) -> u32 {
        self.about.frames
    }
    fn delay(&self) -> Delay {
        let [input, output] = [0, 1].map(|k| self.delay[k].load(Relaxed));
        Delay { input, output, blocks: 2 * self.about.frames }
    }
    fn late(&self) -> u32 {
        NOW.late.load(Relaxed)
    }
    fn start(&mut self) -> Result<(), String> {
        let (tell, told) = mpsc::channel();
        let gone = "its driver doesn't answer".to_string();
        if let Ok(mut s) = STARTED.lock() { *s = Some(Instant::now()) }
        self.ask.as_ref().ok_or(&gone)?.send(Ask::Start(tell)).map_err(|_| gone.clone())?;
        told.recv_timeout(OPENS).map_err(|_| gone)?
    }
    /// Not while its window is open: it couldn't be opened again before that is closed.
    fn lost(&self) -> bool {
        NOW.lost.load(Acquire) && !self.panel.load(Acquire)
    }
    fn has_panel(&self) -> bool {
        true
    }
    fn show_panel(&self) {
        if !self.panel.load(Acquire) && let Some(a) = &self.ask { let _ = a.send(Ask::Panel); }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.closed.store(true, Release);
        self.ask = None;
        let Some(t) = self.thread.take() else { return };
        if !self.panel.load(Acquire) { wait_for(&t, ENDS) }
        if t.is_finished() {
            let _ = t.join();
            return;
        }
        // a driver that hangs keeps its thread; the window goes on, and the board is not to be called again
        let since = Instant::now();
        while since.elapsed() < ENDS {
            match ENGINE.try_lock() {
                Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(1)),
                Ok(mut e) => {
                    if let Some(mut e) = e.take() { e.hush() }
                    return;
                }
                Err(TryLockError::Poisoned(e)) => {
                    e.into_inner().take();
                    return;
                }
            }
        }
    }
}

// --- Windows

#[cfg(windows)]
pub use os::{devices, load};

#[cfg(windows)]
mod os {
    use super::Driver;
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CLSIDFromString, COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::System::Registry::{HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW};
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, DispatchMessageW, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT, TranslateMessage, WINDOW_EX_STYLE, WS_POPUP};
    use windows::core::{GUID, HRESULT, HSTRING, PCWSTR, PWSTR, w};

    const PLACE: &str = "SOFTWARE\\ASIO";

    // the crate's own names the interface by a type, and here the driver's number is also its interface's
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoCreateInstance(class: *const GUID, outer: *mut c_void, context: u32, interface: *const GUID, object: *mut *mut c_void) -> HRESULT;
    }

    /// The thread as the drivers expect it: an apartment, whose messages `wait` passes on.
    pub struct Home {
        com: bool,
        window: HWND,
    }
    impl Home {
        pub fn new() -> Self {
            // Safety: undone once. The window is one of Windows' own kinds
            unsafe {
                let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
                let window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!("Vintage Synths"), WS_POPUP, 0, 0, 0, 0, None, None, None, None).unwrap_or_default();
                Self { com, window }
            }
        }
        /// A hidden one, for what the driver shows: a driver may switch it off meanwhile. The program's own belongs to a thread that waits for this.
        pub fn window(&self) -> *mut c_void {
            self.window.0
        }
    }
    impl Drop for Home {
        fn drop(&mut self) {
            unsafe {
                let _ = DestroyWindow(self.window);
                if self.com { CoUninitialize() }
            }
        }
    }

    /// For 10 ms, or until a message comes, and passes on all there are.
    pub fn wait() {
        unsafe {
            MsgWaitForMultipleObjects(None, false, 10, QS_ALLINPUT);
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }

    fn value(name: &str, what: PCWSTR) -> Option<String> {
        let (mut t, mut n) = ([0_u16; 256], 512_u32);
        // Safety: room for so many bytes, and its size says so
        let e = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &HSTRING::from(format!("{PLACE}\\{name}")), what, RRF_RT_REG_SZ, None, Some(t.as_mut_ptr().cast()), Some(&mut n)) };
        let t = String::from_utf16_lossy(&t);
        let t = t.split('\0').next().unwrap_or_default().trim();
        (e.is_ok() && !t.is_empty()).then(|| t.into())
    }

    /// The names of the drivers that are installed. None of them is loaded for this.
    pub fn devices() -> Vec<String> {
        let (mut key, mut all) = (HKEY::default(), Vec::new());
        unsafe {
            if RegOpenKeyExW(HKEY_LOCAL_MACHINE, &HSTRING::from(PLACE), None, KEY_READ, &mut key).is_err() { return all }
            for i in 0.. {
                let (mut t, mut n) = ([0_u16; 256], 256);
                if RegEnumKeyExW(key, i, Some(PWSTR(t.as_mut_ptr())), &mut n, None, None, None, None).is_err() { break }
                let name = String::from_utf16_lossy(&t[..n as usize]);
                if value(&name, w!("CLSID")).is_some() { all.push(name) }
            }
            let _ = RegCloseKey(key);
        }
        all
    }

    pub fn load(name: &str) -> Result<Driver, String> {
        let id = value(name, w!("CLSID")).ok_or("its driver isn't installed any more")?;
        let mut p = std::ptr::null_mut();
        // Safety: a driver that is registered there is an object of this kind. 1: loaded into this program
        unsafe {
            let id = CLSIDFromString(&HSTRING::from(id)).map_err(|_| "its driver isn't installed rightly")?;
            let e = CoCreateInstance(&id, std::ptr::null_mut(), 1, &id, &mut p);
            if e.is_err() || p.is_null() { return Err(format!("its driver can't be loaded: Windows' error {:08X}", e.0)) }
            Ok(Driver::new(p))
        }
    }
}

/// For the tests, which bring a driver along.
#[cfg(not(windows))]
mod os {
    pub struct Home;
    impl Home {
        pub fn new() -> Self {
            Self
        }
        pub fn window(&self) -> *mut std::ffi::c_void {
            std::ptr::null_mut()
        }
    }
    pub fn wait() {
        std::thread::sleep(std::time::Duration::from_millis(1))
    }
}

#[cfg(test)]
#[path = "asio_tests.rs"]
mod tests;
