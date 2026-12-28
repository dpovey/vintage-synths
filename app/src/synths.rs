//! The synths the app offers. To add one: a line here, and its crate in `app/Cargo.toml`.

use synth_plugin::Linked;

#[derive(Clone, Copy)]
pub struct Entry {
    /// The crate's name, which also names its settings file.
    pub id: &'static str,
    pub synth: Linked,
    /// The panel, as `scripts/check.sh` or `scripts/demo.py` photographed it for the README.
    pub picture: &'static [u8],
}

macro_rules! synths {
    ($($id:ident),* $(,)?) => {
        pub const ALL: &[Entry] = &[$(Entry {
            id: stringify!($id),
            synth: $id::SYNTH,
            picture: include_bytes!(concat!("../../demo/", stringify!($id), ".png")),
        }),*];
    };
}

synths! {
    bass81,
    mono78,
    mono82,
    poly78,
    mono70,
    poly82,
    duo78,
    quad78,
    octa80,
    twin77,
    digi83,
    table82,
    grid71,
    graft26,
    string74,
}

pub fn find(id: &str) -> Option<&'static Entry> {
    ALL.iter().find(|e| e.id == id)
}
