//! The synths the app offers. To add one: a line here, its crate in `app/Cargo.toml`, and its picture with `scripts/pictures.py`.

use synth_plugin::Linked;

#[derive(Clone, Copy)]
pub struct Entry {
    /// The crate's name, which also names its settings file.
    pub id: &'static str,
    pub synth: Linked,
    /// The panel, 480 pixels wide, as `scripts/pictures.py` photographed it.
    pub picture: &'static [u8],
}

macro_rules! synths {
    ($($id:ident),* $(,)?) => {
        pub const ALL: &[Entry] = &[$(Entry {
            id: stringify!($id),
            synth: $id::SYNTH,
            picture: include_bytes!(concat!("../../demo/small/", stringify!($id), ".png")),
        }),*];
    };
}

synths! {
    bass81,
    drum80,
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
    hybrid87,
    table82,
    grid71,
    graft26,
    string74,
}

pub fn find(id: &str) -> Option<&'static Entry> {
    ALL.iter().find(|e| e.id == id)
}
