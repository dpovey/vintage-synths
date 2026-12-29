//! The patches a synth offers: its own, and for a synth that reads the original's patch files a cartridge of voices that
//! belongs to the project.

use std::sync::{Arc, RwLock};
use synth_surface::{Recording, Sides, cables::Cable};

pub type Values = Vec<(String, f32)>;

pub struct Preset {
    pub name: String,
    pub bank: String,
    /// What it is after, for the foot of the preset list; may be empty.
    pub about: String,
    /// (parameter id, plain value).
    pub values: Values,
    /// Patch cables or pins, by the numbers of the instrument's jacks. All others are taken out, unless it is `partial`.
    pub cables: Vec<Cable>,
    /// For the synth's own sequencer. Without one, what was recorded stays.
    pub sequence: Option<Recording>,
    /// For a synth with a bank of samples: the names of its sounds, for `Shared::take_sounds`. Without them the bank stays.
    pub sounds: Option<Vec<String>>,
    /// Parameters not listed keep their values, instead of going to their defaults.
    pub partial: bool,
}

/// A sound as a patch file has it.
#[derive(Clone)]
pub struct Sound {
    pub name: String,
    pub values: Values,
}
pub enum Loaded {
    Cartridge(Vec<Sound>),
    Sound(Sound),
}
/// How a synth reads and writes patch files that are not this project's own.
pub struct Files {
    pub extension: &'static str,
    /// Voices on a cartridge.
    pub slots: usize,
    /// Must stand up to any bytes at all.
    pub read: fn(&[u8]) -> Result<Loaded, String>,
    pub write: fn(&[Sound]) -> Vec<u8>,
}
/// Longer files are not even read.
pub const LONGEST: u64 = 1 << 20;
pub const CARTRIDGE: &str = "cartridge";

pub struct Library {
    own: Vec<Arc<Preset>>,
    all: RwLock<Arc<Vec<Arc<Preset>>>>,
    pub files: Option<&'static Files>,
    /// Parameters that a patch leaves alone unless it names them.
    pub kept: &'static [usize],
    /// For two machines in one synth.
    pub sides: Option<&'static Sides>,
    /// Switches that only a press turns on: a patch and a project turn them off, whatever they say.
    pub pressed: &'static [usize],
    /// What to set when a sound comes into this slot, with its loop's first segment and length if it has one: (parameter, plain value).
    pub looped: fn(usize, Option<(usize, usize)>) -> Vec<(usize, f32)>,
    /// The cartridge's file in hexadecimal digits, as the project saves it; empty for none.
    saved: Arc<RwLock<String>>,
}

impl Library {
    pub fn new(own: Vec<Preset>, files: Option<&'static Files>, saved: Arc<RwLock<String>>) -> Self {
        let own: Vec<_> = own.into_iter().map(Arc::new).collect();
        Self { all: RwLock::new(Arc::new(own.clone())), own, files, kept: &[], sides: None, pressed: &[], looped: |_, _| Vec::new(), saved }
    }
    /// The synth's own patches, then the cartridge's.
    pub fn all(&self) -> Arc<Vec<Arc<Preset>>> {
        self.all.read().map(|a| a.clone()).unwrap_or_default()
    }
    pub fn own(&self) -> &[Arc<Preset>] {
        &self.own
    }

    /// Takes a patch file: a cartridge goes in, and a single sound comes back to be played.
    pub fn load(&self, file: &[u8]) -> Result<Option<Preset>, String> {
        let files = self.files.ok_or("this synth has no patch files of that kind")?;
        match (files.read)(file)? {
            Loaded::Sound(s) => Ok(Some(preset(s, String::new()))),
            Loaded::Cartridge(sounds) => {
                self.insert(files, sounds);
                Ok(None)
            }
        }
    }
    fn insert(&self, files: &Files, sounds: Vec<Sound>) {
        if let Ok(mut s) = self.saved.write() { *s = hex(&(files.write)(&sounds)) }
        self.offer(sounds);
    }
    fn offer(&self, sounds: Vec<Sound>) {
        let mut all = self.own.clone();
        all.extend(sounds.into_iter().enumerate().map(|(i, s)| Arc::new(preset(s, format!("C{:02} ", i + 1)))));
        if let Ok(mut a) = self.all.write() { *a = Arc::new(all) }
    }
    fn cartridge(&self) -> Option<Vec<Sound>> {
        let bytes = unhex(&self.saved.read().ok()?)?;
        match (self.files?.read)(&bytes).ok()? { Loaded::Cartridge(c) => Some(c), Loaded::Sound(_) => None }
    }
    /// Puts back the cartridge that a project was saved with. What it says is trusted no more than a file.
    pub fn restore(&self) {
        self.offer(self.cartridge().unwrap_or_default());
    }
    /// Writes a sound into the cartridge, a new one if there is none.
    pub fn store(&self, slot: usize, sound: Sound) {
        let Some(files) = self.files.filter(|f| slot < f.slots) else { return };
        let mut sounds = self.cartridge().unwrap_or_else(|| match (files.read)(&(files.write)(&[])) {
            Ok(Loaded::Cartridge(c)) => c,
            _ => Vec::new(),
        });
        if let Some(s) = sounds.get_mut(slot) { *s = sound }
        // through the file format, so that what is offered is what a project will bring back
        if let Ok(Loaded::Cartridge(c)) = (files.read)(&(files.write)(&sounds)) { self.insert(files, c) }
    }
    /// The cartridge as a file.
    pub fn file(&self) -> Option<Vec<u8>> {
        Some((self.files?.write)(&self.cartridge()?))
    }
}

/// A slot's number keeps a cartridge's names apart from each other and from the synth's own.
fn preset(s: Sound, slot: String) -> Preset {
    let name = if s.name.is_empty() { "-" } else { &s.name };
    Preset { name: format!("{slot}{name}"), bank: CARTRIDGE.into(), about: String::new(), values: s.values, cables: Vec::new(), sequence: None, sounds: None, partial: true }
}
/// A patch's name without its slot.
pub fn plain_name(name: &str) -> &str {
    match name.as_bytes() {
        [b'C', b'0'..=b'9', b'0'..=b'9', b' ', _, ..] => &name[4..],
        _ => name,
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
/// None for an odd length, for anything but digits, and for nothing.
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || !s.len().is_multiple_of(2) || !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None }
    s.as_bytes().chunks(2).map(|d| u8::from_str_radix(std::str::from_utf8(d).ok()?, 16).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two slots; a file is "2" and a digit for each, or "1" and one.
    static TWO: Files = Files {
        extension: "two",
        slots: 2,
        read: |f| {
            let s = |b: &u8| Sound { name: format!("s{b}"), values: vec![("a".into(), *b as f32)] };
            match f { [2, x, y] => Ok(Loaded::Cartridge(vec![s(x), s(y)])), [1, x] => Ok(Loaded::Sound(s(x))), _ => Err("bad".into()) }
        },
        write: |s| std::iter::once(2).chain((0..2).map(|i| s.get(i).map_or(0, |s| s.values[0].1 as u8))).collect(),
    };
    fn library(saved: &str) -> Library {
        let own = Preset { name: "Init".into(), bank: "house".into(), about: String::new(), values: Vec::new(), cables: Vec::new(), sequence: None, sounds: None, partial: false };
        Library::new(vec![own], Some(&TWO), Arc::new(RwLock::new(saved.into())))
    }
    fn names(l: &Library) -> String {
        l.all().iter().map(|p| p.name.clone()).collect::<Vec<_>>().join(",")
    }

    #[test]
    fn a_cartridge_goes_in_is_changed_and_comes_back_with_the_project() {
        let l = library("");
        assert!(l.file().is_none());
        assert!(l.load(&[2, 5, 6]).unwrap().is_none());
        assert_eq!(names(&l), "Init,C01 s5,C02 s6");
        l.store(1, Sound { name: "x".into(), values: vec![("a".into(), 9.0)] });
        l.store(2, Sound { name: "x".into(), values: vec![("a".into(), 7.0)] });
        assert_eq!(names(&l), "Init,C01 s5,C02 s9");
        assert_eq!(l.file(), Some(vec![2, 5, 9]));
        let again = library(&l.saved.read().unwrap());
        again.restore();
        assert_eq!(names(&again), names(&l));
        assert_eq!(l.load(&[1, 3]).unwrap().unwrap().name, "s3");
        assert!(l.load(&[7]).is_err());
        assert_eq!(names(&l), "Init,C01 s5,C02 s9", "a bad file changes nothing");
    }

    #[test]
    fn storing_without_a_cartridge_starts_one() {
        let l = library("");
        l.store(0, Sound { name: "x".into(), values: vec![("a".into(), 4.0)] });
        assert_eq!(names(&l), "Init,C01 s4,C02 s0");
    }

    #[test]
    fn a_broken_project_has_no_cartridge() {
        for bad in ["2", "zz", "0203", "é0", "02050607"] {
            let l = library(bad);
            l.restore();
            assert_eq!(names(&l), "Init");
        }
    }

    #[test]
    fn a_slot_is_taken_off_a_name_once() {
        assert_eq!([plain_name("C01 C02 A"), plain_name("C01 "), plain_name("Cello"), plain_name("C1é A")], ["C02 A", "C01 ", "Cello", "C1é A"]);
    }
}
