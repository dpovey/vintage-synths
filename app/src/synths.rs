//! The synths the app offers, in the order of the originals' years and within a year by name; the first page shows them so.
//! To add one: a line here with its kind, its crate in `app/Cargo.toml`, and its picture with `scripts/pictures.py`.

use synth_plugin::Linked;

/// What the menu groups them by, in its order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    Monophonic,
    Duophonic,
    Polyphonic,
    Strings,
    Digital,
    Patching,
    Drums,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Monophonic => "Monophonic",
            Kind::Duophonic => "Duophonic",
            Kind::Polyphonic => "Polyphonic",
            Kind::Strings => "Strings",
            Kind::Digital => "Digital",
            Kind::Patching => "Cables and pins",
            Kind::Drums => "Drums",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Entry {
    /// The crate's name, which also names its settings file.
    pub id: &'static str,
    pub kind: Kind,
    pub synth: Linked,
    /// The panel, 480 pixels wide, as `scripts/pictures.py` photographed it.
    pub picture: &'static [u8],
}

macro_rules! synths {
    ($($id:ident $kind:ident),* $(,)?) => {
        pub const ALL: &[Entry] = &[$(Entry {
            id: stringify!($id),
            kind: Kind::$kind,
            synth: $id::SYNTH,
            picture: include_bytes!(concat!("../../demo/small/", stringify!($id), ".png")),
        }),*];
    };
}

synths! {
    mono70 Monophonic,
    desk71 Patching,
    grid71 Patching,
    string74 Strings,
    wire75 Monophonic,
    twin77 Polyphonic,
    duo78 Duophonic,
    mono78 Monophonic,
    poly78 Polyphonic,
    quad78 Polyphonic,
    drum79 Drums,
    drum80 Drums,
    drumob80 Drums,
    octa80 Polyphonic,
    bass81 Monophonic,
    druml82 Drums,
    mono82 Monophonic,
    poly82 Polyphonic,
    table82 Digital,
    digi83 Digital,
    sample83 Digital,
    hybrid87 Digital,
    frankensynth26 Patching,
}

/// By kind, and within one still by year.
pub fn grouped() -> Vec<&'static Entry> {
    let mut all: Vec<_> = ALL.iter().collect();
    all.sort_by_key(|e| e.kind);
    all
}

pub fn find(id: &str) -> Option<&'static Entry> {
    ALL.iter().find(|e| e.id == id)
}

#[cfg(test)]
#[test]
fn they_are_in_the_order_of_their_years() {
    // the name ends in the year: 70 is 1970, 26 is 2026
    let key = |e: &Entry| { let (name, year) = e.id.split_at(e.id.len() - 2); ((year.parse::<u32>().unwrap() + 30) % 100, name) };
    assert!(ALL.is_sorted_by_key(key));
}
