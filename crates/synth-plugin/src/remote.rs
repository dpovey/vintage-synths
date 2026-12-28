//! Live control from outside the host, for agents and scripts: one JSON object per line over a Unix socket in
//! `~/Library/Caches/vintage-synths`, which only this user can open. `scripts/synth` is the client.
//!
//!   {"cmd":"info"}                                  {"cmd":"get"}
//!   {"cmd":"set","values":{"cutoff":0.4}}           {"cmd":"patches"}
//!   {"cmd":"patch","name":"Warm Pad"}               or with "values": sets those, everything else to its default
//!   {"cmd":"notes","on":[[60,0.8]],"off":[64]}      {"cmd":"panic"}
//!
//! Values are plain numbers in the parameter's unit, or its text ("Half"). Answers have "ok", and "error" if false. A
//! request with a mistake in it changes nothing. Notes a client leaves on are let go when it disconnects.

use crossbeam_queue::ArrayQueue;
use nih_plug::prelude::*;
use serde_json::{Map, Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::JoinHandle;
use std::time::Instant;
use std::{any::Any, fs, net::Shutdown};
use synth_panel::Preset;
use synth_surface::Shared;

/// Notes on their way to the audio thread.
pub struct Notes {
    /// (note, velocity), velocity 0 for off.
    pub queue: ArrayQueue<(u8, f32)>,
    panic: AtomicBool,
    /// When the audio thread last looked, in ms after `start`; 0 is never.
    seen: AtomicU64,
    start: Instant,
}

impl Default for Notes {
    fn default() -> Self {
        Self { queue: ArrayQueue::new(256), panic: AtomicBool::new(false), seen: AtomicU64::new(0), start: Instant::now() }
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
    fn heard(&self) -> bool {
        let seen = self.seen.load(Relaxed);
        seen != 0 && self.now().saturating_sub(seen) < 1000
    }
    pub fn clear(&self) {
        while self.queue.pop().is_some() {}
    }
}

const MAX_LINE: u64 = 64 * 1024;
const MAX_CLIENTS: usize = 8;

pub struct Target {
    pub name: &'static str,
    pub ids: &'static [&'static str],
    pub ptrs: Vec<ParamPtr>,
    /// Keeps what `ptrs` point to alive.
    pub _params: Arc<dyn Any + Send + Sync>,
    pub preset: Arc<RwLock<String>>,
    pub presets: Arc<Vec<Preset>>,
    pub shared: Arc<Shared>,
    pub notes: Arc<Notes>,
}

// Safety: the parameters behind `ptrs` are atomics and outlive them, see `_params`.
unsafe impl Send for Target {}
unsafe impl Sync for Target {}

pub struct Server {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    clients: Arc<Mutex<Vec<(UnixStream, JoinHandle<()>)>>>,
    accept: Option<JoinHandle<()>>,
}

impl Server {
    /// None if the socket can't be made, for example in a sandboxed host: the synth then works without it.
    pub fn start(t: Target) -> Option<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(1);
        let dir = PathBuf::from(std::env::var_os("HOME")?).join("Library/Caches/vintage-synths");
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).ok()?;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).ok()?;
        let path = dir.join(format!("{}-{}-{}.sock", t.name, std::process::id(), COUNT.fetch_add(1, Relaxed)));
        let _ = fs::remove_file(&path); // a crashed process may have had our number
        let listener = UnixListener::bind(&path).ok()?;
        let (stop, clients) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(Vec::new())));
        let accept = {
            let (stop, clients, t) = (stop.clone(), clients.clone(), Arc::new(t));
            std::thread::Builder::new().name("synth-remote".into()).spawn(move || {
                for c in listener.incoming() {
                    if stop.load(Relaxed) { return }
                    let Ok(c) = c else { continue };
                    let Ok(mut list) = clients.lock() else { return };
                    list.retain(|(_, h): &(UnixStream, JoinHandle<()>)| !h.is_finished());
                    if list.len() >= MAX_CLIENTS { continue }
                    let (Ok(ours), t) = (c.try_clone(), t.clone()) else { continue };
                    if let Ok(h) = std::thread::Builder::new().name("synth-client".into()).spawn(move || serve(c, &t)) {
                        list.push((ours, h));
                    }
                }
            })
        };
        Some(Self { path, stop, clients, accept: Some(accept.ok()?) })
    }
}

impl Drop for Server {
    /// Ends every thread: the host may unload this code next.
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        let woken = UnixStream::connect(&self.path).is_ok();
        let _ = fs::remove_file(&self.path);
        // if the socket file is gone the thread can't be woken, and waiting for it would hang the host
        if let (true, Some(a)) = (woken, self.accept.take()) { let _ = a.join(); }
        if let Ok(mut list) = self.clients.lock() {
            for (c, h) in list.drain(..) {
                let _ = c.shutdown(Shutdown::Both);
                let _ = h.join();
            }
        }
    }
}

fn serve(c: UnixStream, t: &Target) {
    let Ok(mut out) = c.try_clone() else { return };
    let mut lines = BufReader::new(c);
    let mut held = Vec::new();
    loop {
        let mut line = String::new();
        match (&mut lines).take(MAX_LINE).read_line(&mut line) {
            Ok(n) if n > 0 && line.ends_with('\n') => {}
            Ok(0) => break,
            _ => {
                let _ = writeln!(out, "{}", json!({"ok": false, "error": "a request is one line of UTF-8 under 64 KB"}));
                break;
            }
        }
        let answer = match serde_json::from_str(&line).map_err(|e| e.to_string()).and_then(|q: Value| t.answer(&q, &mut held)) {
            Ok(mut m) => {
                m.insert("ok".into(), true.into());
                m
            }
            Err(e) => Map::from_iter([("ok".to_string(), false.into()), ("error".to_string(), e.into())]),
        };
        if writeln!(out, "{}", Value::Object(answer)).is_err() { break }
    }
    held.iter().for_each(|n| { t.notes.queue.push((*n, 0.0)).ok(); });
    let _ = out.shutdown(Shutdown::Both); // `Server` has a copy, which would keep it open
}

/// The normalised value of a switch's position with this label.
fn label(p: ParamPtr, text: &str) -> Option<f32> {
    let steps = unsafe { p.step_count() }?;
    let text = text.strip_suffix(".0").unwrap_or(text);
    (0..=steps).map(|k| k as f32 / steps as f32).find(|n| unsafe { p.normalized_value_to_string(*n, false) } == text)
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
                    let plain = v.as_f64().ok_or_else(bad)? as f32;
                    let n = unsafe { p.preview_normalized(plain) };
                    if (unsafe { p.preview_plain(n) } - plain).abs() > 1e-2 { return Err(bad()) }
                    n
                }
            };
            if (0.0..=1.0).contains(&n) { Ok((i, n)) } else { Err(bad()) }
        }).collect()
    }

    fn answer(&self, q: &Value, held: &mut Vec<u8>) -> Answer {
        let values = || q["values"].as_object().ok_or("\"values\" must be an object".to_string());
        match q["cmd"].as_str().unwrap_or("") {
            "info" => {
                let pending = self.shared.pending_name.lock().ok().and_then(|p| p.clone());
                let preset = pending.unwrap_or_else(|| self.preset.read().map(|p| p.clone()).unwrap_or_default());
                object(json!({"synth": self.name, "pid": std::process::id(), "preset": preset}))
            }
            "get" => {
                // through text, or 0.588 would be sent as 0.5879999995231628
                let short = |v: f32| v.to_string().parse::<f64>().unwrap_or(0.0);
                let one = |i: usize| unsafe {
                    let (p, n) = (self.ptrs[i], self.value(i));
                    json!({"id": self.ids[i], "name": p.name(), "value": short(p.preview_plain(n)), "text": p.normalized_value_to_string(n, true),
                        "default": short(p.preview_plain(p.default_normalized_value())), "min": short(p.preview_plain(0.0)), "max": short(p.preview_plain(1.0))})
                };
                object(json!({"params": (0..self.ids.len()).map(one).collect::<Vec<_>>()}))
            }
            "patches" => object(json!({"patches": self.presets.iter().map(|p| json!({"name": p.name, "bank": p.bank})).collect::<Vec<_>>()})),
            "set" => {
                self.read(values()?, true)?.into_iter().for_each(|(i, v)| self.shared.drive(i, v));
                Ok(Map::new())
            }
            "patch" => {
                let mut name = q["name"].as_str().ok_or("a patch needs a \"name\"")?;
                let set = if q["values"].is_null() {
                    let p = self.presets.iter().find(|p| p.name.eq_ignore_ascii_case(name)).ok_or_else(|| format!("no patch \"{name}\""))?;
                    name = &p.name;
                    self.read(&p.values.iter().map(|(k, v)| (k.clone(), json!(v))).collect(), false)?
                } else {
                    self.read(values()?, false)?
                };
                for i in 0..self.ids.len() {
                    let v = set.iter().find(|x| x.0 == i).map_or_else(|| unsafe { self.ptrs[i].default_normalized_value() }, |x| x.1);
                    self.shared.drive(i, v);
                }
                if let Ok(mut p) = self.shared.pending_name.lock() { *p = Some(name.chars().take(60).collect()) }
                Ok(Map::new())
            }
            "notes" => {
                let key = |v: &Value| v.as_u64().filter(|n| *n < 128).map(|n| n as u8).ok_or(format!("{v} is not a note (0 to 127)"));
                let list = |k: &str| q[k].as_array().cloned().unwrap_or_default();
                let on = list("on").iter().map(|v| {
                    let speed = v[1].as_f64().unwrap_or(0.8) as f32;
                    Ok((key(if v.is_array() { &v[0] } else { v })?, speed.clamp(0.01, 1.0)))
                }).collect::<Result<Vec<_>, String>>()?;
                let off = list("off").iter().map(key).collect::<Result<Vec<_>, _>>()?;
                if !on.is_empty() && !self.notes.heard() {
                    return Err("the host is not running audio through this synth; select its track or start playback".into());
                }
                let queue = &self.notes.queue;
                if queue.len() + on.len() + off.len() > queue.capacity() { return Err("too many notes at once".into()) }
                // new notes first, so that a slide from one to the next is legato
                for (n, v) in on {
                    held.retain(|h| *h != n);
                    held.push(n);
                    let _ = queue.push((n, v));
                }
                for n in off {
                    held.retain(|h| *h != n);
                    let _ = queue.push((n, 0.0));
                }
                Ok(Map::new())
            }
            "panic" => {
                held.clear();
                self.notes.clear();
                self.notes.panic.store(true, Relaxed);
                Ok(Map::new())
            }
            c => Err(format!("unknown command \"{c}\"")),
        }
    }
}
