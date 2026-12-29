//! Playing from the computer's keyboard, laid out as in Logic's Musical Typing: A is C, W is C sharp, and so on up to ';'.
//! Z and X move it by an octave.

use crate::audio::Link;
use eframe::egui::{Context, Event, Key};

const KEYS: [Key; 16] = [
    Key::A, Key::W, Key::S, Key::E, Key::D, Key::F, Key::T, Key::G, Key::Y, Key::H, Key::U, Key::J, Key::K, Key::O, Key::L, Key::P,
];
const VELOCITY: u8 = 100;

pub struct Keys {
    /// The note of the A key.
    pub base: u8,
    /// What each key is playing, so that it lets go of that even after an octave change.
    held: [Option<u8>; KEYS.len()],
}

impl Default for Keys {
    fn default() -> Self {
        Self { base: 60, held: [None; KEYS.len()] }
    }
}

impl Keys {
    pub fn update(&mut self, ctx: &Context, link: &Link) {
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            match e {
                // by its place on the keyboard, whatever is printed on it
                Event::Key { key, physical_key, pressed, repeat, modifiers } => {
                    let free = !(modifiers.command || modifiers.ctrl || modifiers.alt);
                    self.key(physical_key.unwrap_or(key), pressed, free && !repeat, link);
                }
                Event::WindowFocused(false) => self.release(link),
                _ => {}
            }
        }
    }

    fn key(&mut self, key: Key, pressed: bool, fresh: bool, link: &Link) {
        if let Some(i) = KEYS.iter().position(|k| *k == key) {
            if !pressed {
                if let Some(n) = self.held[i].take() { link.send([0x80, n, 0]) }
            } else if fresh && self.held[i].is_none() {
                let n = self.base + i as u8;
                self.held[i] = Some(n);
                link.send([0x90, n, VELOCITY]);
            }
        } else if pressed && fresh {
            match key {
                Key::Z => self.base = (self.base - 12).max(24),
                Key::X => self.base = (self.base + 12).min(96),
                _ => {}
            }
        }
    }

    pub fn release(&mut self, link: &Link) {
        self.held.iter_mut().filter_map(Option::take).for_each(|n| link.send([0x80, n, 0]));
    }

    /// The octave it plays, as Logic counts them: middle C is C3.
    pub fn name(&self) -> String {
        format!("C{}", self.base / 12 - 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_lets_go_of_its_own_note_after_an_octave_change() {
        let (mut k, link) = (Keys::default(), Link::default());
        k.key(Key::A, true, true, &link);
        k.key(Key::A, true, false, &link);
        k.key(Key::X, true, true, &link);
        k.key(Key::W, true, true, &link);
        k.key(Key::A, false, true, &link);
        k.release(&link);
        k.key(Key::W, false, true, &link);
        let sent: Vec<_> = std::iter::from_fn(|| link.midi.pop()).collect();
        assert_eq!(sent, [[0x90, 60, 100], [0x90, 73, 100], [0x80, 60, 0], [0x80, 73, 0]]);
    }
}
