//! The synths the app offers, in the order of the originals' years and within a year by name; the first page shows them so.
//! To add one: a line here, its crate in `app/Cargo.toml`, and its picture with `scripts/pictures.py`.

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
    mono70,
    desk71,
    grid71,
    string74,
    wire75,
    twin77,
    duo78,
    mono78,
    poly78,
    quad78,
    drum79,
    drum80,
    octa80,
    bass81,
    drum82,
    mono82,
    poly82,
    table82,
    digi83,
    sample83,
    hybrid87,
    frankensynth26,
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
