//! Live control from outside the host, for agents and scripts: one JSON object per line over a Unix socket in
//! `~/Library/Caches/vintage-synths`, which only this user can open. `scripts/synth` is the client.
//!
//!   {"cmd":"info"}                                  {"cmd":"get"}
//!   {"cmd":"set","values":{"cutoff":0.4}}           {"cmd":"patches"}
//!   {"cmd":"patch","name":"Warm Pad"}               or with "values" (and "cables", "sequence", "sounds"): sets those, everything else to its default
//!   {"cmd":"load","file":"f0430900..."}             a patch file of the original's, in hexadecimal digits
//!   {"cmd":"cables"}                                the jacks and what is plugged in, "output > input"; both ends are on one "board"
//!   {"cmd":"cables","plug":["mg_tri > total"],"unplug":["freq"]}
//!   {"cmd":"cables","plug":["osc1 > ring_a red"],"unplug":["osc1 > filter"]}   a pin matrix has several pins to an input
//!   {"cmd":"sequence"}                              what the synth's own sequencer has recorded
//!   {"cmd":"sequence","notes":"250: 60 0 100, 62 125 225"}
//!   {"cmd":"sequence","notes":"1 0 5 24 36, 4 24 25"}     a sequencer of events: LAYER START STOP and two voltages of 64 steps, none for layer 4
//!   {"cmd":"sequence","notes":"song 1*4 A; A 2 3; 1 1 0:60:8:12"}     a composer of patterns: see `synth_surface::composer::Plan::text`
//!   {"cmd":"sounds"}                                the samples of a sampler, whole as "text" for "patch", and the sounds it can make
//!   {"cmd":"sound","slot":2,"make":"BELL"}          one of those, in slot 1 to 8
//!   {"cmd":"sound","slot":2,"file":"52494646...","name":"DOOR"}   a WAV or AIFF; also "start", "end" (seconds), "root" (MIDI note), "rate" (Hz)
//!   {"cmd":"notes","on":[[60,0.8]],"off":[64]}      {"cmd":"panic"}
//!   {"cmd":"notes","press":[[60,0.5]]}              how hard a held key is pressed
//!
//! Values are plain numbers in the parameter's unit, or its text ("Half"). Answers have "ok", and "error" if false. A
//! request with a mistake in it changes nothing. Notes a client leaves on are let go when it disconnects.
#![cfg_attr(not(unix), allow(dead_code))]

use crossbeam_queue::ArrayQueue;
use nih_plug::prelude::*;
use serde_json::{Map, Value, json};
use std::any::Any;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::{Acquire, Relaxed, Release}};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;
use synth_panel::{CARTRIDGE, Library, Preset, unhex};
use synth_samples::{Bank, convert::{Wish, convert}, factory};
use synth_surface::{Shared, Recording, Sequencer, cables::{Board, Cable}};

/// What a key does; levels are 0 to 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    On(f32),
    Off,
    Press(f32),
}

/// Notes on their way to the audio thread. A note that starts can be refused; one that ends always gets there.
pub struct Notes {
    queue: ArrayQueue<(u8, Key)>,
    /// Bit n: note n ends, once the queue is empty. Only for when the queue is full.
    ends: [AtomicU64; 2],
    /// Held while adding, so that nothing comes between a check for room and the notes. Not for the audio thread.
    adding: Mutex<()>,
    panic: AtomicBool,
    /// When the audio thread last looked, in ms after `start`; 0 is never.
    seen: AtomicU64,
    start: Instant,
}

impl Default for Notes {
    fn default() -> Self {
        Self { queue: ArrayQueue::new(256), ends: Default::default(), adding: Mutex::new(()), panic: AtomicBool::new(false), seen: AtomicU64::new(0), start: Instant::now() }
    }
}

impl Notes {
    fn now(&self) -> u64 {
        self.start.elapsed().as_millis() as u64 + 1
    }
    /// Called by the audio thread every block, before it takes notes. True if everything must be let go.
    pub fn audio_thread(&self) -> bool {
        self.seen.store(self.now(), Relaxed);
        self.panic.swap(false, Relaxed)
    }
    /// Lets every note go, those on their way too.
    fn panic(&self) {
        let _adding = self.adding.lock().unwrap_or_else(|e| e.into_inner());
        self.clear();
        self.panic.store(true, Relaxed);
    }
    fn heard(&self) -> bool {
        let seen = self.seen.load(Relaxed);
        seen != 0 && self.now().saturating_sub(seen) < 1000
    }
    /// The audio thread: every key moved since the last call.
    pub fn take(&self, mut play: impl FnMut(u8, Key)) {
        // these came after everything now in the queue, so they are read first and played last; until they are cleared no
        // note can start
        let ends = [0, 1].map(|i| self.ends[i].load(Acquire));
        while let Some((n, v)) = self.queue.pop() { play(n, v) }
        for (i, all) in ends.into_iter().enumerate() {
            let mut bits = all;
            while bits != 0 {
                play((i * 64) as u8 + bits.trailing_zeros() as u8, Key::Off);
                bits &= bits - 1;
            }
            self.ends[i].fetch_and(!all, Release);
        }
    }
    /// Forgets them.
    pub fn clear(&self) {
        self.take(|_, _| {});
    }
    /// Adds all of `on`, then `off`; or nothing, and false, if there is no room for `on`.
    fn add(&self, on: &[(u8, f32)], off: &[u8], press: &[(u8, f32)]) -> bool {
        let _adding = self.adding.lock().unwrap_or_else(|e| e.into_inner());
        let waiting = |i: usize| self.ends[i].load(Acquire) != 0;
        if !on.is_empty() && (waiting(0) || waiting(1) || self.queue.len() + on.len() > self.queue.capacity()) { return false }
        for (n, v) in on { let _ = self.queue.push((*n, Key::On(*v))); }
        // one that finds no room is dropped: the next says the same
        if !waiting(0) && !waiting(1) { for (n, v) in press { let _ = self.queue.push((*n, Key::Press(*v))); } }
        for n in off {
            if self.queue.push((*n, Key::Off)).is_err() { self.ends[*n as usize / 64].fetch_or(1 << (n % 64), Release); }
        }
        true
    }
}

pub struct Target {
    pub name: &'static str,
    pub ids: Arc<Vec<String>>,
    pub ptrs: Vec<ParamPtr>,
    /// Keeps what `ptrs` point to alive.
    pub _params: Arc<dyn Any + Send + Sync>,
    pub preset: Arc<RwLock<String>>,
    pub library: Arc<Library>,
    pub shared: Arc<Shared>,
    pub notes: Arc<Notes>,
    pub cables: Arc<Board>,
    /// What its bank has at first.
    pub sounds: &'static [&'static str],
}

// Safety: the parameters behind `ptrs` are atomics and outlive them, see `_params`.
unsafe impl Send for Target {}
unsafe impl Sync for Target {}

#[cfg(unix)]
mod socket;
#[cfg(unix)]
pub use socket::Server;

/// Never starts: Rust's library has no Unix sockets on Windows, so a synth there works without live control.
#[cfg(not(unix))]
pub struct Server;

#[cfg(not(unix))]
impl Server {
    pub fn start(_: Target) -> Option<Self> {
        None
    }
}

/// The normalised value of a switch's position with this label, or of a ratio by its first number: 4 is 4:1.
fn label(p: ParamPtr, text: &str) -> Option<f32> {
    if unsafe { p.normalized_value_to_string(0.0, true) }.ends_with(":1") { return unsafe { p.string_to_normalized_value(text) } }
    // a row of a drum pattern has 65,536 values, and none is a label
    let steps = unsafe { p.step_count() }.filter(|n| *n < 1000)?;
    let text = text.strip_suffix(".0").unwrap_or(text);
    (0..=steps).map(|k| k as f32 / steps as f32).find(|n| unsafe { p.normalized_value_to_string(*n, false) } == text)
}

/// A list of texts, empty if there is none.
fn list_of(v: &Value, what: &str) -> Result<Vec<String>, String> {
    let bad = || format!("\"{what}\" must be a list of texts");
    match v {
        Value::Null => Ok(Vec::new()),
        Value::Array(a) => a.iter().map(|t| t.as_str().map(String::from).ok_or_else(bad)).collect(),
        _ => Err(bad()),
    }
}

/// A sequence as a request gives it; none if it doesn't.
fn sequence_of(v: &Value, kind: Sequencer) -> Result<Option<Recording>, String> {
    match v {
        Value::Null => Ok(None),
        Value::String(t) => Recording::parse(t, kind).map(Some),
        _ => Err("a sequence must be a text".into()),
    }
}

type Answer = Result<Map<String, Value>, String>;

fn object(v: Value) -> Answer {
    match v { Value::Object(m) => Ok(m), _ => Err("internal".into()) }
}

impl Target {
    /// Safety, here and below: see `Target`.
    fn value(&self, i: usize) -> f32 {
        self.shared.playing(i, unsafe { self.ptrs[i].unmodulated_normalized_value() })
    }

    /// (parameter, normalised value) for each entry, or what is wrong with the first bad one.
    fn read(&self, values: &Map<String, Value>, by_label: bool) -> Result<Vec<(usize, f32)>, String> {
        values.iter().map(|(id, v)| {
            let i = self.ids.iter().position(|x| x == id).ok_or_else(|| format!("no parameter \"{id}\""))?;
            let p = self.ptrs[i];
            let bad = || unsafe {
                format!("{id} can't be {v}; it goes from {} to {}", p.normalized_value_to_string(0.0, true), p.normalized_value_to_string(1.0, true))
            };
            let n = match v {
                Value::String(s) => unsafe { p.string_to_normalized_value(s) }.ok_or_else(bad)?,
                Value::Bool(b) => *b as u8 as f32,
                // a switch's position by its label ("10"), where a label is a number, before its position number
                _ if let Some(n) = by_label.then(|| label(p, &v.to_string())).flatten() => n,
                _ => {
                    // a ratio's plain value is the share it takes off, which a script has no reason to know
                    if by_label && unsafe { p.normalized_value_to_string(0.0, true) }.ends_with(":1") { return Err(bad()) }
                    let plain = v.as_f64().ok_or_else(bad)? as f32;
                    let n = unsafe { p.preview_normalized(plain) };
                    if (unsafe { p.preview_plain(n) } - plain).abs() > 1e-2 { return Err(bad()) }
                    n
                }
            };
            if (0.0..=1.0).contains(&n) { Ok((i, n)) } else { Err(bad()) }
        }).collect()
    }

    fn play(&self, p: &Preset) -> Result<(), String> {
        if let Some(notes) = p.sequence.as_ref().or(self.shared.empty(p.partial).as_ref()) { self.shared.play_back(notes) }
        if let Some(names) = &p.sounds { self.shared.take_sounds(names) }
        self.sound(&p.name, &self.read(&p.values.iter().map(|(k, v)| (k.clone(), json!(v))).collect(), false)?, (!p.partial).then_some(&p.cables));
        Ok(())
    }
    /// Sets these parameters and cables, and all other parameters but the library's `kept` to their defaults. Without cables it is a partial sound, which
    /// leaves the rest as it is.
    fn sound(&self, name: &str, set: &[(usize, f32)], cables: Option<&Vec<Cable>>) {
        if let Some(c) = cables { self.cables.set(c) }
        let given = |i: usize| set.iter().find(|x| x.0 == i).map(|x| x.1);
        let sides = self.library.sides.filter(|_| cables.is_some()).map(|s| (s, given(s.switch), self.value(s.switch)));
        for i in 0..self.ids.len() {
            if sides.is_some_and(|(s, to, now)| s.spares(to, set.is_empty(), now, i)) { continue }
            match given(i) {
                _ if self.library.pressed.contains(&i) => self.shared.drive(i, unsafe { self.ptrs[i].default_normalized_value() }),
                Some(v) => self.shared.drive(i, v),
                None if cables.is_none() || self.library.kept.contains(&i) => {}
                None => self.shared.drive(i, unsafe { self.ptrs[i].default_normalized_value() }),
            }
        }
        if let Ok(mut p) = self.shared.pending_name.lock() { *p = Some(name.chars().take(60).collect()) }
    }

    /// The host hears of parameters only: moving one to where it is tells it that the project has changed.
    fn changed(&self) {
        self.shared.drive(0, self.value(0));
    }
    /// Cables as a request gives them; none if it doesn't.
    fn cable_list(&self, v: &Value) -> Result<Vec<Cable>, String> {
        list_of(v, "cables")?.iter().map(|c| self.cables.parse(c)).collect()
    }

    fn answer(&self, q: &Value, held: &mut Vec<u8>) -> Answer {
        let values = || q["values"].as_object().ok_or("\"values\" must be an object".to_string());
        match q["cmd"].as_str().unwrap_or("") {
            "info" => {
                let pending = self.shared.pending_name.lock().ok().and_then(|p| p.clone());
                let preset = pending.unwrap_or_else(|| self.preset.read().map(|p| p.clone()).unwrap_or_default());
                object(json!({"synth": self.name, "pid": std::process::id(), "preset": preset, "cables": !self.cables.jacks().is_empty(), "sequence": true, "sounds": self.shared.bank.is_some()}))
            }
            "get" => {
                // through text, or 0.588 would be sent as 0.5879999995231628
                let short = |v: f32| v.to_string().parse::<f64>().unwrap_or(0.0);
                let one = |i: usize| unsafe {
                    let (p, n) = (self.ptrs[i], self.value(i));
                    let mut one = json!({"id": self.ids[i], "name": p.name(), "value": short(p.preview_plain(n)), "text": p.normalized_value_to_string(n, true),
                        "default": short(p.preview_plain(p.default_normalized_value())), "min": short(p.preview_plain(0.0)), "max": short(p.preview_plain(1.0))});
                    // only for a synth of two machines: what belongs to the one that isn't picked, and what picks it
                    if let Some(s) = self.library.sides {
                        one["other"] = json!(s.of(i).is_some_and(|o| o != (self.value(s.switch) > 0.5) as usize));
                        one["picks"] = json!(s.switch == i);
                    }
                    one
                };
                object(json!({"params": (0..self.ids.len()).map(one).collect::<Vec<_>>()}))
            }
            "patches" => object(json!({"patches": self.library.all().iter().map(|p| json!({"name": p.name, "bank": p.bank})).collect::<Vec<_>>()})),
            "set" => {
                self.read(values()?, true)?.into_iter().for_each(|(i, v)| self.shared.drive(i, v));
                Ok(Map::new())
            }
            "patch" => {
                let name = q["name"].as_str().ok_or("a patch needs a \"name\"")?;
                if q["values"].is_null() {
                    let all = self.library.all();
                    let p = all.iter().find(|p| p.name.eq_ignore_ascii_case(name)).ok_or_else(|| format!("no patch \"{name}\""))?;
                    self.play(p)?;
                    return Ok(Map::new());
                }
                let set = self.read(values()?, false)?;
                let cables = self.cable_list(&q["cables"])?;
                let notes = sequence_of(&q["sequence"], self.shared.sequencer())?;
                // names of sounds it can make, or all eight as `sounds` gives them
                let whole = q["sounds"].as_str().map(Bank::parse).transpose()?;
                let sounds = if whole.is_some() { Vec::new() } else { list_of(&q["sounds"], "sounds")? };
                if let Some(n) = sounds.iter().find(|n| !n.is_empty() && !factory::NAMES.contains(&n.as_str())) { return Err(format!("no sound \"{n}\"")) }
                if let Some(notes) = &notes { self.shared.play_back(notes) }
                match (whole, &self.shared.bank) {
                    (Some(all), Some(bank)) => bank.put_all(all),
                    _ if !q["sounds"].is_null() => self.shared.take_sounds(&sounds),
                    // as a patch of the library without any
                    _ => self.shared.take_sounds(self.sounds),
                }
                self.sound(name, &set, Some(&cables));
                Ok(Map::new())
            }
            "load" => {
                let bytes = q["file"].as_str().and_then(unhex).ok_or("\"file\" must be hexadecimal digits")?;
                let loaded = match self.library.load(&bytes)? {
                    Some(p) => {
                        self.play(&p)?;
                        p.name
                    }
                    None => {
                        self.changed();
                        CARTRIDGE.into()
                    }
                };
                object(json!({"loaded": loaded}))
            }
            "cables" => {
                let plug = self.cable_list(&q["plug"])?;
                // an input, or one cable or pin with both its ends, whatever the pin's colour
                let unplug = list_of(&q["unplug"], "unplug")?.iter().map(|id| match self.cables.find(id) {
                    _ if id.contains('>') => self.cables.parse(id).map(|c| (Some(c.0), c.1)),
                    Some(i) if !self.cables.jacks()[i].out => Ok((None, i)),
                    Some(_) => Err(format!("{id} is an output; unplug the input its cable goes to")),
                    None => Err(format!("no jack \"{id}\"")),
                }).collect::<Result<Vec<_>, _>>()?;
                unplug.iter().for_each(|(o, i)| match o {
                    Some(o) if self.cables.is_matrix() => self.cables.pull(*o, *i),
                    Some(o) if self.cables.now().source(*i) != Some(*o) => {}
                    _ => self.cables.unplug(*i),
                });
                plug.iter().for_each(|c| self.cables.plug(*c));
                if !(plug.is_empty() && unplug.is_empty()) { self.changed() }
                object(json!({
                    "jacks": self.cables.jacks().iter().map(|j| json!({"id": j.id, "name": j.name, "out": j.out, "board": j.board})).collect::<Vec<_>>(),
                    "cables": self.cables.cables().into_iter().map(|c| self.cables.write(c)).collect::<Vec<_>>(),
                }))
            }
            "sequence" => {
                if let Some(notes) = sequence_of(&q["notes"], self.shared.sequencer())? {
                    self.shared.play_back(&notes);
                    self.changed();
                }
                object(json!({"notes": self.shared.recorded()}))
            }
            "sounds" => {
                let bank = self.shared.bank.as_ref().ok_or("this synth has no samples")?;
                let one = |(i, (name, cycles)): (usize, (String, u8))| json!({"slot": i + 1, "name": name, "cycles": cycles, "made": factory::get(&name).is_some_and(|s| s == bank.sound(i))});
                object(json!({"text": bank.text(), "sounds": bank.names().into_iter().enumerate().map(one).collect::<Vec<_>>(), "makes": factory::NAMES}))
            }
            "sound" => {
                let bank = self.shared.bank.as_ref().ok_or("this synth has no samples")?;
                let slot = q["slot"].as_u64().filter(|n| (1..=synth_samples::SLOTS as u64).contains(n)).ok_or("\"slot\" must be 1 to 8")? as usize - 1;
                let (sound, looped, more) = if let Some(name) = q["make"].as_str() {
                    let name = name.to_ascii_uppercase();
                    (factory::get(&name).ok_or_else(|| format!("no sound \"{name}\""))?, factory::looped(&name), json!({}))
                } else {
                    let bytes = q["file"].as_str().and_then(unhex).ok_or("a sound needs \"make\" or a \"file\" in hexadecimal digits")?;
                    let number = |k: &str| if q[k].is_null() { Ok(None) } else { q[k].as_f64().filter(|x| x.is_finite()).map(Some).ok_or_else(|| format!("\"{k}\" must be a number")) };
                    let wish = Wish { start: number("start")?.unwrap_or(0.0), end: number("end")?.unwrap_or(0.0), root: number("root")?.map(|n| n.clamp(0.0, 127.0) as f32), rate: number("rate")? };
                    let c = convert(&synth_samples::file::read(&bytes)?, q["name"].as_str().unwrap_or("SAMPLE"), &wish)?;
                    let about = json!({"rate": c.rate.round(), "root": (c.root * 100.0).round() / 100.0, "sure": c.sure, "start": c.taken.0, "end": c.taken.1});
                    (c.sound, c.looped, about)
                };
                let mut answer = object(more)?;
                answer.insert("name".into(), sound.name.clone().into());
                if let Some((at, len)) = looped { answer.insert("loop".into(), json!([at + 1, len])); }
                bank.put(slot, sound);
                for (i, v) in (self.library.looped)(slot, looped) { self.shared.drive(i, unsafe { self.ptrs[i].preview_normalized(v) }) }
                self.changed();
                Ok(answer)
            }
            "notes" => {
                let key = |v: &Value| v.as_u64().filter(|n| *n < 128).map(|n| n as u8).ok_or(format!("{v} is not a note (0 to 127)"));
                let list = |k: &str| q[k].as_array().cloned().unwrap_or_default();
                let on = list("on").iter().map(|v| {
                    let speed = v[1].as_f64().unwrap_or(0.8) as f32;
                    Ok((key(if v.is_array() { &v[0] } else { v })?, speed.clamp(0.01, 1.0)))
                }).collect::<Result<Vec<_>, String>>()?;
                let off = list("off").iter().map(key).collect::<Result<Vec<_>, _>>()?;
                let press = list("press").iter().map(|v| {
                    Ok((key(&v[0])?, v[1].as_f64().ok_or(format!("{v} is not a key and its pressure"))?.clamp(0.0, 1.0) as f32))
                }).collect::<Result<Vec<_>, String>>()?;
                if !(on.is_empty() && press.is_empty()) && !self.notes.heard() {
                    return Err("the host is not running audio through this synth; select its track or start playback".into());
                }
                // new notes first, so that a slide from one to the next is legato
                if !self.notes.add(&on, &off, &press) { return Err("too many notes at once".into()) }
                held.retain(|h| !on.iter().any(|n| n.0 == *h));
                held.extend(on.iter().map(|n| n.0));
                held.retain(|h| !off.contains(h));
                Ok(Map::new())
            }
            "panic" => {
                held.clear();
                self.notes.panic();
                Ok(Map::new())
            }
            c => Err(format!("unknown command \"{c}\"")),
        }
    }
}
