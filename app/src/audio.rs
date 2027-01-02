//! Sound out. One `Player` holds the synth being played; whichever output is open calls it: a device through cpal, or a
//! thread that keeps time and throws the sound away, so that a synth always runs. Notes reach it through `Link`.
//!
//! A vocoder also hears a voice. While one is on, and an input is chosen and allowed, `synth_io` opens input and output as one stream instead, so that nothing
//! waits between them. At any other time no input is open.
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
use synth_io::{Allowed, Call, Device, Stream, System};

/// How long a synth takes to fade when another is picked, in samples.
const FADE: f32 = 480.0;
/// An input's stream that hasn't called for so long won't.
const STALLED: Duration = Duration::from_secs(3);
/// One that is lost sooner than this after its start may never run; after three in a row the app goes on without it.
const STEADY: Duration = Duration::from_secs(10);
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
    /// Counts the calls of a stream with an input.
    calls: AtomicU32,
    /// Which channel of the input has the voice, whether it is let in, and the loudest sample of it since last looked at, as f32 bits.
    channel: AtomicU32,
    let_in: AtomicBool,
    voice: AtomicU32,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            midi: ArrayQueue::new(1024), heard: AtomicU32::new(0), enter: ArrayQueue::new(1), left: ArrayQueue::new(1), leave: AtomicBool::new(false),
            between: AtomicBool::new(false), load: AtomicU32::new(0), peak: AtomicU32::new(0), delay: AtomicU32::new(0), lost: AtomicBool::new(false), calls: AtomicU32::new(0),
            channel: AtomicU32::new(0), let_in: AtomicBool::new(false), voice: AtomicU32::new(0),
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
    /// How far the voice is let in.
    voice: f32,
}

impl Player {
    fn new() -> Self {
        Self { synth: None, gain: 1.0, left: [0.0; MAX_FRAMES], right: [0.0; MAX_FRAMES], midi: [[0; 3]; MAX_EVENTS], voice: 0.0 }
    }

    /// The audio thread: fills `out`, which has frames of `channels` samples. More than two get silence after the first two.
    /// `voice` is what comes in meanwhile, or nothing.
    pub fn render(&mut self, link: &Link, voice: &[f32], out: &mut [f32], channels: usize) {
        for (i, out) in out.chunks_mut(MAX_FRAMES * channels).enumerate() {
            let n = out.len() / channels;
            let voice = voice.get(i * MAX_FRAMES..).unwrap_or(&[]);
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
            if synth.hears() {
                // it changes what is in them, so without a voice they must be emptied
                let (to, mut loudest) = (link.let_in.load(Acquire) as u32 as f32, 0.0_f32);
                for (k, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
                    self.voice += (to - self.voice).clamp(-1.0 / FADE, 1.0 / FADE);
                    let x = voice.get(k).copied().filter(|x| x.is_finite()).unwrap_or(0.0);
                    loudest = loudest.max(x.abs());
                    (*l, *r) = (x * self.voice, x * self.voice);
                }
                link.voice.fetch_max(loudest.to_bits(), Relaxed); // the bits of numbers from 0 up are in their order
            }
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
    /// Plays through devices that don't exist (`synth_io::made_up`), one of them with a strummed guitar in the place of a voice. Opens no real one.
    MadeUp,
}

enum Output {
    None,
    Device(#[allow(dead_code)] cpal::Stream),
    /// With an input; and the output it has, if that is whichever the system uses.
    Duplex(Box<dyn Stream>, Option<String>),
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

/// How the voice gets to a synth that wants one.
#[derive(Clone, PartialEq, Debug)]
pub enum Voice {
    /// The synth doesn't hear.
    Unwanted,
    /// No input is chosen.
    Unchosen,
    /// The system is asking whether the app may listen.
    Unasked,
    Refused,
    /// The chosen input isn't connected.
    Gone,
    /// The input hasn't as many channels as the one that was chosen, which counts from 1 here.
    NoChannel(u32),
    Trouble(String),
    /// The input is the computer's own microphone, which hears its loudspeakers: kept out until somebody says that they wear headphones.
    Aloud,
    Heard,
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
    /// None if no input may be opened at all.
    system: Option<Box<dyn System>>,
    input: Option<String>,
    /// The synth that is on hears.
    hears: bool,
    /// The output with the headphones, by its id: somebody has said so, about this input.
    headphones: Option<String>,
    /// The output of the stream with an input.
    through: String,
    /// The id of the output that the system uses.
    usual: Box<dyn Fn() -> Option<String>>,
    /// The devices, and the system's output, when an input was last to be opened.
    seen: (Vec<Device>, Option<String>),
    /// How often in a row it couldn't be, or was soon lost: it is tried less and less often.
    failed: u32,
    /// The stream's calls when last looked at, and when there was last a new one.
    called: (u32, Instant),
    pub voice: Voice,
    /// Where the sound goes, in words, and what is wrong with it.
    pub place: String,
    pub trouble: Option<String>,
    /// The wanted device wasn't there: go back to it when it is.
    missing: bool,
    tried: Instant,
    looked: Instant,
}

impl Audio {
    pub fn new(sound: Sound, device: Option<String>, buffer: u32, input: Option<String>, channel: u32) -> Self {
        let mut a = Self {
            link: Arc::default(), player: Arc::new(AtomicRefCell::new(Player::new())), output: Output::None, sound, rate: 48000, device, buffer,
            system: match sound {
                Sound::Off => None,
                Sound::MadeUp => Some(Box::new(synth_io::made_up::studio())),
                Sound::On | Sound::Muted => synth_io::real("Vintage Synths"),
            }, input, hears: false, headphones: None, through: String::new(), voice: Voice::Unwanted,
            usual: if sound == Sound::MadeUp { Box::new(|| Some("interface".into())) } else { Box::new(default_output) },
            seen: Default::default(), failed: 0, called: (0, Instant::now()),
            place: String::new(), trouble: None, missing: false, tried: Instant::now(), looked: Instant::now(),
        };
        a.link.channel.store(channel, Relaxed);
        a.open();
        a
    }

    /// Every input that can go with the app's output. An ASIO driver is its own output, which the app can't choose yet.
    pub fn inputs(&self) -> Vec<Device> {
        self.system.as_ref().map_or(Vec::new(), |s| s.devices().into_iter().filter(|d| !d.inputs.is_empty() && !d.whole).collect())
    }

    pub fn choose_input(&mut self, input: Option<String>, channel: u32) {
        self.link.channel.store(channel, Relaxed);
        let other = input != self.input;
        if other { (self.input, self.headphones) = (input, None) }
        if self.hears && (other || matches!(self.voice, Voice::NoChannel(_))) { self.again() }
    }

    /// Opens everything anew, because somebody asks for it.
    pub fn again(&mut self) {
        self.failed = 0;
        self.open();
    }

    /// Lets the computer's own microphone in, for as long as the sound goes where it goes now.
    pub fn wear_headphones(&mut self) {
        self.headphones = Some(self.through.clone());
        if self.voice == Voice::Aloud { self.listen(false) }
    }

    fn listen(&mut self, aloud: bool) {
        self.voice = if aloud { Voice::Aloud } else { Voice::Heard };
        self.link.let_in.store(!aloud, Release);
    }

    /// Opens the page of the system's settings where a refusal is taken back.
    pub fn show_setting(&self) {
        if let Some(s) = &self.system { s.show_setting() }
    }

    /// The loudest sample of the voice since this was last asked.
    pub fn voice_level(&self) -> f32 {
        f32::from_bits(self.link.voice.swap(0, Relaxed))
    }

    /// Seconds from the voice to its sound, without the synth's own.
    pub fn voice_delay(&self) -> Option<f32> {
        let Output::Duplex(s, _) = &self.output else { return None };
        let d = s.delay();
        Some((d.input + d.blocks + d.output) as f32 / s.rate() as f32)
    }

    /// (id, name) of every output.
    pub fn devices() -> Vec<(String, String)> {
        let list = cpal::default_host().output_devices().into_iter().flatten();
        list.filter_map(|d| Some((d.id().ok()?.to_string(), d.description().ok()?.name().to_string()))).filter(|(id, _)| !bare(id).starts_with(synth_io::JOINED)).collect()
    }

    pub fn choose(&mut self, device: Option<String>, buffer: u32) {
        (self.device, self.buffer) = (device, buffer);
        self.again();
    }

    /// Opens the wanted device, or failing that the system's, or failing that none; the synth carries on at the new rate.
    fn open(&mut self) {
        self.open_without(None);
    }

    /// The same, but the input stays shut if there is a reason.
    fn open_without(&mut self, why: Option<Voice>) {
        self.output = Output::None;
        self.link.lost.store(false, Release);
        self.link.delay.store(0, Relaxed);
        self.link.let_in.store(false, Release);
        self.trouble = None;
        self.voice = Voice::Unwanted;
        if self.hears {
            let anew = why.is_none();
            let opened = why.map_or_else(|| self.duplex(), Err);
            // it may have taken long
            (self.tried, self.looked, self.called.1) = (Instant::now(), Instant::now(), Instant::now());
            match opened {
                Ok(()) => return,
                Err(why) => self.voice = why,
            }
            if !matches!(self.voice, Voice::Trouble(_)) { self.failed = 0 } else if anew { self.failed += 1 }
        }
        self.looked = Instant::now();
        if matches!(self.sound, Sound::On | Sound::Muted) {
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
                run(&player, &link, &[], &mut out, 2, 48000);
                next = (next + step).max(Instant::now() - 4 * step); // after a sleep, don't race to catch up
                std::thread::sleep(next.saturating_duration_since(Instant::now()));
            }
        });
        self.output = Output::Clock(stop, thread.ok());
    }

    /// Opens the input together with the output.
    fn duplex(&mut self) -> Result<(), Voice> {
        let input = self.input.clone().ok_or(Voice::Unchosen)?;
        let system = self.system.as_ref().ok_or(Voice::Trouble("the app was started without sound".into()))?;
        match system.allowed() {
            Allowed::Yes => {}
            Allowed::No => return Err(Voice::Refused),
            Allowed::Unasked => {
                system.ask();
                return Err(Voice::Unasked);
            }
        }
        self.seen = (system.devices(), (self.usual)());
        let (all, usual) = &self.seen;
        let from = source(all, &input).ok_or(Voice::Gone)?;
        let channel = self.link.channel.load(Relaxed);
        if channel as usize >= from.inputs.len() { return Err(Voice::NoChannel(channel + 1)) }
        let output = |id: &str| sink(all, id);
        let wanted = self.device.as_deref().map(|id| output(bare(id)));
        let own = if let Some(Some(_)) = wanted { None } else { Some(usual.clone().ok_or(Voice::Trouble("there is no sound output".into()))?) };
        let to = wanted.flatten().or_else(|| own.as_deref().and_then(output)).ok_or(Voice::Trouble("it can't be joined with the sound output".into()))?;
        let call = call(self.player.clone(), self.link.clone(), self.sound == Sound::Muted);
        let mut stream = system.open(&from.id, &to.id, self.buffer, call).map_err(Voice::Trouble)?;
        // what was said about another output is over, also if the sound comes back to this one
        self.headphones.take_if(|on| *on != to.id);
        let (place, aloud) = (format!("Playing through {}", to.name), from.built_in && self.headphones.is_none());
        if !(8000.0..=400_000.0).contains(&stream.rate()) { return Err(Voice::Trouble(format!("its sample rate is {} Hz", stream.rate()))) }
        self.through = to.id.clone();
        self.missing = matches!(wanted, Some(None));
        self.set_rate(stream.rate().round() as u32);
        stream.start().map_err(Voice::Trouble)?;
        let after = (stream.frames() + stream.delay().output) as f64 / stream.rate();
        self.link.delay.store((after * 1e6) as u32, Relaxed);
        if self.missing { self.trouble = Some("The chosen sound output isn't connected; using the system's".into()) }
        else if !stream.in_step() { self.trouble = Some("The system doesn't say that it keeps the voice input in step with the sound output. If the voice comes late, choose one device for both".into()) }
        self.place = place;
        self.output = Output::Duplex(stream, own);
        self.listen(aloud);
        Ok(())
    }

    /// Whether what kept the voice away may have gone, or the output has to change.
    fn stale(&self) -> bool {
        let Some(system) = &self.system else { return false };
        match (&self.voice, &self.output) {
            (_, Output::Duplex(_, own)) => own.is_some() && (self.usual)().is_some_and(|d| Some(d) != *own),
            (Voice::Unasked, _) => system.allowed() != Allowed::Unasked,
            (Voice::Refused, _) => system.allowed() == Allowed::Yes,
            (Voice::Gone, _) => self.input.as_ref().is_some_and(|id| source(&system.devices(), id).is_some()),
            // it may have been for a moment only
            (Voice::Trouble(_), _) if self.failed < 3 => true,
            // a failure may itself count as a change, so the devices are compared
            (Voice::Trouble(_) | Voice::NoChannel(_), _) => (self.usual)() != self.seen.1 || system.changed() && system.devices() != self.seen.0,
            _ => false,
        }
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
                run(&player, &link, &[], out, channels, rate);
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

    /// Why the input stays shut until something changes, if it does.
    fn standing(&self) -> Option<Voice> {
        matches!(self.voice, Voice::Trouble(_)).then(|| self.voice.clone())
    }

    /// Whether the chosen output is there again, or any at all.
    fn back(&self) -> bool {
        if let Output::Duplex(..) = self.output {
            // it was missed among these
            return self.missing && self.device.as_ref().zip(self.system.as_ref()).is_some_and(|(id, s)| sink(&s.devices(), bare(id)).is_some());
        }
        let id = self.device.as_ref().and_then(|d| d.parse().ok());
        let host = cpal::default_host();
        self.trouble.is_some()
            && ((self.missing && id.is_some_and(|id| host.device_by_id(&id).is_some())) || (matches!(self.output, Output::Clock(..)) && host.default_output_device().is_some()))
    }

    /// Call it often: reopens after a device goes, changes or comes back.
    pub fn tick(&mut self) {
        if self.looked.elapsed() <= Duration::from_secs(1) { return }
        self.looked = Instant::now();
        let calls = self.link.calls.load(Relaxed);
        if calls != self.called.0 { self.called = (calls, Instant::now()) }
        let since = self.tried.elapsed();
        if let Output::Duplex(s, _) = &self.output && (s.lost() || self.called.1.elapsed() > STALLED) {
            self.failed = if since > STEADY { 1 } else { self.failed + 1 };
            // the headphones may be what has gone
            self.headphones = None;
            self.open_without((self.failed >= 3).then(|| Voice::Trouble("it stops as soon as it starts".into())));
        }
        else if since > Duration::from_secs(1 << self.failed.min(5)) && self.stale() { self.open() }
        else if self.link.lost.load(Acquire) || self.back() { self.open_without(self.standing()) }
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
        self.hears = false; // `put` opens what the next one needs
        self.open();
        s
    }

    /// Plays this one. Only after `take` has given back the last.
    pub fn put(&mut self, mut synth: Synth) {
        // an input is open only for one that hears
        if std::mem::replace(&mut self.hears, synth.hears()) != synth.hears() { self.again() }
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

/// `cpal` puts the system's name before a device's own id, which is what `synth_io` has.
fn bare(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, id)| id)
}

/// The input, or the output, with this id.
fn source<'a>(all: &'a [Device], id: &str) -> Option<&'a Device> {
    all.iter().find(|d| d.id == id && !d.inputs.is_empty())
}
fn sink<'a>(all: &'a [Device], id: &str) -> Option<&'a Device> {
    all.iter().find(|d| d.id == id && !d.outputs.is_empty())
}

/// The id of the output that the system uses.
fn default_output() -> Option<String> {
    Some(bare(&cpal::default_host().default_output_device()?.id().ok()?.to_string()).to_string())
}

/// The call of a stream with an input: the voice from its channel, the sound to the first two outputs.
fn call(player: Arc<AtomicRefCell<Player>>, link: Arc<Link>, muted: bool) -> Call {
    let (mut voice, mut both) = ([0.0; MAX_FRAMES], [0.0; 2 * MAX_FRAMES]);
    Box::new(move |ins, outs, frames| {
        link.calls.fetch_add(1, Relaxed);
        for o in outs.iter_mut() { o.samples.fill(0.0) }
        let from = synth_io::find(ins.iter().map(|s| s.channels), link.channel.load(Relaxed));
        let channels: usize = outs.iter().map(|s| s.channels).sum();
        let to = [0, 1].map(|c| synth_io::find(outs.iter().map(|s| s.channels), c));
        for at in (0..frames).step_by(MAX_FRAMES) {
            let n = (frames - at).min(MAX_FRAMES);
            for (k, v) in voice[..n].iter_mut().enumerate() { *v = from.and_then(|(i, c)| ins[i].samples.get((at + k) * ins[i].channels + c).copied()).unwrap_or(0.0) }
            let wide = channels.clamp(1, 2);
            let both = &mut both[..n * wide];
            let rate = player.try_borrow().ok().and_then(|p| p.synth.as_ref().and_then(Synth::rate)).unwrap_or(48000.0);
            run(&player, &link, &voice[..n], both, wide, rate as u32);
            if muted { continue }
            for (side, to) in to.iter().enumerate() {
                let Some((i, c)) = *to else { continue };
                let s = &mut outs[i];
                for (k, x) in both.iter().skip(side).step_by(wide).enumerate() { if let Some(o) = s.samples.get_mut((at + k) * s.channels + c) { *o = *x } }
            }
        }
    })
}

/// One call from an output.
fn run(player: &AtomicRefCell<Player>, link: &Link, voice: &[f32], out: &mut [f32], channels: usize, rate: u32) {
    let since = Instant::now();
    match player.try_borrow_mut() {
        Ok(mut p) => p.render(link, voice, out, channels),
        Err(_) => out.fill(0.0),
    }
    let share = since.elapsed().as_secs_f32() * rate as f32 / (out.len() / channels).max(1) as f32;
    let was = f32::from_bits(link.load.load(Relaxed));
    link.load.store((was + 0.02 * (share - was)).to_bits(), Relaxed);
}

#[cfg(test)]
mod tests;
