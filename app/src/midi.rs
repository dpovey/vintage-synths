//! MIDI in: every keyboard that is connected, now or later, except those turned off. Each message goes to the audio thread as
//! it comes, whole: notes, bend, wheel, pedal, controls and both kinds of aftertouch.

use crate::audio::Link;
use midir::{Ignore, MidiInput, MidiInputConnection};
use std::sync::Arc;

pub struct Keyboard {
    id: String,
    pub name: String,
    /// None if it is turned off, or if another program has it to itself (Windows).
    open: Option<MidiInputConnection<()>>,
}

pub struct Midi {
    link: Arc<Link>,
    /// Lists what is there. Made once: on a Mac the list is only kept up to date for a client that lives.
    list: Option<MidiInput>,
    pub keyboards: Vec<Keyboard>,
}

impl Midi {
    /// Main thread: on a Mac, news of keyboards arrives through its run loop.
    pub fn new(link: Arc<Link>) -> Self {
        Self { link, list: MidiInput::new("Vintage Synths").ok(), keyboards: Vec::new() }
    }

    /// Call it about once a second: `off` names the keyboards not to listen to.
    pub fn scan(&mut self, off: &[String]) {
        let Some(list) = &self.list else { return };
        let ports: Vec<_> = list.ports().into_iter().map(|p| (p.id(), list.port_name(&p).unwrap_or_default(), p)).collect();
        let count = self.keyboards.len();
        self.keyboards.retain(|k| ports.iter().any(|p| p.0 == k.id));
        // whatever a keyboard held when it went, nothing else would let go
        if self.keyboards.len() < count { self.link.release() }
        for (id, name, port) in ports {
            let at = self.keyboards.iter().position(|k| k.id == id).unwrap_or_else(|| {
                self.keyboards.push(Keyboard { id, name: name.clone(), open: None });
                self.keyboards.len() - 1
            });
            let k = &mut self.keyboards[at];
            k.name = name;
            if off.contains(&k.name) {
                if k.open.take().is_some() { self.link.release() }
            } else if k.open.is_none() {
                k.open = connect(&port, self.link.clone());
            }
        }
    }

    pub fn listening(&self) -> usize {
        self.keyboards.iter().filter(|k| k.open.is_some()).count()
    }
}

fn connect(port: &midir::MidiInputPort, link: Arc<Link>) -> Option<MidiInputConnection<()>> {
    let mut input = MidiInput::new("Vintage Synths").ok()?;
    input.ignore(Ignore::All); // clock, active sensing and system exclusive
    let pass = move |_: u64, m: &[u8], _: &mut ()| {
        if let [status @ 0x80..=0xEF, a, rest @ ..] = m { link.send([*status, *a, rest.first().copied().unwrap_or(0)]) }
    };
    input.connect(port, "keys", pass, ()).ok()
}
