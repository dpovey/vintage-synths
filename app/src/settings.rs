//! What is kept between runs: the app's own choices in `app.json`, and each synth's whole state, as the synth gives it, in
//! a file of its own.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Settings {
    /// The last synth played.
    pub synth: Option<String>,
    /// The sound output's id; None is whichever the system uses.
    pub device: Option<String>,
    /// In samples.
    pub buffer: u32,
    /// Names of the keyboards not to listen to.
    pub midi_off: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { synth: None, device: None, buffer: 128, midi_off: Vec::new() }
    }
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: Option<PathBuf>) -> Self {
        let home = |var: &str, rest: &str| env::var_os(var).map(|d| PathBuf::from(d).join(rest));
        let usual = if cfg!(target_os = "macos") {
            home("HOME", "Library/Application Support")
        } else if cfg!(windows) {
            home("APPDATA", "")
        } else {
            home("XDG_CONFIG_HOME", "").or_else(|| home("HOME", ".config"))
        };
        Self { dir: dir.unwrap_or_else(|| usual.unwrap_or_default().join("vintage-synths")) }
    }

    /// The defaults if there are none yet, or if they can't be read.
    pub fn settings(&self) -> Settings {
        let read = fs::read(self.dir.join("app.json")).ok().and_then(|t| serde_json::from_slice::<Settings>(&t).ok()).unwrap_or_default();
        Settings { buffer: read.buffer.clamp(16, 4096), ..read }
    }

    pub fn keep(&self, s: &Settings) -> io::Result<()> {
        self.write(&self.dir.join("app.json"), &serde_json::to_vec_pretty(s)?)
    }

    pub fn synth(&self, id: &str) -> Option<Vec<u8>> {
        fs::read(self.dir.join(format!("{id}.state"))).ok()
    }

    pub fn keep_synth(&self, id: &str, state: &[u8]) -> io::Result<()> {
        self.write(&self.dir.join(format!("{id}.state")), state)
    }

    /// Moves away a file the synth can't read, before the next save replaces it. Its new name.
    pub fn set_aside(&self, id: &str) -> Option<String> {
        let to = format!("{id}.state.bad");
        fs::rename(self.dir.join(format!("{id}.state")), self.dir.join(&to)).ok().map(|()| to)
    }

    /// Whole or not at all, if the power goes.
    fn write(&self, to: &Path, data: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let part = to.with_extension("part");
        fs::write(&part, data)?;
        fs::rename(part, to)
    }
}
