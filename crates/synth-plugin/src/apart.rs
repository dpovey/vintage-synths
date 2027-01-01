//! A synth whose panel and engine have no memory in common: each half is a whole `Synth`, and they keep each other up to date with messages. In a
//! browser they are apart, because sound has a thread of its own there. Nothing here knows of browsers: whatever carries numbers will do.
//!
//! `Message`s go both ways, in the order things happened. Besides them the engine gives a report, which is all that it shows (`Shared::report`).

use super::*;
use nih_plug_egui::egui;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use synth_surface::mirror::{Mirror, Mirrored};
pub use synth_surface::REPORT;

/// What one half tells the other: a kind, which one, and a value; a value of 64 bits has its upper half last.
pub type Message = [u32; 4];
mod kind {
    /// A parameter's number and its value, 0..1.
    pub const PARAM: u32 = 0;
    /// Three bytes, the first lowest.
    pub const MIDI: u32 = 1;
    /// The key that the mouse holds, and how hard.
    pub const KEY: u32 = 2;
    pub const PAD: u32 = 3;
    pub const WHEEL: u32 = 4;
    /// Where the mouse is on it, or NaN; how hard comes first.
    pub const RIBBON: u32 = 5;
    pub const RIBBON_PRESS: u32 = 6;
    /// A cell of the cables, and from here on of the others in `Mirrors`.
    pub const CELL: u32 = 8;
}
fn number(kind: u32, i: usize, v: f32) -> Message { [kind, i as u32, v.to_bits(), 0] }
fn midi(bytes: [u8; 3]) -> Message { [kind::MIDI, 0, u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]), 0] }

const SEQUENCE: usize = 1;
/// What a project keeps besides the parameters, and either half may change: the cables, the sequence and the sounds.
struct Mirrors([Option<Mirror>; 3]);
impl Mirrors {
    fn new<I: Instrument>(s: &Synth<I>) -> Self { Self([0, 1, 2].map(|i| Self::of(s, i).map(Mirror::new))) }
    fn of<I: Instrument>(s: &Synth<I>, which: usize) -> Option<&dyn Mirrored> {
        match which {
            0 => Some(&*s.params.cables.0),
            SEQUENCE => Some(s.shared.sequence()),
            2 => s.shared.bank.as_ref().map(|b| &**b as &dyn Mirrored),
            _ => None,
        }
    }
    fn news<I: Instrument>(&mut self, s: &Synth<I>, which: usize, mut say: impl FnMut(Message)) {
        if let (Some(m), Some(of)) = (&mut self.0[which], Self::of(s, which)) { m.news(of, |i, v| say([kind::CELL + which as u32, i, v as u32, (v >> 32) as u32])) }
    }
    fn hear<I: Instrument>(&mut self, s: &Synth<I>, [what, i, low, high]: Message) {
        let which = what.wrapping_sub(kind::CELL) as usize;
        if let (Some(Some(m)), Some(of)) = (self.0.get_mut(which), Self::of(s, which)) { m.hear(of, i as usize, low as u64 | (high as u64) << 32) }
    }
}

pub(crate) struct Host<'a> {
    pub events: &'a mut VecDeque<NoteEvent<()>>,
    pub transport: &'a nih_plug::prelude::Transport,
}
impl<I: Instrument> InitContext<Synth<I>> for Host<'_> {
    fn plugin_api(&self) -> PluginApi { PluginApi::Clap }
    fn execute(&self, _: ()) {}
    fn set_latency_samples(&self, _: u32) {}
    fn set_current_voice_capacity(&self, _: u32) {}
}
impl<I: Instrument> ProcessContext<Synth<I>> for Host<'_> {
    fn plugin_api(&self) -> PluginApi { PluginApi::Clap }
    fn execute_background(&self, _: ()) {}
    fn execute_gui(&self, _: ()) {}
    fn transport(&self) -> &nih_plug::prelude::Transport { self.transport }
    fn next_event(&mut self) -> Option<NoteEvent<()>> { self.events.pop_front() }
    fn send_event(&mut self, _: NoteEvent<()>) {}
    fn set_latency_samples(&self, _: u32) {}
    fn set_current_voice_capacity(&self, _: u32) {}
}

/// The half that sounds, whatever the synth.
pub trait Plays {
    fn hear(&mut self, m: Message);
    /// At most as many samples as `apart::RUN`.
    fn render(&mut self, left: &mut [f32], right: &mut [f32]);
    fn report(&self, to: &mut [u32; REPORT]);
    /// What the panel is to hear since this was last asked: what the engine has recorded.
    fn news(&mut self, say: &mut dyn FnMut(Message));
}
pub const RUN: usize = 1024;

pub struct Player<I: Instrument> {
    synth: Synth<I>,
    events: VecDeque<NoteEvent<()>>,
    transport: nih_plug::prelude::Transport,
    mirrors: Mirrors,
    /// What the mouse did to keys, pads and the ribbon, and the engine hasn't seen yet: it looks once for each `render`, and a quick click is two things.
    mouse: VecDeque<Message>,
}
impl<I: Instrument> Player<I> {
    /// None at a sample rate that no synth plays at.
    pub fn new(sample_rate: f32) -> Option<Self> {
        let mut synth = Synth::<I>::default();
        // the panel is always there: it says itself when the mouse lets go
        synth.params.size.set_open(true);
        let mut events = VecDeque::with_capacity(256);
        let transport = nih_plug::prelude::Transport::new(sample_rate);
        let config = BufferConfig { sample_rate, min_buffer_size: None, max_buffer_size: RUN as u32, process_mode: ProcessMode::Realtime };
        if !synth.initialize(&Synth::<I>::AUDIO_IO_LAYOUTS[0], &config, &mut Host { events: &mut events, transport: &transport }) { return None }
        // the panel's half knows what the controllers move, and sends what comes of it
        synth.shared.clear_bindings();
        synth.reset();
        let mirrors = Mirrors::new(&synth);
        Some(Self { synth, events, transport, mirrors, mouse: VecDeque::with_capacity(256) })
    }
}
impl<I: Instrument> Player<I> {
    fn touch(&self, [what, i, v, _]: Message) {
        let sh = &self.synth.shared;
        let v = f32::from_bits(v);
        match what {
            kind::KEY => {
                sh.panel_hard.store(v.to_bits(), Relaxed);
                sh.panel_note.store(i as u8, Relaxed);
            }
            kind::PAD => sh.panel_pad.store(i as u16, Relaxed),
            kind::RIBBON => sh.touch_ribbon(Some(v).filter(|v| !v.is_nan())),
            _ => sh.press_ribbon(v),
        }
    }
}
impl<I: Instrument> Plays for Player<I> {
    fn hear(&mut self, m: Message) {
        let [what, i, v, _] = m;
        match what {
            // Safety: the pointers are to what the synth owns
            kind::PARAM => if let Some(p) = self.synth.ptrs.get(i as usize) { unsafe { p.set_normalized_value(f32::from_bits(v)); } },
            kind::MIDI => if let Ok(e) = NoteEvent::from_midi(0, &v.to_le_bytes()[..3]) { self.events.push_back(e) },
            kind::WHEEL => self.synth.shared.move_wheel(i as usize & 1, f32::from_bits(v)),
            kind::KEY | kind::PAD | kind::RIBBON | kind::RIBBON_PRESS => self.mouse.push_back(m),
            _ => self.mirrors.hear(&self.synth, m),
        }
    }
    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len()).min(RUN);
        let (left, right) = (&mut left[..n], &mut right[..n]);
        let mut done = 0u32;
        while let Some(m) = self.mouse.pop_front_if(|m| done >> m[0] & 1 == 0) {
            done |= 1 << m[0];
            self.touch(m);
        }
        // an effect finds what it is to work on where its sound goes; nothing comes in here yet
        left.fill(0.0);
        right.fill(0.0);
        let mut buffer = Buffer::default();
        // Safety: both are `n` long and outlive the buffer
        unsafe { buffer.set_slices(n, |s| *s = vec![left, right]) }
        let mut aux = AuxiliaryBuffers { inputs: &mut [], outputs: &mut [] };
        self.synth.process(&mut buffer, &mut aux, &mut Host { events: &mut self.events, transport: &self.transport });
    }
    fn report(&self, to: &mut [u32; REPORT]) { self.synth.shared.report(to) }
    fn news(&mut self, say: &mut dyn FnMut(Message)) { self.mirrors.news(&self.synth, SEQUENCE, say) }
}

/// The host of the half with the panel: it sets the parameters itself, and keeps what is to be sent.
struct Setter {
    numbers: HashMap<ParamPtr, usize>,
    out: Mutex<Vec<Message>>,
}
impl GuiContext for Setter {
    fn plugin_api(&self) -> PluginApi { PluginApi::Clap }
    fn request_resize(&self) -> bool { false }
    unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {}
    unsafe fn raw_set_parameter_normalized(&self, p: ParamPtr, v: f32) {
        let Some(i) = self.numbers.get(&p).filter(|_| v.is_finite()) else { return };
        unsafe { p.set_normalized_value(v) };
        if let Ok(mut out) = self.out.lock() { out.push(number(kind::PARAM, *i, v)) }
    }
    unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {}
    fn get_state(&self) -> PluginState { PluginState { version: String::new(), params: Default::default(), fields: Default::default() } }
    fn set_state(&self, _: PluginState) {}
}

/// The half that is seen, whatever the synth.
pub trait Shows {
    /// The panel's size at its usual scale.
    fn size(&self) -> (u32, u32);
    fn dress(&self, ctx: &egui::Context);
    /// Once for each picture, inside a pass of egui's. `Canvas::show` says when it draws nothing.
    fn show(&mut self, ctx: &egui::Context);
    /// From a keyboard. What moves a control here isn't sent on; the parameter is.
    fn midi(&mut self, bytes: [u8; 3]);
    fn follow(&mut self, report: &[u32; REPORT]);
    fn hear(&mut self, m: Message);
    /// What the engine is to hear, since this was last asked.
    fn messages(&mut self) -> Vec<Message>;
    /// There is a new engine, as it is made: the next `messages` tell it everything.
    fn afresh(&mut self);
    /// No engine runs: keeps for it only how things are in the end, and no note that began.
    fn wait(&mut self);
}

pub struct Face<I: Instrument> {
    synth: Synth<I>,
    canvas: synth_panel::Canvas<Saved<I::Params>>,
    host: Setter,
    mirrors: Mirrors,
    /// What the engine was last told of the mouse.
    told: (u8, u16, u32),
    /// For how many reports the mouse's wheel counts for more than the engine's, which hasn't heard of it yet.
    ahead: u8,
}
impl<I: Instrument> Default for Face<I> {
    fn default() -> Self {
        let synth = Synth::<I>::default();
        synth.params.size.set_open(true);
        // no songs here: a keyboard's volume slider is the synth's volume
        synth.load_bindings(true);
        synth.library.restore();
        let numbers = synth.ptrs.iter().enumerate().map(|(i, p)| (*p, i)).collect();
        let canvas = synth_panel::Canvas::new(synth.panel_editor());
        let mirrors = Mirrors::new(&synth);
        Self { canvas, host: Setter { numbers, out: Mutex::default() }, mirrors, told: (0xff, synth_surface::NO_PARAM, f32::NAN.to_bits()), ahead: 0, synth }
    }
}
impl<I: Instrument> Face<I> {
    /// What its panel changes, for tests that have no mouse.
    pub fn shared(&self) -> &Arc<Shared> { &self.synth.shared }
    /// The same for the knobs, as if one was turned to 0..1.
    pub fn turn(&self, i: usize, v: f32) { unsafe { self.host.raw_set_parameter_normalized(self.synth.ptrs[i], v) } }
    pub fn keep(&self, messages: Vec<Message>) { messages.into_iter().for_each(|m| self.send(m)) }
    pub fn mouse_messages(&mut self) -> Vec<Message> {
        self.mouse();
        self.messages()
    }
    fn send(&self, m: Message) {
        if let Ok(mut out) = self.host.out.lock() { out.push(m) }
    }
    /// What the panel has left in `Shared` for the engine.
    fn mouse(&mut self) {
        let sh = self.synth.shared.clone();
        let now = (sh.panel_note.load(Relaxed), sh.panel_pad.load(Relaxed), sh.ribbon().unwrap_or(f32::NAN).to_bits());
        let was = std::mem::replace(&mut self.told, now);
        if now.1 != was.1 { self.send(number(kind::PAD, now.1 as usize, 0.0)) }
        if now.0 != was.0 { self.send(number(kind::KEY, now.0 as usize, f32::from_bits(sh.panel_hard.load(Relaxed)))) }
        if !f32::from_bits(now.2).is_nan() { self.send(number(kind::RIBBON_PRESS, 0, sh.ribbon_press())) }
        if now.2 != was.2 { self.send(number(kind::RIBBON, 0, f32::from_bits(now.2))) }
        for i in 0..2 {
            if let Some(v) = sh.take_wheel(i) {
                self.send(number(kind::WHEEL, i, v));
                self.ahead = 12;
            }
        }
    }
}
impl<I: Instrument> Shows for Face<I> {
    fn size(&self) -> (u32, u32) { I::panel().size }
    fn dress(&self, ctx: &egui::Context) { synth_panel::Canvas::<Saved<I::Params>>::dress(ctx) }
    fn show(&mut self, ctx: &egui::Context) {
        self.canvas.show(ctx, &ParamSetter::new(&self.host));
        self.mouse();
    }
    fn midi(&mut self, bytes: [u8; 3]) {
        if let Ok(NoteEvent::<()>::MidiCC { channel, cc, value, .. }) = NoteEvent::from_midi(0, &bytes) {
            let Synth { surface, shared, ptrs, .. } = &mut self.synth;
            // as the audio thread does before each block: what the panel has sent on since is no move any more. Safety: see `Synth`'s `Send`
            for (i, p) in ptrs.iter().enumerate() { surface.value(shared, i, unsafe { p.unmodulated_normalized_value() }); }
            if surface.cc(shared, channel, cc, value, |i| unsafe { ptrs[i].unmodulated_normalized_value() }, |i| unsafe { ptrs[i].step_count() }) { return }
            // while the mouse pushes the bender this is where it will rest, as the engine does it in a plug-in
            if cc == 1 && shared.rest_modulation(value) { return }
            if cc == 121 { shared.rest_modulation(0.0); }
        }
        self.send(midi(bytes));
    }
    fn follow(&mut self, report: &[u32; REPORT]) {
        self.synth.shared.follow(report, self.ahead == 0);
        self.ahead = self.ahead.saturating_sub(1);
    }
    fn hear(&mut self, m: Message) { self.mirrors.hear(&self.synth, m) }
    fn messages(&mut self) -> Vec<Message> {
        let mut out = self.host.out.lock().map(|mut o| std::mem::take(&mut *o)).unwrap_or_default();
        for which in 0..3 { self.mirrors.news(&self.synth, which, |m| out.push(m)) }
        out
    }
    fn afresh(&mut self) {
        self.mirrors = Mirrors::new(&Synth::<I>::default());
        // its version doesn't tell of one that was recorded
        if !self.synth.shared.score.is_empty() { self.synth.shared.score.again() }
        // Safety: see `Synth`'s `Send`
        let all: Vec<Message> = self.synth.ptrs.iter().enumerate().map(|(i, p)| number(kind::PARAM, i, unsafe { p.unmodulated_normalized_value() })).collect();
        if let Ok(mut out) = self.host.out.lock() { out.splice(0..0, all); }
    }
    fn wait(&mut self) {
        let Ok(mut out) = self.host.out.lock() else { return };
        let mut seen = std::collections::HashSet::new();
        let mut last: Vec<Message> = out.drain(..).rev().filter(|m| {
            let [a, b, c, _] = m[2].to_le_bytes();
            // the mouse is at one key, pad or place
            if m[0] != kind::MIDI { return seen.insert((m[0], if matches!(m[0], kind::PARAM | kind::WHEEL) { m[1] } else { 0 })) }
            // a note's end may be of one that began before
            let begins = a >> 4 == 9 && c > 0;
            !begins && seen.insert((kind::MIDI, (a as u32) << 8 | if a >> 4 < 0xc { b as u32 } else { 0 }))
        }).collect();
        last.reverse();
        *out = last;
    }
}

/// Makes either half of a synth, for a program that isn't a plug-in.
#[derive(Clone, Copy)]
pub struct Halves {
    pub player: fn(sample_rate: f32) -> Option<Box<dyn Plays>>,
    pub face: fn() -> Box<dyn Shows>,
}
impl Halves {
    pub const fn new<I: Instrument>() -> Self {
        Self {
            player: |sr| Some(Box::new(Player::<I>::new(sr)?)),
            face: || Box::new(Face::<I>::default()),
        }
    }
}
