//! The effects that can go on the board, in the order of the drawer.
//! To add one: a line here with its size, and its crate in `pedalboard/Cargo.toml`. One that can't be a pedal goes in `LEFT_OUT`, with the reason.
//!
//! The size: 1.0 for a foot pedal (`STOMP`), which is about 450 high. For anything else the largest at which its whole panel, `Panel::body`, is at most about
//! 660 wide and 500 high on the board, and no larger than 0.94, so that its knobs are no bigger than a pedal's. Look at it beside a pedal:
//! `target/release/synth-pedalboard --made-up --picture FILE.png`. An echo or a reverb without an `on` of its own also gets `and rings`.

use synth_plugin::outboard::Fitted;

pub struct Kind {
    /// The crate's name.
    pub id: &'static str,
    pub effect: Fitted,
    /// The scale of its panel on the board where a foot pedal's is 1: a wide unit is shown smaller, or it would push the others into other rows.
    pub size: f32,
    /// `and rings`: an echo or a reverb without a footswitch of its own. Switched off on the board, it gets no more sound, and what it has in it dies away.
    pub rings: bool,
}

impl Kind {
    pub fn name(&self) -> &'static str {
        self.effect.linked.name
    }
    pub fn about(&self) -> &'static str {
        self.effect.linked.about
    }
    /// What it is based on, as its description says, or what it is if there is no such machine.
    pub fn based_on(&self) -> String {
        if let Some(told) = UNTOLD.iter().find(|u| u.0 == self.id) { return told.1.into() }
        self.about().find("based on ").map_or_else(|| self.about().into(), |at| format!("B{}", &self.about()[at + 1..]))
    }
    /// The pedal itself, and the whole panel around it, in the panel's own units.
    pub fn shape(&self) -> (eframe::egui::Rect, eframe::egui::Vec2) {
        (self.effect.shape)()
    }
    /// What boards know it by: the end of its CLAP ID, which stays when the effect is renamed.
    pub fn kept(&self) -> &'static str {
        self.effect.linked.id.rsplit('.').next().unwrap()
    }
}

macro_rules! pedals {
    ($($id:ident = $size:literal $(and $rings:ident)?),* $(,)?) => { pub static ALL: &[Kind] = &[$(Kind { id: stringify!($id), effect: $id::EFFECT, size: $size, rings: pedals!(@$($rings)?) }),*]; };
    (@rings) => { true };
    (@) => { false };
}

pedals! {
    fuzzda66 = 1.0,
    fuzzse73 = 1.0,
    fuzzty75 = 1.0,
    fuzzif75 = 1.0,
    wahdu82 = 0.94,
    filterma74 = 0.82,
    filtermu72 = 0.72,
    filtersy75 = 1.0,
    compte62 = 0.66,
    compad72 = 0.66,
    compur70 = 0.7,
    eqpu61 = 0.7,
    driveib79 = 1.0,
    drivepc79 = 1.0,
    fuzzeh70 = 1.0,
    phasemx74 = 1.0,
    phasemx75 = 1.0,
    phasemx76 = 1.0,
    phaseeh74 = 1.0,
    flangeeh78 = 1.0,
    flangean79 = 1.0,
    phasese68 = 0.78,
    phasemu75 = 0.7,
    chorusbo79 = 1.0,
    chorusbo85 = 1.0,
    chorusr79 = 0.9,
    chorusr82 = 0.9,
    ensemblea74 = 0.9,
    rotorle63 = 0.89,
    phasecm74 = 0.76,
    pitchev75 = 0.68,
    echoeh78 = 0.82,
    echobo81 = 1.0,
    echor77 = 0.66 and rings,
    plateet57 = 0.76 and rings,
    tape70 = 0.66,
}

/// Effects in `plugins/` that are not on the board.
pub const LEFT_OUT: &[(&str, &str)] = &[
    ("talke76", "a vocoder needs a voice and a synth"),
    ("talke77", "a vocoder needs a voice and a synth"),
    ("compfa59", "its slow limiting makes a howl fall too far at the guard's dips or come and go, so it is loud for 14 s before it is cut, where 10 are allowed, and some aren't cut in 40"),
];

/// Those whose descriptions don't say what they are based on, for the drawer. The README's table has the same.
const UNTOLD: &[(&str, &str)] = &[
    ("chorusr82", "Based on the chorus in the Roland Juno-60"),
    ("compad72", "Based on the Audio & Design F760X Compex"),
    ("ensemblea74", "Based on the ensemble in the ARP Solina String Ensemble"),
    ("echor77", "Based on the Roland RE-301 Chorus Echo"),
    ("pitchev75", "Based on the Eventide H910 Harmonizer"),
    ("tape70", "No single machine: a studio tape recorder"),
];

pub fn find(kept: &str) -> Option<&'static Kind> {
    ALL.iter().find(|k| k.kept() == kept)
}

#[cfg(test)]
#[test]
fn every_effect_is_on_the_list_or_left_out() {
    let plugins = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../plugins");
    for p in std::fs::read_dir(plugins).unwrap() {
        let p = p.unwrap();
        let id = p.file_name().into_string().unwrap();
        let about = std::fs::read_to_string(p.path().join("bundle.env")).unwrap_or_default();
        if !(about.contains("KIND=effect") || about.contains("KIND=vocoder")) { continue }
        let (on, out) = (ALL.iter().any(|k| k.id == id), LEFT_OUT.iter().any(|l| l.0 == id));
        assert!(on != out, "{id} needs a line in ALL or in LEFT_OUT, in pedalboard/src/pedals.rs");
    }
    for k in ALL { assert!(std::ptr::eq(find(k.kept()).unwrap(), k), "{} has another's name", k.id) }
}

#[cfg(test)]
#[test]
fn every_card_says_what_its_pedal_is_based_on() {
    for k in ALL {
        let b = k.based_on();
        assert!(b.starts_with("Based on ") || k.id == "tape70", "{}: {b}; it needs a line in UNTOLD", k.id);
    }
    for (id, _) in UNTOLD { assert!(ALL.iter().any(|k| k.id == *id), "{id} isn't there") }
}
