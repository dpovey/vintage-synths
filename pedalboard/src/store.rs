//! What is kept between runs: the player's choices in `pedalboard.json`, the board as it stands in `now.json`, and the boards with names in `boards`.
//! Files that can't be read are moved aside, never replaced.

use crate::levels::Level;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};
use synth_host::files::write;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Settings {
    /// The first page has been done.
    pub started: bool,
    /// Devices by id, and what was chosen on each: which input is the guitar, counted from 0, and which outputs are left and right.
    pub input: Option<String>,
    pub output: Option<String>,
    pub channels: BTreeMap<String, u32>,
    pub pairs: BTreeMap<String, [u32; 2]>,
    /// What those devices were called, to say which is missing.
    pub names: BTreeMap<String, String>,
    pub levels: BTreeMap<String, Level>,
    /// Samples in a block.
    pub frames: u32,
    /// Names of the MIDI devices not to listen to.
    pub midi_off: Vec<String>,
    /// The name of the board that is open.
    pub board: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            started: false, input: None, output: None, channels: BTreeMap::new(), pairs: BTreeMap::new(), names: BTreeMap::new(), levels: BTreeMap::new(), frames: 64,
            midi_off: Vec::new(), board: None,
        }
    }
}

/// One pedal in a file.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Saved {
    pub effect: String,
    /// The board's own switch under a unit without a footswitch.
    #[serde(default = "yes")]
    pub on: bool,
    /// A MIDI message that steps on it: the status without the channel, and the number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub midi: Option<[u8; 2]>,
    /// Off the board, and the place it comes back to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<usize>,
    /// Everything the effect keeps, as it gives it.
    #[serde(default)]
    pub state: serde_json::Value,
}

fn yes() -> bool {
    true
}

/// Those on the board in the order of the sound, then those off it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Board {
    pub pedals: Vec<Saved>,
}

pub struct Store {
    dir: PathBuf,
}

/// A file's name for a board's: what a file system may not take is written as its number.
fn file(name: &str) -> String {
    let safe = |c: char| c.is_alphanumeric() || " -_,'()".contains(c);
    let name: String = name.chars().map(|c| if safe(c) { c.to_string() } else { format!("%{:X}%", c as u32) }).collect();
    format!("{name}.json")
}
fn name(file: &str) -> Option<String> {
    let parts: Vec<&str> = file.strip_suffix(".json")?.split('%').collect();
    parts.iter().enumerate().map(|(i, p)| if i % 2 == 0 { Some(p.to_string()) } else { u32::from_str_radix(p, 16).ok().and_then(char::from_u32).map(String::from) }).collect()
}

/// `None` if there is no such file; what is wrong if it can't be read.
fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Option<Result<T, String>> {
    match fs::read(path) {
        Ok(t) => Some(serde_json::from_slice(&t).map_err(|e| e.to_string())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => Some(Err(e.to_string())),
    }
}

/// Moves it to a name that is free. That name.
fn set_aside(path: &Path) -> String {
    let to = (1..).map(|n| path.with_extension(if n == 1 { "json.bad".into() } else { format!("json.bad{n}") })).find(|p| !p.exists()).unwrap();
    let _ = fs::rename(path, &to);
    to.file_name().unwrap_or_default().to_string_lossy().into()
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// The usual place, beside what the synths keep.
    pub fn usual() -> PathBuf {
        synth_plugin::glow::folder().join("pedalboard")
    }

    fn get<T: serde::de::DeserializeOwned + Default>(&self, path: &Path, what: &str) -> (Option<T>, Option<String>) {
        match read(path) {
            None => (None, None),
            Some(Ok(t)) => (Some(t), None),
            Some(Err(_)) => (None, Some(format!("{what} can't be read. The file is kept as {}.", set_aside(path)))),
        }
    }

    /// And what was wrong with them.
    pub fn settings(&self) -> (Settings, Option<String>) {
        let (s, wrong) = self.get::<Settings>(&self.dir.join("pedalboard.json"), "The settings");
        let s = s.unwrap_or_default();
        (Settings { frames: s.frames.clamp(16, 1024), ..s }, wrong)
    }
    pub fn keep_settings(&self, s: &Settings) -> io::Result<()> {
        write(&self.dir.join("pedalboard.json"), &serde_json::to_vec_pretty(s)?)
    }

    /// The board as it was at the end.
    pub fn now(&self) -> (Option<Board>, Option<String>) {
        self.get(&self.dir.join("now.json"), "The last board")
    }
    pub fn keep_now(&self, b: &Board) -> io::Result<()> {
        write(&self.dir.join("now.json"), &serde_json::to_vec_pretty(b)?)
    }

    pub fn boards(&self) -> Vec<String> {
        let mut all: Vec<String> = fs::read_dir(self.dir.join("boards")).into_iter().flatten().flatten().filter_map(|f| name(f.file_name().to_str()?)).collect();
        all.sort_by_key(|n| n.to_lowercase());
        all
    }
    pub fn board(&self, name: &str) -> (Option<Board>, Option<String>) {
        self.get(&self.dir.join("boards").join(file(name)), &format!("The board \"{name}\""))
    }
    pub fn keep_board(&self, name: &str, b: &Board) -> io::Result<()> {
        write(&self.dir.join("boards").join(file(name)), &serde_json::to_vec_pretty(b)?)
    }
    pub fn forget_board(&self, name: &str) -> io::Result<()> {
        fs::remove_file(self.dir.join("boards").join(file(name)))
    }
}

#[cfg(test)]
#[test]
fn any_name_makes_one_file_and_comes_back() {
    for n in ["Sunday blues", "AC/DC: \"live\"", "..", "50 % wet", "Füße", "a\\b", ""] {
        assert_eq!(name(&file(n)).as_deref(), Some(n));
        assert!(!file(n).contains(['/', '\\', ':', '"']) && file(n) != "..");
    }
}
