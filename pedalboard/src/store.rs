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
    /// The same for a device that has a block of its own, by id: an ASIO driver, whose window may change it.
    pub blocks: BTreeMap<String, u32>,
    /// A driver that was loaded into the program and hasn't run for long. Still there at the start, it took the program down with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loading: Option<String>,
    /// Names of the MIDI devices not to listen to.
    pub midi_off: Vec<String>,
    /// The name of the board that is open.
    pub board: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            started: false, input: None, output: None, channels: BTreeMap::new(), pairs: BTreeMap::new(), names: BTreeMap::new(), levels: BTreeMap::new(), frames: 64, blocks: BTreeMap::new(), loading: None,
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
/// What isn't such a number is taken as it is: somebody has put a file there.
fn name(file: &str) -> Option<String> {
    let mut left = file.strip_suffix(".json")?;
    let mut name = String::new();
    while let Some(i) = left.find('%') {
        name.push_str(&left[..i]);
        left = &left[i + 1..];
        let sign = left.find('%').and_then(|j| Some((j, char::from_u32(u32::from_str_radix(&left[..j], 16).ok()?)?)));
        match sign {
            Some((j, c)) => { name.push(c); left = &left[j + 1..] }
            None => name.push('%'),
        }
    }
    Some(name + left)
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

    /// Every board's name and file.
    fn files(&self) -> Vec<(String, PathBuf)> {
        fs::read_dir(self.dir.join("boards")).into_iter().flatten().flatten().filter_map(|f| Some((name(f.file_name().to_str()?)?, f.path()))).collect()
    }
    /// A board's file: the one that has this name already, or the one it would get.
    fn path(&self, name: &str) -> PathBuf {
        let usual = self.dir.join("boards").join(file(name));
        if usual.exists() { return usual }
        self.files().into_iter().find(|f| f.0 == name).map_or(usual, |f| f.1)
    }

    pub fn boards(&self) -> Vec<String> {
        let mut all: Vec<String> = self.files().into_iter().map(|f| f.0).collect();
        all.sort_by_key(|n| n.to_lowercase());
        all.dedup();
        all
    }
    /// The board that saving under this name would replace: its name may differ in small and capital letters, which are one name to most disks.
    pub fn same(&self, name: &str) -> Option<String> {
        let all = self.files();
        let like = all.iter().find(|f| f.0 == name).or_else(|| all.iter().find(|f| f.0.to_lowercase() == name.to_lowercase()));
        like.map(|f| f.0.clone()).or_else(|| self.path(name).exists().then(|| name.into()))
    }
    pub fn board(&self, name: &str) -> (Option<Board>, Option<String>) {
        self.get(&self.path(name), &format!("The board \"{name}\""))
    }
    pub fn keep_board(&self, name: &str, b: &Board) -> io::Result<()> {
        let to = self.dir.join("boards").join(file(name));
        // the one it replaces takes the new spelling first. Were it deleted afterwards, a disk that knows only one of them would lose both
        if let Some(was) = self.same(name) && self.path(&was) != to { fs::rename(self.path(&was), &to)? }
        write(&to, &serde_json::to_vec_pretty(b)?)
    }
    pub fn forget_board(&self, name: &str) -> io::Result<()> {
        fs::remove_file(self.path(name))
    }
}

#[cfg(test)]
#[test]
fn any_name_makes_one_file_and_comes_back() {
    for n in ["Sunday blues", "AC/DC: \"live\"", "..", "50 % wet", "Füße", "a\\b", ""] {
        assert_eq!(name(&file(n)).as_deref(), Some(n));
        assert!(!file(n).contains(['/', '\\', ':', '"']) && file(n) != "..");
    }
    // files that somebody else has named
    for (f, n) in [("Live 2.0", "Live 2.0"), ("Rock+roll", "Rock+roll"), ("100%", "100%"), ("a%b", "a%b"), ("%zz%", "%zz%"), ("50 %25% wet", "50 % wet"), ("%", "%")] {
        assert_eq!(name(&format!("{f}.json")).as_deref(), Some(n));
    }
}
