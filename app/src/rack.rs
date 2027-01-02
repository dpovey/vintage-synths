//! Everything but the window: which synth is on, the sound output, the keyboards, and keeping it all between runs.

use crate::audio::{Audio, Sound};
use crate::clap::{Face, Synth};
use crate::midi::Midi;
use crate::settings::{Settings, Store};
use crate::synths::{self, Entry};
use std::time::{Duration, Instant};

pub struct Playing {
    pub entry: &'static Entry,
    /// Valid while the audio side has the synth: `Rack` drops both together.
    pub face: Face,
    saved: Vec<u8>,
}

pub struct Rack {
    store: Store,
    pub settings: Settings,
    kept: Settings,
    pub audio: Audio,
    pub midi: Midi,
    pub playing: Option<Playing>,
    scanned: Option<Instant>,
    /// The settings can't be written.
    pub unsaved: Option<String>,
    /// States of synths taken off that couldn't be written yet.
    waiting: Vec<(&'static str, Vec<u8>)>,
    /// A synth's saved settings couldn't be read.
    pub damaged: Option<String>,
}

impl Rack {
    /// Main thread, as for all of it.
    pub fn new(store: Store, sound: Sound) -> Self {
        let settings = store.settings();
        let audio = Audio::new(sound, settings.device.clone(), settings.buffer, settings.input.clone(), settings.channel);
        let midi = Midi::new(audio.link.clone());
        let mut r = Self { store, kept: settings.clone(), settings, audio, midi, playing: None, scanned: None, unsaved: None, waiting: Vec::new(), damaged: None };
        if let Some(e) = r.settings.synth.as_deref().and_then(synths::find) { r.pick(e) }
        r
    }

    /// Puts this synth on, as it was last left. The panel is for the window to open.
    pub fn pick(&mut self, entry: &'static Entry) {
        self.stop();
        let synth = Synth::new(&entry.synth);
        let face = synth.face();
        let waiting = self.waiting.iter().find(|w| w.0 == entry.kept()).map(|w| w.1.clone());
        if let Some(state) = waiting.or_else(|| self.store.synth(entry.kept())) && !face.load(&state) {
            let kept = self.store.set_aside(entry.kept()).map_or(String::new(), |f| format!(" They are kept as {f}."));
            self.damaged = Some(format!("{}'s settings can't be read, so it has its defaults.{kept}", entry.synth.name));
        }
        self.playing = Some(Playing { entry, saved: face.save(), face });
        self.audio.put(synth);
        self.settings.synth = Some(entry.kept().into());
        self.keep();
    }

    /// Takes the synth off, with its panel, and keeps its settings.
    pub fn stop(&mut self) {
        let Some(p) = &self.playing else { return };
        p.face.close();
        let synth = self.audio.take();
        self.keep(); // now that the last changes made on the panel have reached it
        if let Some(p) = &self.playing && p.face.save() != p.saved { self.waiting.push((p.entry.kept(), p.face.save())) }
        self.playing = None;
        drop(synth);
    }

    /// Writes what has changed since the last time.
    pub fn keep(&mut self) {
        let mut done = Ok(());
        self.waiting.retain(|(id, state)| {
            let r = self.store.keep_synth(id, state);
            let failed = r.is_err();
            if failed { done = r }
            failed
        });
        if let Some(p) = &mut self.playing {
            let now = p.face.save();
            if now != p.saved && !now.is_empty() {
                self.waiting.retain(|w| w.0 != p.entry.kept());
                done = self.store.keep_synth(p.entry.kept(), &now);
                if done.is_ok() { p.saved = now }
            }
        }
        if done.is_ok() && self.settings != self.kept {
            done = self.store.keep(&self.settings);
            if done.is_ok() { self.kept = self.settings.clone() }
        }
        self.unsaved = done.err().map(|e| format!("Settings can't be saved: {e}"));
    }

    /// Call it often.
    pub fn tick(&mut self) {
        if let Some(p) = &self.playing { p.face.tick() }
        self.audio.tick();
        if self.scanned.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            self.scanned = Some(Instant::now());
            self.midi.scan(&self.settings.midi_off);
            self.keep();
        }
    }

    pub fn choose_output(&mut self, device: Option<String>, buffer: u32) {
        (self.settings.device, self.settings.buffer) = (device.clone(), buffer);
        self.audio.choose(device, buffer);
    }

    pub fn choose_input(&mut self, input: Option<String>, channel: u32) {
        (self.settings.input, self.settings.channel) = (input.clone(), channel);
        self.audio.choose_input(input, channel);
    }

    /// To every keyboard there is or will be, or to none of those that are connected.
    pub fn listen_to_all(&mut self, on: bool) {
        self.settings.midi_off = if on { Vec::new() } else { self.midi.keyboards.iter().map(|k| k.name.clone()).collect() };
        self.midi.scan(&self.settings.midi_off);
    }

    pub fn listen(&mut self, keyboard: &str, on: bool) {
        self.settings.midi_off.retain(|k| k != keyboard);
        if !on { self.settings.midi_off.push(keyboard.into()) }
        self.midi.scan(&self.settings.midi_off);
    }

    /// Seconds from a key to its sound, if the device says.
    pub fn delay(&self) -> Option<f32> {
        self.audio.delay(self.playing.as_ref().map_or(0, |p| p.face.latency()))
    }
}

/// What the keyboards' menu says when it is closed: `all` that are connected, and those not listened to.
pub fn heard<'a>(all: &[&'a str], off: &[String]) -> std::borrow::Cow<'a, str> {
    let on: Vec<&str> = all.iter().copied().filter(|k| !off.iter().any(|o| o == k)).collect();
    match on[..] {
        _ if all.is_empty() => "None connected".into(),
        _ if on.len() == all.len() && off.is_empty() => "All keyboards".into(),
        [] => "No keyboard".into(),
        [one] => one.into(),
        _ => format!("{} of {} keyboards", on.len(), all.len()).into(),
    }
}

impl Drop for Rack {
    fn drop(&mut self) {
        self.stop();
        self.keep();
    }
}

#[cfg(test)]
mod tests;
