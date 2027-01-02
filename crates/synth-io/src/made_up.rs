//! Sound devices that don't exist. The tests plug guitars into them that are only numbers, and hear what comes out; the program uses one when it is told to
//! stay away from the real ones. Nothing here opens an input or makes a sound.

use crate::*;
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Nature {
    pub device: Device,
    pub rate: f64,
    /// Samples that it says it adds.
    pub delay: (u32, u32),
    /// What it plays comes back at one of its inputs, as from a loudspeaker or through a mixer: which, how loud, and how many samples later.
    pub loops: Option<(usize, f32, usize)>,
    /// A limiter on the way back holds what comes in at that level, as in a mixer's output.
    pub limit: f32,
    /// The channels that an `unread` device turns out to have.
    pub truly: (Vec<String>, Vec<String>),
}

impl Nature {
    pub fn new(name: &str, inputs: usize, outputs: usize, rate: f64) -> Self {
        let device = Device { id: name.to_lowercase(), name: name.into(), unit: name.to_lowercase(), inputs: vec![String::new(); inputs], outputs: vec![String::new(); outputs], ..Default::default() };
        Self { device, rate, delay: (118, 73), loops: None, limit: 1e9, truly: Default::default() }
    }
}

struct Open {
    call: Call,
    frames: usize,
    inputs: usize,
    outputs: usize,
    input: String,
    output: String,
    running: bool,
    lost: Arc<AtomicBool>,
    /// What it played last, all outputs added, for `loops`.
    past: Vec<f32>,
    /// How loud the limiter takes it to be.
    held: f32,
}

pub struct World {
    pub devices: Vec<Nature>,
    pub allowed: Allowed,
    /// The system doesn't say that two devices keep time.
    pub apart: bool,
    /// Calls back in time with the clock, with a guitar strummed now and then.
    pub by_itself: bool,
    /// Around every call: a test counts there what it allocates.
    pub around: fn(&mut dyn FnMut()),
    /// No stream opens, and why. As on a Mac, where the two devices are joined and parted again, a failure looks like a change of devices.
    pub fails: Option<&'static str>,
    /// Every stream is lost as soon as it starts.
    pub stops: bool,
    /// How often a stream was asked for.
    pub opens: u32,
    /// What `changed` was last asked about, and whether it is to say yes anyway.
    told: (Vec<Device>, bool),
    open: Option<Open>,
}

#[derive(Clone)]
pub struct MadeUp(Arc<Mutex<World>>);

impl MadeUp {
    pub fn new(devices: Vec<Nature>) -> Self {
        Self(Arc::new(Mutex::new(World { devices, allowed: Allowed::Yes, apart: false, by_itself: false, around: |f| f(), fails: None, stops: false, opens: 0, told: (Vec::new(), true), open: None })))
    }

    pub fn world(&self) -> MutexGuard<'_, World> {
        self.0.lock().unwrap()
    }

    /// Unplugs it. A stream with it ends.
    pub fn unplug(&self, name: &str) -> Nature {
        let mut w = self.world();
        let i = w.devices.iter().position(|d| d.device.name == name).expect("it is there");
        let gone = w.devices.remove(i);
        if let Some(o) = &mut w.open && (o.input == gone.device.id || o.output == gone.device.id) {
            o.running = false;
            o.lost.store(true, Release);
        }
        gone
    }

    /// Another rate, as when somebody sets it elsewhere.
    pub fn set_rate(&self, name: &str, rate: f64) {
        let gone = self.unplug(name);
        self.world().devices.push(Nature { rate, ..gone });
    }

    /// Whether a stream runs.
    pub fn runs(&self) -> bool {
        self.world().open.as_ref().is_some_and(|o| o.running)
    }

    /// Plays this many samples or a little more, with `guitar(channel, sample)` at the inputs. Gives every output.
    pub fn play(&self, samples: usize, guitar: &mut dyn FnMut(usize, usize) -> f32) -> Vec<Vec<f32>> {
        let mut w = self.world();
        let (loops, limit) = w.open.as_ref().and_then(|o| w.devices.iter().find(|d| d.device.id == o.input)).map_or((None, 1e9), |d| (d.loops, d.limit));
        let around = w.around;
        let Some(o) = w.open.as_mut().filter(|o| o.running) else { return Vec::new() };
        let mut heard = vec![Vec::new(); o.outputs];
        let mut at = 0;
        while at < samples {
            let n = o.frames;
            let mut ins = vec![0.0; n * o.inputs];
            for (k, f) in ins.chunks_mut(o.inputs.max(1)).enumerate() {
                for (c, x) in f.iter_mut().enumerate() {
                    *x = guitar(c, at + k);
                    if let Some((to, gain, late)) = loops && c == to && let Some(i) = (o.past.len() + k).checked_sub(late.max(n)) {
                        *x += gain * o.past[i];
                        // down in a millisecond and up in fifty
                        o.held += (x.abs() - o.held) * if x.abs() > o.held { 0.02 } else { 0.0004 };
                        *x *= (limit / o.held.max(limit)).min(1.0);
                    }
                    *x = x.clamp(-1.0, 1.0);
                }
            }
            let mut outs = vec![f32::NAN; n * o.outputs];
            let (call, inputs, outputs) = (&mut o.call, o.inputs, o.outputs);
            around(&mut || call(&[Strip { samples: &ins, channels: inputs }], &mut [StripMut { samples: &mut outs, channels: outputs }], n));
            for f in outs.chunks(o.outputs.max(1)) {
                o.past.push(f.iter().sum());
                for (h, x) in heard.iter_mut().zip(f) { h.push(*x) }
            }
            at += n;
        }
        let long = o.past.len().saturating_sub(48000);
        o.past.drain(..long);
        heard
    }
}

/// What the program has with `--made-up`: a quick interface, a mixer, and a computer's own microphone and loudspeakers.
pub fn studio() -> MadeUp {
    let mut mixer = Nature::new("Mixer", 14, 4, 48000.0);
    mixer.device.inputs = (1..=12).map(|n| format!("Channel {n}")).chain(["Master L".into(), "Master R".into()]).collect();
    let mut mac = Nature::new("Computer", 1, 2, 48000.0);
    mac.device.built_in = true;
    mac.delay = (1512, 797);
    let m = MadeUp::new(vec![Nature::new("Interface", 2, 2, 48000.0), mixer, mac]);
    m.world().by_itself = true;
    m
}

struct Made {
    world: MadeUp,
    rate: f64,
    frames: u32,
    delay: Delay,
    lost: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl System for MadeUp {
    fn devices(&self) -> Vec<Device> {
        self.world().devices.iter().map(|d| d.device.clone()).collect()
    }
    fn changed(&self) -> bool {
        let now = self.devices();
        let was = std::mem::replace(&mut self.world().told, (now.clone(), false));
        was != (now, false)
    }
    fn allowed(&self) -> Allowed {
        self.world().allowed
    }
    fn ask(&self) {}
    fn open(&self, input: &str, output: &str, frames: u32, call: Call) -> Result<Box<dyn Stream>, String> {
        let mut w = self.world();
        w.opens += 1;
        if let Some(why) = w.fails {
            w.told.1 = true;
            return Err(why.into());
        }
        let find = |id: &str| w.devices.iter().find(|d| d.device.id == id).cloned().ok_or(format!("{id} isn't there"));
        let (mut i, mut o) = (find(input)?, find(output)?);
        if w.allowed != Allowed::Yes && !i.device.whole { return Err("not allowed".into()) }
        if (i.device.whole || o.device.whole) && input != output { return Err("one of them goes with no other device".into()) }
        assert!(w.open.is_none(), "two streams at once");
        for d in w.devices.iter_mut().filter(|d| d.device.id == input && d.device.unread) { (d.device.unread, d.device.inputs, d.device.outputs) = (false, i.truly.0.clone(), i.truly.1.clone()) }
        if i.device.unread { (i.device.inputs, o.device.outputs) = i.truly.clone() }
        let lost = Arc::new(AtomicBool::new(false));
        w.open = Some(Open {
            call, frames: frames as usize, inputs: i.device.inputs.len(), outputs: o.device.outputs.len(), input: input.into(), output: output.into(),
            running: false, lost: lost.clone(), past: Vec::new(), held: 0.0,
        });
        Ok(Box::new(Made {
            world: self.clone(), rate: o.rate, frames, delay: Delay { input: i.delay.0, output: o.delay.1, blocks: 2 * frames }, lost, stop: Arc::default(), thread: None,
        }))
    }
}

impl Stream for Made {
    fn rate(&self) -> f64 { self.rate }
    fn frames(&self) -> u32 { self.frames }
    fn delay(&self) -> Delay { self.delay }
    fn late(&self) -> u32 { 0 }
    fn lost(&self) -> bool { self.lost.load(Acquire) }
    fn in_step(&self) -> bool {
        let w = self.world.world();
        !w.apart || w.open.as_ref().is_none_or(|o| o.input == o.output)
    }
    fn start(&mut self) -> Result<(), String> {
        let by_itself = {
            let mut w = self.world.world();
            let stops = w.stops;
            if let Some(o) = &mut w.open {
                o.running = !stops;
                o.lost.store(stops, Release);
            }
            w.by_itself
        };
        if by_itself {
            let (world, stop, frames, rate) = (self.world.clone(), self.stop.clone(), self.frames as usize, self.rate);
            self.thread = std::thread::Builder::new().name("made-up-sound".into()).spawn(move || {
                // before other programs' work, as a real device's thread is: else the load it shows is theirs. Safety: it is about this thread only
                #[cfg(target_os = "macos")]
                unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0) };
                let (mut n, step, mut next) = (0, Duration::from_secs_f64(frames as f64 / rate), Instant::now());
                while !stop.load(Relaxed) {
                    world.play(frames, &mut |c, k| if c == 0 { strum((n + k) as f64 / rate) } else { 0.0 });
                    n += frames;
                    next = (next + step).max(Instant::now() - 4 * step);
                    // a moment at least: a board that is too much would else never leave the window this world
                    std::thread::sleep(next.saturating_duration_since(Instant::now()).max(Duration::from_micros(200)));
                }
            }).ok();
        }
        Ok(())
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() { let _ = t.join(); }
        self.world.world().open = None;
    }
}

/// A chord every two seconds, in an interface's share of full scale: six strings that die away, the high ones sooner.
pub fn strum(t: f64) -> f32 {
    let t = t % 2.0;
    let string = |i: usize, f: f64| {
        let t = t - 0.012 * i as f64;
        if t < 0.0 { return 0.0 }
        (1..8).map(|h| (std::f64::consts::TAU * f * h as f64 * t).sin() * (-(t * (1.0 + 0.4 * h as f64 * (1.0 + i as f64 * 0.3)))).exp() / h as f64).sum::<f64>() * (t * 2000.0).min(1.0)
    };
    ([82.41, 123.47, 164.81, 207.65, 246.94, 329.63].iter().enumerate().map(|(i, f)| string(i, *f)).sum::<f64>() * 0.03) as f32
}
