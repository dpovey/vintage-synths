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
    Organ,
    Digital,
    Patching,
    Vocoder,
    Drums,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Monophonic => "Monophonic",
            Kind::Duophonic => "Duophonic",
            Kind::Polyphonic => "Polyphonic",
            Kind::Strings => "Strings",
            Kind::Organ => "Organ",
            Kind::Digital => "Digital",
            Kind::Patching => "Cables and pins",
            Kind::Vocoder => "Vocoder",
            Kind::Drums => "Drums",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Entry {
    /// The crate's name.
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
    organh55 Organ,
    drumk66 Drums,
    organvo66 Organ,
    monom70 Monophonic,
    deske71 Patching,
    gride71 Patching,
    monoob74 Monophonic,
    stringa74 Strings,
    wireom75 Monophonic,
    talke76 Vocoder,
    talke77 Vocoder,
    twiny77 Polyphonic,
    drumr78 Drums,
    duoa78 Duophonic,
    monok78 Monophonic,
    polys78 Polyphonic,
    quadr78 Polyphonic,
    drumk79 Drums,
    drumob80 Drums,
    drumr80 Drums,
    octaob80 Polyphonic,
    bassr81 Monophonic,
    drumr81 Drums,
    octar81 Polyphonic,
    druml82 Drums,
    monor82 Monophonic,
    polyr82 Polyphonic,
    tablep82 Digital,
    digiy83 Digital,
    drumr83 Drums,
    samplef83 Digital,
    digic84 Digital,
    hybridr87 Digital,
    frankensynth26 Patching,
}

/// By kind, and within one still by year.
pub fn grouped() -> Vec<&'static Entry> {
    let mut all: Vec<_> = ALL.iter().collect();
    all.sort_by_key(|e| e.kind);
    all
}

impl Entry {
    /// What its settings file is named after: the end of its CLAP ID, which stays when the synth is renamed.
    pub fn kept(&self) -> &'static str {
        self.synth.id.rsplit('.').next().unwrap()
    }
}

/// By its crate's name, or by the name its settings are kept under: for most synths their first name, as in `desk71` for Desk-E71.
pub fn find(id: &str) -> Option<&'static Entry> {
    ALL.iter().find(|e| e.id == id).or_else(|| ALL.iter().find(|e| e.kept() == id))
}

#[cfg(test)]
#[test]
fn they_are_in_the_order_of_their_years() {
    // the name ends in the year: 55 is 1955, 26 is 2026
    let key = |e: &Entry| { let (name, year) = e.id.split_at(e.id.len() - 2); ((year.parse::<u32>().unwrap() + 50) % 100, name) };
    assert!(ALL.is_sorted_by_key(key));
}

#[cfg(test)]
#[test]
fn each_is_built_for_the_browser_except_what_needs_a_voice() {
    let which = include_str!("../../web/engine/src/which.rs");
    for e in ALL.iter().filter(|e| e.kind != Kind::Vocoder) { assert!(which.contains(&format!("return {}::APART;", e.id)), "web/engine/src/which.rs lacks {}", e.id) }
}

#[cfg(test)]
#[test]
fn settings_stay_where_they_were_before_the_makers_came_into_the_names() {
    for (was, is) in [("desk71", "deske71"), ("grid71", "gride71"), ("mono70", "monom70"), ("quad78", "quadr78"), ("octa80", "octaob80"), ("wire75", "wireom75")] {
        assert_eq!(find(is).unwrap().kept(), was);
        assert_eq!(find(was).unwrap().id, is);
    }
    // no synth's settings are another's, nor is one found by another's name
    for e in ALL { assert!(ALL.iter().all(|o| o.id == e.id || o.kept() != e.kept() && o.kept() != e.id), "{}", e.id) }
}
