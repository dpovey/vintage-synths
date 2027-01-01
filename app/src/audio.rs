//! Sound out. One `Player` holds the synth being played; whichever output is open calls it: a device through cpal, or a
//! thread that keeps time and throws the sound away, so that a synth always runs. Notes reach it through `Link`.
//!
//! Nothing here allocates, locks or waits on the audio thread: messages and the synth itself come and go through
//! lock-free queues. Changing synth: `take` has the audio thread fade the old one out and hand it back, `put` sends the next.

use crate::clap::{MAX_EVENTS, MAX_FRAMES, Synth};
use atomic_refcell::{AtomicRefCell, AtomicRefMut};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam_queue::ArrayQueue;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::*};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How long a synth takes to fade when another is picked, in samples.
const FADE: f32 = 480.0;
/// What the app offers, in samples; a device may not allow them all.
pub const BUFFERS: [u32; 6] = [32, 64, 128, 256, 512, 1024];

pub struct Link {
    /// Channel messages from every keyboard, for the synth.
    pub midi: ArrayQueue<[u8; 3]>,
    /// Counts them, for the light in the window.
    pub heard: AtomicU32,
    enter: ArrayQueue<Synth>,
    left: ArrayQueue<Synth>,
    leave: AtomicBool,
    /// Between two synths: messages wait for the next one.
    between: AtomicBool,
    /// f32 bits: the share of the time available that rendering takes, smoothed; the loudest sample yet.
    load: AtomicU32,
    peak: AtomicU32,
    /// From rendering to hearing, in microseconds, as the device reports it; 0 if it doesn't.
    delay: AtomicU32,
    /// The device has gone or changed.
    lost: AtomicBool,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            midi: ArrayQueue::new(1024), heard: AtomicU32::new(0), enter: ArrayQueue::new(1), left: ArrayQueue::new(1), leave: AtomicBool::new(false),
            between: AtomicBool::new(false), load: AtomicU32::new(0), peak: AtomicU32::new(0), delay: AtomicU32::new(0), lost: AtomicBool::new(false),
        }
    }
}

impl Link {
    /// From any thread. If the queue is full the synth isn't running, and the message is dropped.
    pub fn send(&self, message: [u8; 3]) {
        let _ = self.midi.push(message);
        self.heard.fetch_add(1, Relaxed);
    }

    /// Lets go of every note, wheel and pedal: what a keyboard was holding when it was unplugged or turned off.
    pub fn release(&self) {
        for m in [[0xB0, 121, 0], [0xB0, 123, 0]] { let _ = self.midi.push(m); }
    }
}

impl crate::midi::Listener for Link {
    fn send(&self, message: [u8; 3]) { self.send(message) }
    fn release(&self) { self.release() }
}

pub struct Player {
    synth: Option<Synth>,
    gain: f32,
    left: [f32; MAX_FRAMES],
    right: [f32; MAX_FRAMES],
    midi: [[u8; 3]; MAX_EVENTS],
}

impl Player {
    fn new() -> Self {
        Self { synth: None, gain: 1.0, left: [0.0; MAX_FRAMES], right: [0.0; MAX_FRAMES], midi: [[0; 3]; MAX_EVENTS] }
    }

    /// The audio thread: fills `out`, which has frames of `channels` samples. More than two get silence after the first two.
    pub fn render(&mut self, link: &Link, out: &mut [f32], channels: usize) {
        for out in out.chunks_mut(MAX_FRAMES * channels) {
            let n = out.len() / channels;
            if self.synth.is_none() && let Some(mut s) = link.enter.pop() {
                s.start();
                self.synth = Some(s);
                self.gain = 1.0;
            }
            let Some(synth) = &mut self.synth else {
                if !link.between.load(Acquire) { while link.midi.pop().is_some() {} }
                out.fill(0.0);
                continue;
            };
            let leaving = link.leave.load(Acquire);
            let mut events = 0;
            while !leaving && events < MAX_EVENTS && let Some(m) = link.midi.pop() {
                self.midi[events] = m;
                events += 1;
            }
            let (l, r) = (&mut self.left[..n], &mut self.right[..n]);
            synth.process(&self.midi[..events], l, r);
            let mut peak = f32::from_bits(link.peak.load(Relaxed));
            for (out, (l, r)) in out.chunks_mut(channels).zip(l.iter().zip(r.iter())) {
                if leaving { self.gain = (self.gain - 1.0 / FADE).max(0.0) }
                let (l, r) = (l * self.gain, r * self.gain);
                peak = peak.max(l.abs()).max(r.abs());
                match out {
                    [m] => *m = 0.5 * (l + r),
                    [a, b, rest @ ..] => {
                        (*a, *b) = (l, r);
                        rest.fill(0.0);
                    }
                    [] => {}
                }
            }
            link.peak.store(peak.to_bits(), Relaxed);
            if leaving && self.gain == 0.0 && let Some(mut s) = self.synth.take() {
                s.stop();
                link.leave.store(false, Release);
                let _ = link.left.push(s); // empty: `take` empties it before it asks for another
            }
        }
    }
}

/// How the app may sound.
#[derive(Clone, Copy, PartialEq)]
pub enum Sound {
    On,
    /// Opens the device, but sends it silence.
    Muted,
    /// Opens no device.
    Off,
}

enum Output {
    None,
    Device(#[allow(dead_code)] cpal::Stream),
    Clock(Arc<AtomicBool>, Option<JoinHandle<()>>),
}

impl Drop for Output {
    fn drop(&mut self) {
        if let Output::Clock(stop, thread) = self {
            stop.store(true, Relaxed);
            if let Some(t) = thread.take() { let _ = t.join(); }
        }
    }
}

pub struct Audio {
    pub link: Arc<Link>,
    /// Borrowed by the open output only, and by this struct once that is closed.
    player: Arc<AtomicRefCell<Player>>,
    output: Output,
    sound: Sound,
    rate: u32,
    /// What is wanted: a device's id (None is whichever the system uses) and the buffer in samples.
    device: Option<String>,
    buffer: u32,
    /// Where the sound goes, in words, and what is wrong with it.
    pub place: String,
    pub trouble: Option<String>,
    /// The wanted device wasn't there: go back to it when it is.
    missing: bool,
    tried: Instant,
}

impl Audio {
    pub fn new(sound: Sound, device: Option<String>, buffer: u32) -> Self {
        let mut a = Self {
            link: Arc::default(), player: Arc::new(AtomicRefCell::new(Player::new())), output: Output::None, sound, rate: 48000, device, buffer,
            place: String::new(), trouble: None, missing: false, tried: Instant::now(),
        };
        a.open();
        a
    }

    /// (id, name) of every output.
    pub fn devices() -> Vec<(String, String)> {
        let list = cpal::default_host().output_devices().into_iter().flatten();
        list.filter_map(|d| Some((d.id().ok()?.to_string(), d.description().ok()?.name().to_string()))).collect()
    }

    pub fn choose(&mut self, device: Option<String>, buffer: u32) {
        (self.device, self.buffer) = (device, buffer);
        self.open();
    }

    /// Opens the wanted device, or failing that the system's, or failing that none; the synth carries on at the new rate.
    fn open(&mut self) {
        self.output = Output::None;
        self.tried = Instant::now();
        self.link.lost.store(false, Release);
        self.link.delay.store(0, Relaxed);
        self.trouble = None;
        if self.sound != Sound::Off {
            let host = cpal::default_host();
            let wanted = self.device.as_ref().map(|id| id.parse().ok().and_then(|id| host.device_by_id(&id)));
            self.missing = matches!(wanted, Some(None));
            if self.missing { self.trouble = Some("The chosen sound output isn't connected; using the system's".into()) }
            if let Some(d) = wanted.flatten() {
                match self.stream(&d) {
                    Ok(()) => return,
                    Err(e) => self.trouble = Some(format!("The chosen sound output doesn't open ({e}); using the system's")),
                }
            }
            match host.default_output_device().ok_or("There is no sound output".to_string()).and_then(|d| self.stream(&d).map_err(|e| format!("The sound output doesn't open: {e}"))) {
                Ok(()) => return,
                Err(e) => self.trouble = Some(e),
            }
        }
        self.place = "The sound goes nowhere".into();
        self.set_rate(48000);
        let (stop, player, link, n) = (Arc::new(AtomicBool::new(false)), self.player.clone(), self.link.clone(), self.buffer as usize);
        let stopped = stop.clone();
        let thread = std::thread::Builder::new().name("silent-output".into()).spawn(move || {
            let mut out = vec![0.0; n * 2];
            let step = Duration::from_secs_f64(n as f64 / 48000.0);
            let mut next = Instant::now();
            while !stopped.load(Relaxed) {
                run(&player, &link, &mut out, 2, 48000);
                next = (next + step).max(Instant::now() - 4 * step); // after a sleep, don't race to catch up
                std::thread::sleep(next.saturating_duration_since(Instant::now()));
            }
        });
        self.output = Output::Clock(stop, thread.ok());
    }

    fn stream(&mut self, device: &cpal::Device) -> Result<(), cpal::Error> {
        let has = device.default_output_config()?;
        let buffer = match has.buffer_size() {
            cpal::SupportedBufferSize::Range { min, max } => cpal::BufferSize::Fixed(self.buffer.clamp(*min, *max)),
            _ => cpal::BufferSize::Default,
        };
        let config = cpal::StreamConfig { channels: has.channels(), sample_rate: has.sample_rate(), buffer_size: buffer };
        let (channels, rate, muted) = (config.channels as usize, config.sample_rate, self.sound == Sound::Muted);
        self.set_rate(rate);
        let (player, link, trouble) = (self.player.clone(), self.link.clone(), self.link.clone());
        let stream = device.build_output_stream(
            config,
            move |out: &mut [f32], info: &cpal::OutputCallbackInfo| {
                let t = info.timestamp();
                link.delay.store(t.playback.saturating_duration_since(t.callback).as_micros() as u32, Relaxed);
                run(&player, &link, out, channels, rate);
                if muted { out.fill(0.0) }
            },
            // one late block is not a lost device
            move |e| if !matches!(e.kind(), cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied) { trouble.lost.store(true, Release) },
            None,
        )?;
        stream.play()?;
        self.place = device.description().map_or("Playing".into(), |d| format!("Playing through {}", d.name()));
        self.output = Output::Device(stream);
        Ok(())
    }

    /// With no output open. A device may still be in its last call.
    fn player(&self) -> AtomicRefMut<'_, Player> {
        loop {
            if let Ok(p) = self.player.try_borrow_mut() { return p }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// With no output open.
    fn set_rate(&mut self, rate: u32) {
        self.rate = rate;
        // one that `put` has sent but the last output never fetched
        if let Some(mut s) = self.link.enter.pop() {
            s.activate(rate as f64);
            let _ = self.link.enter.push(s);
        }
        if let Some(s) = &mut self.player().synth {
            s.stop();
            s.activate(rate as f64);
            s.start();
        }
    }

    /// Call it often: reopens after a device goes, changes or comes back.
    pub fn tick(&mut self) {
        let waited = self.tried.elapsed() > Duration::from_secs(1);
        let back = || {
            let id = self.device.as_ref().and_then(|d| d.parse().ok());
            let host = cpal::default_host();
            (self.missing && id.is_some_and(|id| host.device_by_id(&id).is_some())) || (matches!(self.output, Output::Clock(..)) && host.default_output_device().is_some())
        };
        if waited && (self.link.lost.load(Acquire) || (self.trouble.is_some() && back())) { self.open() }
        else if waited && self.trouble.is_some() { self.tried = Instant::now() }
    }

    /// Fades the synth out and takes it from the audio thread. What is played now is for the next one.
    pub fn take(&mut self) -> Option<Synth> {
        while self.link.left.pop().is_some() {}
        self.link.between.store(true, Release);
        if let Some(s) = self.link.enter.pop() { return Some(s) } // never got there
        self.link.leave.store(true, Release);
        let since = Instant::now();
        while since.elapsed() < Duration::from_millis(500) {
            if let Some(s) = self.link.left.pop() { return Some(s) }
            std::thread::sleep(Duration::from_millis(1));
        }
        // the device has stopped asking for sound: close it, and fetch the synth
        self.output = Output::None;
        self.link.leave.store(false, Release);
        let s = self.link.left.pop().or_else(|| self.player().synth.take().map(|mut s| { s.stop(); s }));
        self.open();
        s
    }

    /// Plays this one. Only after `take` has given back the last.
    pub fn put(&mut self, mut synth: Synth) {
        synth.activate(self.rate as f64);
        let _ = self.link.enter.push(synth);
        self.link.between.store(false, Release);
    }

    pub fn load(&self) -> f32 {
        f32::from_bits(self.link.load.load(Relaxed))
    }
    pub fn peak(&self) -> f32 {
        f32::from_bits(self.link.peak.load(Relaxed))
    }
    /// Seconds from a key reaching the app to its sound: a block's wait, the synth's own delay, and the device's.
    pub fn delay(&self, synth_samples: u32) -> Option<f32> {
        let device = self.link.delay.load(Relaxed);
        (device != 0).then(|| device as f32 / 1e6 + synth_samples as f32 / self.rate as f32)
    }
}

/// One call from an output.
fn run(player: &AtomicRefCell<Player>, link: &Link, out: &mut [f32], channels: usize, rate: u32) {
    let since = Instant::now();
    match player.try_borrow_mut() {
        Ok(mut p) => p.render(link, out, channels),
        Err(_) => out.fill(0.0),
    }
    let share = since.elapsed().as_secs_f32() * rate as f32 / (out.len() / channels).max(1) as f32;
    let was = f32::from_bits(link.load.load(Relaxed));
    link.load.store((was + 0.02 * (share - was)).to_bits(), Relaxed);
}

#[cfg(test)]
mod tests;
