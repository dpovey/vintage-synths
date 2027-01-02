//! Hardware-look panels. A synth describes its panel (rows of sections of controls); this crate lays it out, draws
//! it and handles the mouse. Everything is painted with gradients, so it is sharp at any size and needs no images.
//!
//! Mouse: drag a fader, knob or switch; click a button, a switch position or a rotary
//! switch's label; scroll to nudge; double-click to reset; Shift for
//! fine. The bender and the pads spring back when let go; a pad presses harder the lower you click it. A button near the display opens the effects,
//! a board of pedals over the panel. Drag from jack to jack to plug a cable in; drag a plug out of its input to move it, or drop it anywhere
//! else to take it out. Right-click a control, then move a hardware knob, to bind it; Shift-right-click removes the binding.

mod boxed;
mod slabs;
mod buttons;
mod cables;
pub mod check;
mod circuit;
mod clock;
mod deck;
mod draw;
mod force;
pub mod glow;
mod grid;
mod keypad;
mod library;
mod machines;
mod menu;
mod screen;
pub mod monitor;
pub mod studio;
mod tip;
mod writer;

use nih_plug::prelude::*;
use nih_plug_egui::egui::{self, Pos2, Rect, Vec2, pos2, vec2};
use nih_plug_egui::{EguiState, create_egui_editor};
use std::sync::{Arc, Mutex, RwLock, atomic::Ordering::Relaxed};
use clock::Instant;
use synth_surface::{Shared, cables::Board};

pub use boxed::Boxed;
pub use slabs::Slabs;
pub use draw::slabs::CAPS as SLAB_CAPS;
pub use buttons::Buttons;
pub use circuit::{Circuit, Ready, Wiring};
pub use deck::Membrane;
pub use grid::Grid;
pub use machines::{Case, Drum, Machine};
pub use keypad::{Field, Keypad, Legend, Page, Shows};
pub use menu::{Book, Menu};
pub use monitor::Monitor;
pub use studio::{Module, Place, Studio};
pub use writer::Writer;
pub use draw::figure::Sketch;
pub use library::{CARTRIDGE, Files, LONGEST, Library, Loaded, Preset, Sound, Values, unhex};
pub use nih_plug_egui::egui::Color32;

/// Saved bindings: (channel, cc, parameter id).
pub type Bindings = Vec<(u8, u8, String)>;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Fader,
    Knob,
    /// A slide switch with these positions, top to bottom in the parameter's order.
    Switch(&'static [&'static str]),
    /// An on/off push button with a light.
    Button,
    /// The same, marked with a waveform instead of a word. Drawn in the `BLACK` style only.
    Wave(Wave),
    /// A larger silver knob; `true` if its middle is zero.
    Silver(bool),
    /// A knob whose middle is in tune. For `MOULDED`, like the next two; `Rotary` is also for `UPRIGHT`.
    Tuning,
    /// A knob with these positions, clockwise in the parameter's order.
    Rotary(&'static [&'static str]),
    /// A slide switch lying on its side: what is printed at each position, left to right, and its step.
    Slide(&'static [(&'static str, u8)]),
    /// Push buttons with lights, of which at most one is on: what is printed under each, left to right, and its step. Pushing
    /// the one that is on goes back to step 0.
    Choice(&'static [(&'static str, u8)]),
    /// A knob with its own printed scale: where along the travel, and what it says there. For `UPRIGHT`, like the next two.
    Dial(&'static [(f32, &'static str)]),
    /// The same, larger.
    BigDial(&'static [(f32, &'static str)]),
    /// A two-position rocker switch.
    Rocker(&'static Rocker),
    /// A fader marked -5 to +5. `BANDED` only, like the next three.
    Centred,
    /// A push button of this colour, with a light above it. For `BANDED` and `CONSOLE`, and in red for `CABINET`.
    Cap(Color32),
    /// A wide button that is on only while it is held.
    Pad(Color32),
    /// Buttons for one parameter that counts in bits: the first clears it, each other one switches its own bit.
    Set(&'static [&'static str]),
    /// The same, but a press lets the other buttons out. With Shift or Command held they stay in, as when one holds several down at once. Only the outboard look has it.
    Latch(&'static [&'static str]),
    /// A slider whose cap has a tip of this colour, with its own printed scale at the right. For `DIAGRAM` and `CONSOLE`.
    Slider(Color32, &'static [(f32, &'static str)]),
    /// A box with the value in it: drag it, or click it if it has only a few. For the drawers of `digital`, `plated`, `keyed` and `sparse`.
    Value,
    /// A slider lying on its side, up to the right. `CABINET` only.
    Across,
    /// For `RACK`, like the next two: a plate with the name of the part a slot has, and an arrow either side to change it.
    Part(&'static [&'static str]),
    /// A short list, top to bottom, with a lamp at the one that is chosen.
    Pick(&'static [Step]),
    /// A box this wide with the value in it: drag it, or, if it has steps, click an arrow at its side.
    Field(f32),
    /// The same for a whole number, with an arrow above and one below it.
    Stepper,
    /// A column of this many holes with a pin in one of them, counted from 1 at the top, or in none. Columns side by side make a
    /// matrix. `FASCIA` only.
    Pins(u8),
    /// A column of this many holes, each with a pin or without one, for a parameter that counts in bits, the first one at the top. `DESKTOP` only.
    Holes(u8),
    /// A short lever with a tip of this colour that goes down for more; `true` if it rests in the middle. `TOURING` only.
    Paddle(Color32, bool),
    /// A column of cells, one for each step of the parameter from the lowest up. `plated` only.
    Column(&'static [&'static str]),
    /// Sixteen cells for a parameter that counts in bits, the first one at the left. `gridded` only.
    Steps,
    /// A joystick that stays where it is left: its own parameter sideways, and the one with this number up and down. For `SUITCASE` and `sparse`.
    Stick(usize),
    /// A box with the value in it and an arrow at each end, on the effects' board only.
    Note,
    /// A ring on a wire: its place is where the mouse is, and the engine hears of the finger as a ribbon. The parameter with this number says what
    /// its volume is: at 1 how hard a trackpad is pressed, if that can be told, else how high the mouse is. `TABLE` only.
    Ring(usize),
}
/// An entry of a `Pick`.
#[derive(Clone, PartialEq)]
pub struct Step {
    pub label: &'static str,
    /// The parameter's steps that mean this one here. Clicking it sets the first.
    pub steps: Vec<u8>,
}
#[derive(PartialEq)]
pub struct Rocker {
    pub colour: Color32,
    /// Stands on end instead of lying.
    pub upright: bool,
    /// What is printed at its left or top end, and at the other.
    pub ends: [&'static str; 2],
    /// The first end is on.
    pub first_is_on: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Wave {
    Saw,
    Triangle,
    Pulse,
}
impl Kind {
    /// Between the holes of `Pins`.
    pub const PIN: f32 = 12.5;
    /// Between those of `Holes`.
    pub const HOLE: f32 = 11.0;
    fn is_button(self) -> bool {
        matches!(self, Kind::Button | Kind::Wave(_) | Kind::Rocker(_) | Kind::Cap(_))
    }
}

/// The enamel, its lettering, and how sections are marked.
#[derive(Clone, Copy)]
pub struct Style {
    top: Color32,
    bottom: Color32,
    ink: Color32,
    look: Look,
}
/// The case and the way it is drawn. A new look gets its own `frame` below and its own painting, called from `draw::panel`.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    /// Printed outlines with the title set into them, in a wooden case with a five-octave keyboard and wheels.
    Wood,
    /// A moulded plastic case cut into sections by grooves, long keys, and a bender lever.
    Moulded,
    /// A black panel standing up behind the keys, parted by white lines, with large titles at its foot.
    Upright,
    /// The same case, with an ivory panel printed with dashed boxes.
    Ivory,
    /// A strip of sections under coloured title bars on black steel, between wooden ends, and a bender lever.
    Banded,
    /// A black steel panel printed with the signal's path: orange boxes joined by lines to the sliders that feed them.
    Diagram,
    /// An effect on its own: a small black steel panel between wooden ends, without keys, presets or a display.
    Outboard,
    /// An effect on its own: a small aluminium unit printed with its block diagram, between dark handles.
    Bench,
    Sheet,
    /// An organ's loudspeaker cabinet of walnut, looked into from above.
    Louvred,
    /// An effect on its own: an enamelled blue-grey plate three rack spaces high, engraved in white.
    Engraved,
    /// An effect on its own: a black plate with a row for each of two channels, a meter in a grey case at its left.
    Twin,
    /// An effect on its own: a black plate in a grey steel case, and a pedal beside it.
    Treadle,
    Wedge,
    Stomp,
    Framed,
    Sloped,
    Outlined,
    /// An effect on its own: a reel-to-reel tape recorder with its reels above and its keys and knobs below.
    Reels,
    /// An effect on its own: two black rack units with red digits, one for each side, and a third for what they share.
    Units,
    /// An effect on its own: a tape echo in black leathercloth, with a meter and a window on the tape.
    Looped,
    /// An effect on its own: a satin metal plate three rack spaces high, with a VU meter between two large black knobs.
    Faceplate,
    /// An effect on its own: a near-black plate two rack spaces high, small knobs with coloured caps, and a meter that shows how much is turned down.
    Racked,
    /// An effect on its own: a black plate two rack spaces high, two large knobs, two small ones, and a column of push buttons either side of a VU meter.
    Blackface,
    /// A blue-grey plate of boxed sections under a leathered lid, between wooden ends, with a rail of coloured buttons in front of
    /// a four-octave keyboard.
    Console,
    /// Dark brown sheet metal with a strip of flat coloured buttons, a data slider and a small display, and a drawer below the
    /// keys with every value in it.
    Digital(&'static Membrane),
    /// A wooden cabinet with a black strip of red buttons and lying sliders behind a four-octave keyboard, and script nameplates.
    Cabinet,
    /// White plates on black steel in a brown case, with a VU meter, lamps and a pin matrix, over a keyboard.
    Fascia,
    /// A large silver-white console between wooden ends, with a patchboard, three meters and dials with verniers, over a keyboard.
    Desktop,
    /// A steel rack of modules over a keyboard, each with the face of the synth it is from.
    Rack,
    /// A small silver plastic box: knobs on a sloping top, and in front of them a framed board of silver buttons, thirteen of them laid
    /// out as keys, that write a pattern. A drawer below it has the whole pattern.
    Plated(&'static Writer),
    /// A black steel box with a narrow column of knobs for each of twelve instruments, and sixteen coloured buttons that write a drum pattern. A
    /// drawer below it has the whole pattern.
    Gridded(&'static Grid),
    /// A pale plastic case with a sloping blue-black face in it: small knobs over two rows of black square buttons that choose a rhythm by their
    /// printed names, and three coloured ones beside them. A drawer has steps of one's own.
    Buttoned(&'static Buttons),
    /// A black face with white print in a dark wooden box: knobs with printed positions, ivory sliders, and two rows of coloured buttons that choose a rhythm. A drawer has the
    /// programs.
    Boxed(&'static Boxed),
    /// A silver-green plate between wooden cheeks, with flat sliders and two rows of names over ten white slabs of keys, and a board with trimmers behind it.
    Slabs(&'static Slabs),
    /// A sampled drum machine in one of two cases: a black one with faders, buttons in columns and a keypad, or a brown one with a mixer.
    /// A drawer below has the whole pattern.
    Machines(&'static Machine),
    /// Black with blue lines across it, between wooden ends, with small black knobs and buttons and two levers beside five octaves
    /// of keys.
    Pinstripe(&'static Halves),
    /// A dark plate with one long row of sliders between metal ends, and a rail of push buttons in all colours under it.
    Spectrum(&'static Halves),
    /// A large black leathered case with rows of coloured sliders, more of them under a lid, a plate of levers and square buttons,
    /// and a ribbon.
    Touring,
    /// A black panel leaning back behind three octaves of keys, black knobs with white pointers at the left, and jacks joined by the
    /// printed signal paths at the right.
    Patchbay,
    /// A black case with a silver panel in its lid, a pin matrix in the middle, and a flat blue keyboard in its lower half.
    Suitcase,
    /// A console of small modules in a wooden case, with pages for its two pin matrices and its sequencer.
    Studio(&'static Studio),
    /// A green screen in a pale case over a keyboard, with a page for each thing one does to a sampled sound.
    Monitor(&'static Monitor),
    /// Saturated blue under a dark lid, with heavy white frames, small black knobs, a long green display and a keypad. A drawer below the keys
    /// has the waves and every number.
    Keyed(&'static Keypad),
    /// A black case with a grille along its back, a dark band with a small display, thin grey buttons, blue lines and a joystick, and a
    /// bender lever beside the keys. A drawer below them has every setting.
    Sparse(&'static Menu),
    /// A wooden table with a ring on a wire over six octaves of keys, an ivory drawer for the left hand, and loudspeakers standing behind it.
    Table,
    /// An organ: a lid, a dark strip with drawbars that come out towards the player, and its keys.
    Drawbars(Organ),
    /// A flat black plastic case with outlined blocks, small grey rubber buttons, a display, and four octaves of short keys.
    Compact,
}
/// What an organ with drawbars is dressed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Organ {
    /// A lid of orange-red leathercloth, and four octaves of keys with black and white the wrong way round.
    Combo,
    /// A console of walnut: five octaves of white keys, and below them twelve the wrong way round.
    Console,
}
/// The face of a section in `RACK`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skin {
    /// The rack's own.
    Plain,
    /// Nothing but a blank plate and what is placed on it.
    Blank,
    MonoR82,
    PolyS78,
    MonoM70,
    PolyR82,
    DuoA78,
    QuadR78,
    OctaOb80,
    TwinY77,
    BassR81,
    DigiY83,
    StringA74,
    MonoK78,
    TableP82,
    /// A dark strip for jacks, below a module.
    Strip,
    GridE71,
}
impl Skin {
    /// By the name of a synth, or the rack's own if there is none for it yet.
    pub fn of(synth: &str) -> Self {
        match synth {
            "" => Self::Blank,
            "Mono-R82" => Self::MonoR82,
            "Poly-S78" => Self::PolyS78,
            "Mono-M70" => Self::MonoM70,
            "Poly-R82" => Self::PolyR82,
            "Duo-A78" => Self::DuoA78,
            "Quad-R78" => Self::QuadR78,
            "Octa-Ob80" => Self::OctaOb80,
            "Twin-Y77" => Self::TwinY77,
            "Bass-R81" => Self::BassR81,
            "Digi-Y83" => Self::DigiY83,
            "String-A74" => Self::StringA74,
            "Mono-K78" | "Mono-K78 Late" => Self::MonoK78,
            "Table-P82" => Self::TableP82,
            "Grid-E71" => Self::GridE71,
            _ => Self::Plain,
        }
    }
}
/// Black panel with white print.
pub const BLACK: Style = Style {
    top: Color32::from_rgb(0x2b, 0x2b, 0x2d), bottom: Color32::from_rgb(0x1b, 0x1b, 0x1d), ink: Color32::from_rgb(0xe6, 0xe2, 0xd6), look: Look::Wood,
};
/// Grey plastic with white print. A label or a switch position may have several lines (`\n`), and a line can be a symbol:
/// `~tri`, `~square`, `~pulse`, `~saw`, `~env` or `~gate`. A section's accent is the colour of the line on its sliders.
pub const MOULDED: Style = Style {
    top: Color32::from_rgb(0x8b, 0x8d, 0x8a), bottom: Color32::from_rgb(0x79, 0x7b, 0x78), ink: Color32::from_rgb(0xfa, 0xfa, 0xf6), look: Look::Moulded,
};
/// Black panel in thin geometric lettering, standing in a walnut case. Every control of its sections has a place of its
/// own (`Section::place`). A label may have several lines (`\n`). A position of a `Rotary` can be a waveform: `~tri`, `~shark`, `~saw`,
/// `~fall`, `~square`, `~wide` or `~narrow`.
pub const UPRIGHT: Style = Style {
    top: Color32::from_rgb(0x17, 0x17, 0x18), bottom: Color32::from_rgb(0x25, 0x25, 0x27), ink: Color32::from_rgb(0xec, 0xea, 0xe4), look: Look::Upright,
};
/// The same case with a taller ivory panel in dark print: each section in a dashed box with its title at the top. A `Slide` is a black switch with its positions printed above.
/// The panel's foot is 228 above the window's.
pub const IVORY: Style = Style {
    top: Color32::from_rgb(0xe6, 0xe1, 0xd2), bottom: Color32::from_rgb(0xdc, 0xd6, 0xc5), ink: Color32::from_rgb(0x1e, 0x20, 0x26), look: Look::Ivory,
};
/// Black steel with cream print, laid out for a panel of 1360 by 560. Sections at a height of `BANDED_TOP` make the strip, and
/// their accents colour its bars; the others are the playing controls left of the keys. Labels as for `MOULDED`, with `~dip` for
/// an envelope upside down. A group is joined by a line above, whatever its name.
pub const BANDED: Style = Style {
    top: Color32::from_rgb(0x1c, 0x1c, 0x1d), bottom: Color32::from_rgb(0x15, 0x15, 0x16), ink: Color32::from_rgb(0xe4, 0xde, 0xca), look: Look::Banded,
};
pub const BANDED_TOP: f32 = 112.0;
pub const BANDED_HEIGHT: f32 = 178.0;
/// Its buttons: cream, yellow and orange.
pub const SHADES: [Color32; 3] = [Color32::from_rgb(0xf0, 0xce, 0x86), Color32::from_rgb(0xf2, 0xc2, 0x14), Color32::from_rgb(0xf4, 0x84, 0x12)];
/// Black steel printed with a block diagram in orange (`Section::block`, `Section::rule`) and small white capitals. Every
/// control has a place of its own. Labels and the positions of a `Switch` may have several lines (`\n`), and a line can be a
/// symbol: `~sine`, `~square`, `~saw`, `~adsr` or `~ar`. Three pads bend the pitch and add vibrato. Sections need no title.
pub const DIAGRAM: Style = Style {
    top: Color32::from_rgb(0x20, 0x20, 0x21), bottom: Color32::from_rgb(0x1a, 0x1a, 0x1b), ink: Color32::from_rgb(0xe8, 0xe6, 0xe0), look: Look::Diagram,
};
/// Blue-grey steel with cream print and orange signal lines, laid out for a panel of 1360 by 620. Every control has a place of its
/// own. A section with a title stands on the plate, in a box between `CONSOLE_TOP` and `CONSOLE_BOTTOM`, and an accent in `SIGNAL`
/// fills its title bar; one without gets a thin box. Labels as for `MOULDED`, with `~sine` and `~fall`. A `Switch` with two or three
/// positions is a lever, one with more a slide. A `Slider`'s scale goes on its freer side. `Choice` is a row of buttons of which one
/// is always on, the first half white and the rest blue. `Section::rule` draws signal lines on the plate and brackets beside it.
pub const CONSOLE: Style = Style {
    top: Color32::from_rgb(0x46, 0x4b, 0x54), bottom: Color32::from_rgb(0x3a, 0x3f, 0x47), ink: Color32::from_rgb(0xe9, 0xe7, 0xd8), look: Look::Console,
};
pub const CONSOLE_TOP: f32 = 150.0;
pub const CONSOLE_BOTTOM: f32 = 290.0;
/// A black strip with white print in a wooden cabinet, laid out for a panel of 1360 by 440. Every control has a place of its own: on the
/// strip, around y 164, or on the black block right of the keys. The name goes on a plate at the left, the tagline on one at the right.
pub const CABINET: Style = Style {
    top: Color32::from_rgb(0x1d, 0x1d, 0x1f), bottom: Color32::from_rgb(0x14, 0x14, 0x15), ink: Color32::from_rgb(0xe8, 0xe6, 0xde), look: Look::Cabinet,
};
/// White plates with black print on a unit in a brown case, laid out for a panel of 1360 by 680. Every control has a place of its own,
/// and its section's accent is the colour of its knobs' caps; a section with a size gets a plate. `Knob`, `Tuning` for a smaller one, a
/// `Rotary` with three positions, a `Slide` that is a toggle with two or three, and `Pins`. The `Tuning` knobs without a label are the
/// bands' levels. The first two of `Engine::readings` are the lamps (1 voiced, 2 unvoiced, 4 frozen, added up)
/// and where the meter's needle is, 0..1.
pub const FASCIA: Style = Style {
    top: Color32::from_rgb(0xec, 0xec, 0xe8), bottom: Color32::from_rgb(0xe4, 0xe4, 0xe0), ink: Color32::from_rgb(0x16, 0x16, 0x18), look: Look::Fascia,
};
/// Silver-white with black print between wooden ends, laid out for a panel of 1440 by 824. Every control has a place of its own, and its section's
/// accent is the colour of its knobs' caps; a section with a size gets a box. `Knob`, `Tuning` for a smaller one (without a label it is a band's
/// level), `Silver` for a dial with a vernier, a `Rotary`, a `Switch` that is an upright lever with two or three positions (V and UV
/// get a lamp), and `Holes` side by side for the patchboard, with `Section::print` from its left edge for the bands' frequencies. The readings are the lamps (1 voiced, 2 unvoiced, 4 frozen, added up), three meters of
/// seven bits each, and the lamps of the bands, two bits each and eleven bands in each of the last two.
pub const DESKTOP: Style = Style {
    top: Color32::from_rgb(0xe6, 0xe7, 0xe6), bottom: Color32::from_rgb(0xd8, 0xd9, 0xd8), ink: Color32::from_rgb(0x18, 0x18, 0x1a), look: Look::Desktop,
};
pub const SIGNAL: Color32 = Color32::from_rgb(0xf0, 0x74, 0x2c);

/// Black steel with cream print for an effect's own plug-in, of any size. Sections with a fixed place get a coloured title bar;
/// their controls are placed one by one, `Set` or `Knob`, and a knob's value is printed below it. There is nothing to play,
/// so hardware controls can't be bound.
pub const OUTBOARD: Style = Style { look: Look::Outboard, ..BANDED };
/// Brushed aluminium with black print, for the phase unit's own plug-in, of 680 by 318. It draws the unit's block diagram around its
/// controls, which it knows by their kind: `Knob`, `Silver` for the large one, `Tuning` for the small one and a `Switch`.
pub const BENCH: Style = Style {
    top: Color32::from_rgb(0xda, 0xda, 0xda), bottom: Color32::from_rgb(0xb4, 0xb4, 0xb4), ink: Color32::from_rgb(0x16, 0x18, 0x1e), look: Look::Bench,
};
/// Grey enamel with black print, for the plate reverb's own plug-in, of 640 by 340. Its window at the left shows the plate from the edge, and the damper as near as its
/// one `Dial` says; the section's accent is that one's colour. Also `Knob`, and a `Switch` that is a row of keys.
pub const SHEET: Style = Style {
    top: Color32::from_rgb(0xa9, 0xb1, 0xac), bottom: Color32::from_rgb(0x8c, 0x95, 0x90), ink: Color32::from_rgb(0x14, 0x18, 0x17), look: Look::Sheet,
};
/// Walnut with slots, for the rotating loudspeaker's own plug-in, of 740 by 376. The first two readings are where the horn and the drum point, in turns. A `Silver` knob is the large
/// one, a `Switch` with three places is a lever on half a moon, and the `Knob`s with the labels DISTANCE and WIDTH also place the microphones in the picture.
pub const LOUVRED: Style = Style {
    top: Color32::from_rgb(0x26, 0x22, 0x1e), bottom: Color32::from_rgb(0x18, 0x15, 0x12), ink: Color32::from_rgb(0xf0, 0xe4, 0xc8), look: Look::Louvred,
};
/// A black plate for two channels, for the valve limiter's own plug-in, of 940 by 432. The first two readings are where the needles are: 1 at 0 VU. `Button` is the switch at the left, `BigDial` a large
/// knob, `Rotary` a pointer with its numbers round its upper half, `Knob` a shaft for a screwdriver, `Dial` a small knob and `Switch` a toggle of two. One with the label `GANG` dims the lower row, and
/// one with the label `MODE` gives the rows other names.
pub const TWIN: Style = Style {
    top: Color32::from_rgb(0x22, 0x22, 0x23), bottom: Color32::from_rgb(0x16, 0x16, 0x17), ink: Color32::from_rgb(0xec, 0xea, 0xe2), look: Look::Twin,
};
/// A blue-grey enamelled plate engraved in white, for the equalizer's own plug-in, of 940 by 290. `Silver` is a black knob over a dial of 0 to 10, and with `true` one between SHARP and BROAD; `Rotary`
/// is a pointer with its numbers round its upper half, `Switch` a key with two places, and `Knob` a small one with its value below.
pub const ENGRAVED: Style = Style {
    top: Color32::from_rgb(0x3c, 0x52, 0x66), bottom: Color32::from_rgb(0x2f, 0x42, 0x54), ink: Color32::from_rgb(0xf2, 0xf4, 0xf4), look: Look::Engraved,
};
/// Black with white print in grey hammered steel, with a foot pedal beside it, of 760 by 418. It draws its name as script and the jacks where the
/// original has them. `Knob`, a `Switch` that is a rocker with two positions, a `Fader` that is the pedal and a `Button` that is its heel switch.
pub const TREADLE: Style = Style {
    top: Color32::from_rgb(0x1b, 0x1b, 0x20), bottom: Color32::from_rgb(0x12, 0x12, 0x15), ink: Color32::from_rgb(0xf0, 0xee, 0xe8), look: Look::Treadle,
};
/// A wah on a dark floor, seen from above, of 580 by 470: a black cast case with a treadle of ridged rubber on it. A `Fader` that is the treadle, a `Button`
/// that is the switch under its toe, with a lamp, and small ones of kind `Knob` to its left.
pub const WEDGE: Style = Style {
    top: Color32::from_rgb(0x4a, 0x3c, 0x32), bottom: Color32::from_rgb(0x34, 0x29, 0x22), ink: Color32::from_rgb(0xf2, 0xee, 0xe6), look: Look::Wedge,
};
/// A pedal in a folded steel box on a dark floor, seen from above, for a panel of any size: the section's accent is its paint and its size the box, whose jacks are at
/// its sides. The plug-in's name is printed in the middle of it. Up to four `Knob`s at the top, or a `Rotary` with a mark for each position, a `Switch` with two positions that slides, and a `Button` that is the foot switch, with a lamp.
/// A `Section::light` is as bright as the first reading, and has the section's title under it. A `Section::block` is a light plate, and what stands on it is printed in black.
pub const STOMP: Style = Style { look: Look::Stomp, ..WEDGE };
/// A wide black pedal with a white frame on the same floor, for a panel of any size: the first section is the box, whose accent is the colour of one of the two fields
/// beside its `Button`, the foot switch. In the white column at its right, 113 from the box's right edge, are `Knob`s and a `Slide` with two positions. The second section is a row below the box,
/// with its title, for small knobs of kind `Tuning` or `Rotary`.
pub const FRAMED: Style = Style { look: Look::Framed, ..WEDGE };
/// An upright pedal of brushed aluminium on the same floor, for a panel of any size: the first section is the box, whose accent is the left half of its plate. There, 118
/// from the box's left edge, are a `Rotary` and `Knob`s one below the other with their labels beside them; in the black half are `Slide`s with two positions, drawn as rockers; and
/// the `Button` is the foot switch on the lower step. The second section is a row below the box, with its title, for small knobs of kind `Tuning`.
pub const SLOPED: Style = Style { look: Look::Sloped, ..WEDGE };
/// A flat box of bare metal with a coloured field, for a desk, on the same floor, for a panel of any size: the first section is the box, whose accent is the field; the last is its foot controller, with its title
/// at the left; those between are frames in the field, each with its title. A `Section::block` is black, or a black outline if it has a name. `Knob`s, `Switch`es with two positions, drawn as rockers, `Rotary`s with
/// their places at the top, and `Button`s that are foot switches.
pub const OUTLINED: Style = Style { look: Look::Outlined, ..WEDGE };
/// A professional tape recorder, for the tape machine's own plug-in, of 940 by 610. The reels turn and the display speaks from the readings
/// `[state, place, length, 0]`: a `synth_dsp::tape::State` as a number, and seconds. It knows its controls by their labels.
pub const REELS: Style = Style {
    top: Color32::from_rgb(0x4a, 0x4d, 0x50), bottom: Color32::from_rgb(0x36, 0x38, 0x3b), ink: Color32::from_rgb(0xee, 0xec, 0xe4), look: Look::Reels,
};
/// Two black rack units and a narrow third, for the pitch shifter's own plug-in, of 940 by 456. The readings are whether each side clips and each side's
/// pitch as a ratio. It knows its LINK by its label. Controls of the second unit are 180 below those of the first; `Set` is for delays, `Choice` for pitches.
pub const UNITS: Style = Style {
    top: Color32::from_rgb(0x24, 0x24, 0x26), bottom: Color32::from_rgb(0x19, 0x19, 0x1a), ink: Color32::from_rgb(0xec, 0xec, 0xe8), look: Look::Units,
};
/// A box in black leathercloth with a brushed plate, a meter and a window on a tape and its six heads, for the tape echo's own plug-in, of 1000 by 442. The readings are the
/// volume as a share of 0 VU, whether the peak lamp is lit, the seconds to the third head, and which heads are at work, in bits, in the tape's order. `Knob`, `Rotary`, `Button`
/// and `Choice`; it knows SYNC and REPEAT TIME by their labels. A section with a title is an outline on the plate.
pub const LOOPED: Style = Style {
    top: Color32::from_rgb(0x44, 0x4a, 0x4c), bottom: Color32::from_rgb(0x33, 0x38, 0x3a), ink: Color32::from_rgb(0xee, 0xee, 0xe6), look: Look::Looped,
};
/// A satin metal plate with a VU meter, for the leveling amplifier's own plug-in, of 940 by 250. The first reading is where the needle is: 1 at 0 VU. The meter lights
/// up with the one `Button`. `Silver` is a large knob, `Tuning` a trimmer, `Rotary` has three positions, and `Switch` is a toggle of two.
pub const FACEPLATE: Style = Style {
    top: Color32::from_rgb(0xc6, 0xc5, 0xbf), bottom: Color32::from_rgb(0xb2, 0xb1, 0xab), ink: Color32::from_rgb(0x1a, 0x1a, 0x1c), look: Look::Faceplate,
};
/// A near-black plate with two bracketed rows of small knobs, for the compressor, limiter and expander's own plug-in, of 940 by 310. The first reading is the needle, 0 at
/// rest and 1 at 20 dB, and the next two are its lamps. `Dial` is a knob whose cap's colour goes by its label, `Rotary` has names round its upper half, `Switch` is a
/// toggle, and the meter lights up with the one `Button`.
pub const RACKED: Style = Style {
    top: Color32::from_rgb(0x24, 0x24, 0x27), bottom: Color32::from_rgb(0x18, 0x18, 0x1a), ink: Color32::from_rgb(0xe4, 0xe2, 0xda), look: Look::Racked,
};
/// A black plate with white print, for the limiting amplifier's own plug-in, of 940 by 236. The first reading is where the needle is: 1 at 0 VU. The meter lights up with the
/// one `Button`, whose cap is red and says OFF. `BigDial` is a large knob and `Dial` a small one. `Choice` is a column of push buttons from the top down; one named `ALL`
/// holds the others in. `Switch` is a toggle of two.
pub const BLACKFACE: Style = Style {
    top: Color32::from_rgb(0x26, 0x26, 0x28), bottom: Color32::from_rgb(0x16, 0x16, 0x17), ink: Color32::from_rgb(0xea, 0xe8, 0xe2), look: Look::Blackface,
};
/// Dark brown metal with coloured membrane buttons, for a panel of 1360 by 480. What the buttons do is in the `Membrane`. The
/// volume slider's place is `DIGITAL_VOLUME`; everything else goes in the drawer, below the panel's own height, as `Kind::Value`.
/// `Section::figure` draws there too. A section's title is printed at its top left.
pub const fn digital(m: &'static Membrane) -> Style {
    Style { top: Color32::from_rgb(0x2a, 0x25, 0x22), bottom: Color32::from_rgb(0x22, 0x1e, 0x1c), ink: Color32::from_rgb(0xd8, 0xd2, 0xc8), look: Look::Digital(m) }
}
pub const DIGITAL_VOLUME: (f32, f32) = draw::digital::VOLUME;

/// A steel rack for modules, laid out for a panel of 1360 by 700. Every section is a module with a fixed place, the look of its
/// `Section::skin`, a title and controls placed one by one: `Fader` and `Centred`, which the skin draws as sliders or knobs, `Part`,
/// `Pick`, `Field` and `Stepper`. `Section::when` lets a module change with the part in it.
pub const RACK: Style = Style {
    top: Color32::from_rgb(0x3a, 0x3c, 0x40), bottom: Color32::from_rgb(0x30, 0x32, 0x36), ink: Color32::from_rgb(0xec, 0xec, 0xe8), look: Look::Rack,
};
/// Black with blue pinstripes and wide white lettering, laid out for a panel of 1360 by 634. Every control has a place of its own:
/// knobs, `Button`, `Value` and `Choice`, which stands upright if it has three buttons. Pushing the lit button of a `Choice` puts it out if
/// step 0 has no button. `Centred` is a knob with a light that is on when it is off its middle. An upright `Section::rule` is a gap in
/// the lines, a level one a printed line. The keys can play two patches, a `lower` and an `upper` half: the titles of the sections whose
/// accent is one of `HALVES` say which half they are for, and bars over the keys show which keys play which.
pub const fn pinstripe(h: &'static Halves) -> Style {
    Style { top: draw::pinstripe::PLASTIC, bottom: draw::pinstripe::PLASTIC, ink: draw::pinstripe::INK, look: Look::Pinstripe(h) }
}
/// Dark grey with white print and orange title bars, laid out for a panel of 1480 by 664. Every control has a place of its own. On the plate, around y 190,
/// `Fader`, `Knob`, `Tuning`, `Rotary` and `Switch`, a lever if it has two positions; on the rail under it, at y 368, `Choice`, whose buttons have the
/// colour of the section's accent and go out as those of `pinstripe` do, `Cap` and `Value`; and the playing controls left of the keys. The halves are as
/// for `pinstripe`: the title bars of a section whose accent is one of `HALVES` get that colour when two patches play.
pub const fn spectrum(h: &'static Halves) -> Style {
    Style { top: Color32::from_rgb(0x30, 0x31, 0x34), bottom: Color32::from_rgb(0x24, 0x25, 0x27), ink: Color32::from_rgb(0xec, 0xea, 0xe4), look: Look::Spectrum(h) }
}
/// The colours of the lower and the upper half.
pub const HALVES: [Color32; 2] = [Color32::from_rgb(0x7b, 0xe0, 0xb0), Color32::from_rgb(0xc9, 0xa2, 0xff)];
/// The parameters that share the keys of the `pinstripe` and `spectrum` looks: 0 one patch, 1 split, 2 both on every key; the first key of the upper half;
/// and which half the panel shows, which is also the one that is heard alone.
#[derive(PartialEq)]
pub struct Halves {
    pub mode: usize,
    pub split: usize,
    pub edit: usize,
}

/// Black with white print, laid out for a panel of 1440 by 716. Every control has a place of its own. Two rows of `Slider`s go around y 108
/// and y 226 from x 390 on, `Paddle`s and a `Choice` of square buttons around y 364, and the playing controls left of the keys, from y 490.
/// A lid at the top left opens on `under_lid` sections, whose `Slider`s have no marks and whose `Button`s are small rockers; they
/// take the place of the `beside_lid` ones, in rows `MEMORY_STEP` apart from `MEMORY_TOP`. The ribbon is always there.
pub const TOURING: Style = Style {
    top: Color32::from_rgb(0x20, 0x20, 0x22), bottom: Color32::from_rgb(0x18, 0x18, 0x1a), ink: Color32::from_rgb(0xea, 0xe8, 0xe2), look: Look::Touring,
};
pub const MEMORY_TOP: f32 = 91.0;
pub const MEMORY_STEP: f32 = 54.0;

/// The plated look's plastic, from the top down, and its print.
const SILVER: [Color32; 3] = [Color32::from_rgb(0xd6, 0xd5, 0xd1), Color32::from_rgb(0xc6, 0xc5, 0xc1), Color32::from_rgb(0x1a, 0x1a, 0x1b)];
/// Silver plastic with black print, for a panel of 1200 by 590. Every control has a place of its own: `Knob`, larger ones as `Silver` (`true`
/// for one marked from off to full), `Rotary` with up to three positions beside it or more above it, a `Slide` and a
/// `Cap`. Those below the panel's own height go in the drawer: `Column`, `Choice` and `Button` as cells, and `Value`. The buttons
/// that write are not parameters; what they do is in the `Writer`. `Section::light` is lit while the pattern runs.
pub const fn plated(w: &'static Writer) -> Style {
    let [top, bottom, ink] = SILVER;
    Style { top, bottom, ink, look: Look::Plated(w) }
}

/// See `draw/gridded.rs`.
pub const fn gridded(g: &'static Grid) -> Style {
    draw::gridded::style(g)
}

/// See `draw/buttoned.rs`.
pub const fn buttoned(b: &'static Buttons) -> Style {
    draw::buttoned::style(b)
}

/// See `draw/boxed.rs`.
pub const fn boxed(b: &'static Boxed) -> Style {
    draw::boxed::style(b)
}
/// See `draw/slabs.rs`.
pub const fn slabs(b: &'static Slabs) -> Style {
    draw::slabs::style(b)
}

/// See `draw/machines.rs`.
pub const fn machine(m: &'static Machine) -> Style {
    draw::machines::style(m)
}

/// Black with fine white print and a patch panel, laid out for a panel of 1360 by 716. Every control has a place of its own: `Dial`,
/// `BigDial`, `Rotary` as for `UPRIGHT` (also `~narrower`, a pulse that narrows, `~noise`), a `Rocker` as a small slide switch, and a `Pad` that is a
/// round push button. `Section::jack` places a jack, `Section::path` and `Section::block` print the signal's way, and `Section::rule` the thick lines
/// between sections. A section's title goes at its top left. There is one wheel, for pitch, which stays where the mouse leaves it. The first
/// readings of the engine are the lamps, in the order of the sections that have a `Section::light`.
pub const PATCHBAY: Style = Style {
    top: Color32::from_rgb(0x20, 0x20, 0x21), bottom: Color32::from_rgb(0x17, 0x17, 0x18), ink: Color32::from_rgb(0xe9, 0xe9, 0xe6), look: Look::Patchbay,
};
/// Silver with black print in a black case, for a panel of 1280 by 764. Every control has a place of its own, and its section's accent is the
/// colour of its cap: `Knob`, `Silver` on an aluminium dial, `Stick`, a `Slide` that is an upright toggle with two positions, and a `Pad`. The matrix
/// in the middle has the instrument's 16 rows and 16 columns; the engine's readings are the lamp of the section with a `Section::light`,
/// the meter's needle, 0..1, and the sequencer: 1 waits, 2 records, 3 plays. Its `Choice` is the RECORD and PLAY pads.
pub const SUITCASE: Style = Style {
    top: Color32::from_rgb(0xd6, 0xd8, 0xd9), bottom: Color32::from_rgb(0xbe, 0xc0, 0xc2), ink: Color32::from_rgb(0x14, 0x14, 0x16), look: Look::Suitcase,
};

/// Ivory with dark print on a wooden table, for a panel of 1360 by 700. Every control has a place of its own: `Knob`, `Button`, `Slide`, a `Ring`
/// on the strip over the keys, at `TABLE_RING`, a `Fader` that is the left hand's key, and four `Cap`s, the switches of the four speakers that are drawn over
/// them. The engine's readings are where the ring is, how loud it plays, and how much the second and third and the fourth speaker move, all 0..1.
pub const TABLE: Style = Style {
    top: Color32::from_rgb(0xec, 0xe4, 0xcc), bottom: Color32::from_rgb(0xd6, 0xca, 0xaa), ink: Color32::from_rgb(0x2a, 0x1c, 0x12), look: Look::Table,
};
/// A dark strip with white print between a leathercloth lid and the keys, for a panel of 1360 by 520. Every control has a place of its own around y 216, where
/// `Paddle`s are drawbars with a tip of that colour, a `Cap` is a rocker switch, and a `Tuning` a small knob.
pub const DRAWBARS: Style = Style {
    top: Color32::from_rgb(0x2e, 0x2f, 0x33), bottom: Color32::from_rgb(0x1e, 0x1f, 0x22), ink: Color32::from_rgb(0xf0, 0xee, 0xe6), look: Look::Drawbars(Organ::Combo),
};
/// The same in a walnut case with five octaves of keys and an octave for the pedals. A `Cap` is a tablet that shows its parameter's two names, and a `Rotary` a
/// larger knob with its places round it.
pub const WALNUT: Style = Style {
    top: Color32::from_rgb(0x2a, 0x26, 0x23), bottom: Color32::from_rgb(0x1b, 0x18, 0x16), ink: Color32::from_rgb(0xf0, 0xea, 0xdc), look: Look::Drawbars(Organ::Console),
};
/// Black plastic with white print, for a panel of 1360 by 600: `Field`s, `Button`s, `Choice`s, a `Fader` and figures, each at a place of its own in outlined
/// blocks below 48 and above 424. A display and two buttons for files lie in the block from 202 to 518 across. A `rule` is an arrow.
pub const COMPACT: Style = Style {
    top: Color32::from_rgb(0x20, 0x20, 0x22), bottom: Color32::from_rgb(0x17, 0x17, 0x19), ink: Color32::from_rgb(0xe8, 0xe8, 0xe6), look: Look::Compact,
};
pub const TABLE_RING: (f32, f32) = (843.0, 413.0);

/// Pale grey with black print in a wooden case, for a panel of 1360 by 764. Every control has a place of its own, and its section's accent is the colour
/// of its cap: `Knob`, `Rotary`, which says where it stands, a `Slide` that is an upright toggle, `Button`, `Pad`, `Choice`, `Stick` and `Fader`. Each
/// section says which page it is on (`Section::page`) and which module it belongs to (`Section::module`); one with a size is that module's
/// plate. The matrices, the oscilloscope, the meters and the sequencer's page are the look's own.
pub const fn studio(s: &'static Studio) -> Style {
    Style { top: Color32::from_rgb(0xd2, 0xd2, 0xcc), bottom: Color32::from_rgb(0xc2, 0xc2, 0xbc), ink: Color32::from_rgb(0x16, 0x16, 0x18), look: Look::Studio(s) }
}
/// A green screen in a pale case, over a keyboard. Sections have the number of the page they are on; those without one are there on every page. For a synth
/// whose engine has a `Bank`.
pub const fn monitor(m: &'static Monitor) -> Style {
    Style { top: draw::monitor::CASE.0, bottom: draw::monitor::CASE.1, ink: Color32::from_rgb(0x2c, 0x2a, 0x26), look: Look::Monitor(m) }
}

impl Style {
    /// Its pitch wheel has no spring: it stays where the mouse leaves it.
    pub fn wheel_stays(&self) -> bool {
        self.look == Look::Patchbay
    }
}

/// A jack's place on the panel, and what is printed above and below it.
#[derive(Clone, Copy)]
pub struct Socket {
    /// Its number in the instrument's list of jacks.
    pub index: usize,
    pub x: f32,
    pub y: f32,
    pub above: &'static str,
    pub below: &'static str,
}

/// Black with fine white print and blue lines, for a panel of 1360 by 482 without its drawer. The volume's `Fader`, the `Stick` and three
/// `Button`s left of the keys have their places in `SPARSE_VOLUME`, `SPARSE_STICK` and `SPARSE_SWITCHES`. What the display and the buttons show
/// and set is in the `Menu`. The settings below the panel's own height go in the drawer, as `Value`s, `Field`s and figures.
pub const fn sparse(m: &'static Menu) -> Style {
    Style { top: Color32::from_rgb(0x1c, 0x1d, 0x20), bottom: Color32::from_rgb(0x12, 0x13, 0x15), ink: Color32::from_rgb(0xe6, 0xe8, 0xec), look: Look::Sparse(m) }
}
pub const SPARSE_VOLUME: (f32, f32) = draw::sparse::VOLUME;
pub const SPARSE_STICK: (f32, f32) = draw::sparse::STICK;
pub const SPARSE_SWITCHES: [(f32, f32); 3] = draw::sparse::SWITCHES;

/// Blue with heavy white print, for a panel of 1440 by 520 without its drawer. Every control has a place of its own: `Knob`s and `Rotary`s in
/// sections whose frames have their title at the top or, if they start below 150, at the foot. What the display and the keys show and set is
/// in the `Keypad`. Those below the panel's own height go in the drawer, as `Value`s and figures.
pub const fn keyed(k: &'static Keypad) -> Style {
    Style { top: draw::keyed::BLUE.0, bottom: draw::keyed::BLUE.1, ink: Color32::from_rgb(0xf2, 0xf4, 0xf6), look: Look::Keyed(k) }
}

pub struct Control {
    /// The parameter's number in the plug-in's `Params` order, as `synth_surface` counts them.
    pub index: usize,
    pub label: &'static str,
    pub kind: Kind,
}

pub struct Section {
    pub title: &'static str,
    pub accent: Color32,
    pub controls: Vec<Control>,
    place: Option<Rect>,
    lines: usize,
    spots: Vec<(f32, f32, f32)>,
    groups: Vec<(usize, usize, &'static str)>,
    /// Each control's middle, in design points, if they are placed one by one.
    middles: Vec<(f32, f32)>,
    prints: Vec<(f32, f32, &'static str)>,
    rules: Vec<[f32; 4]>,
    light: Option<Pos2>,
    blocks: Vec<(Rect, &'static str)>,
    figures: Vec<Figure>,
    jacks: Vec<Socket>,
    paths: Vec<Path>,
    skin: Skin,
    when: Option<(usize, Vec<u8>)>,
    /// There only while the lid is open, or only while it is shut.
    lid: Option<bool>,
    /// `studio` only: the page it is on, and its module.
    page: Option<u8>,
    module: Option<u8>,
}
/// A printed line through these points, with an arrow at its end or without.
type Path = (Vec<Pos2>, bool);
/// Draws in its rectangle from the parameters' values.
type Figure = (Rect, fn(&Sketch));

impl Section {
    pub fn new(title: &'static str, accent: Color32, controls: Vec<Control>) -> Self {
        Self { title, accent, controls, place: None, lines: 1, spots: Vec::new(), groups: Vec::new(), middles: Vec::new(), prints: Vec::new(), rules: Vec::new(), blocks: Vec::new(), figures: Vec::new(), jacks: Vec::new(), paths: Vec::new(), light: None, skin: Skin::Plain, when: None, lid: None, page: None, module: None }
    }
    /// Puts the section at a fixed place in the design instead of in its row's flow. Without a title it has no outline.
    pub fn at(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.place = Some(Rect::from_min_size(pos2(x, y), vec2(w, h)));
        self
    }
    /// Adds a control with its middle at this place in the design; only for a section with a fixed place.
    pub fn place(mut self, x: f32, y: f32, c: Control) -> Self {
        self.controls.push(c);
        self.middles.push((x, y));
        self
    }
    /// For `RACK`.
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = skin;
        self
    }
    /// It is there only while this parameter is at one of these steps.
    pub fn when(mut self, index: usize, steps: &[u8]) -> Self {
        self.when = Some((index, steps.to_vec()));
        self
    }
    /// It is there only while the panel's lid is open. `TOURING` only, like the next one.
    pub fn under_lid(mut self) -> Self {
        self.lid = Some(true);
        self
    }
    /// It is there only while the lid is shut.
    pub fn beside_lid(mut self) -> Self {
        self.lid = Some(false);
        self
    }
    /// `studio` only: it is there only on this page.
    pub fn page(mut self, page: u8) -> Self {
        self.page = Some(page);
        self
    }
    /// And it belongs to this module.
    pub fn module(mut self, module: u8) -> Self {
        self.module = Some(module);
        self
    }
    /// Prints a small heading, centred here.
    pub fn print(mut self, x: f32, y: f32, text: &'static str) -> Self {
        self.prints.push((x, y, text));
        self
    }
    /// Puts the light an engine works (`Engine::light`) here in the design; a panel has one. For `MOULDED` and `CONSOLE`.
    pub fn light(mut self, x: f32, y: f32) -> Self {
        self.light = Some(pos2(x, y));
        self
    }
    /// Prints a line between two points.
    pub fn rule(mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        self.rules.push([x0, y0, x1, y1]);
        self
    }
    /// Prints a filled box with a name in it. For `DIAGRAM` and `CONSOLE`.
    pub fn block(mut self, x: f32, y: f32, w: f32, h: f32, name: &'static str) -> Self {
        self.blocks.push((Rect::from_min_size(pos2(x, y), vec2(w, h)), name));
        self
    }
    /// Leaves a rectangle of the design to a function that draws there. `digital`, `keyed`, `sparse` and `COMPACT` only.
    pub fn figure(mut self, x: f32, y: f32, w: f32, h: f32, draw: fn(&Sketch)) -> Self {
        self.figures.push((Rect::from_min_size(pos2(x, y), vec2(w, h)), draw));
        self
    }
    /// Puts a jack here in the design. For `PATCHBAY` and `RACK`.
    pub fn jack(mut self, x: f32, y: f32, index: usize, above: &'static str, below: &'static str) -> Self {
        self.jacks.push(Socket { index, x, y, above, below });
        self
    }
    /// Prints a thin line through these points, with an arrow at its end if asked. For `PATCHBAY`.
    pub fn path(mut self, points: &[(f32, f32)], arrow: bool) -> Self {
        self.paths.push((points.iter().map(|(x, y)| pos2(*x, *y)).collect(), arrow));
        self
    }
    /// Splits the controls evenly over this many lines; only for a section with a fixed place.
    pub fn lines(mut self, n: usize) -> Self {
        self.lines = n;
        self
    }
    /// Puts each control at (centre, reach to the left, reach to the right), from the left edge of a section with a fixed
    /// place, over its whole height. A slider switch has its names on the side with the longer reach.
    pub fn spots(mut self, spots: &[(f32, f32, f32)]) -> Self {
        assert_eq!(spots.len(), self.controls.len());
        self.spots = spots.to_vec();
        self
    }
    /// Names the buttons from the `a`th to the `b`th together, below them; their own labels then go above. `MOULDED`
    /// prints the name above and a bracket below.
    pub fn group(mut self, a: usize, b: usize, name: &'static str) -> Self {
        self.groups.push((a, b, name));
        self
    }
}

pub struct Panel {
    pub name: &'static str,
    pub tagline: &'static str,
    /// The design size in points; the window scales it.
    pub size: (u32, u32),
    pub style: Style,
    pub rows: Vec<Vec<Section>>,
}

impl Panel {
    /// The parameters that decide which sections are there.
    pub fn deciders(&self) -> Vec<usize> {
        let mut d: Vec<usize> = self.rows.iter().flatten().filter_map(|s| s.when.as_ref().map(|w| w.0)).collect();
        d.sort();
        d.dedup();
        d
    }
    /// The sections that are there when the deciders are at these steps, the lid is open or shut and this page is up, row by row.
    fn shown(&self, step: &dyn Fn(usize) -> u8, view: Option<(bool, u8)>) -> Vec<Vec<&Section>> {
        let seen = |s: &Section| view.is_none_or(|(lid, page)| s.lid.is_none_or(|l| l == lid) && s.page.is_none_or(|p| p == page));
        let there = |s: &&Section| s.when.as_ref().is_none_or(|(i, steps)| steps.contains(&step(*i))) && seen(s);
        self.rows.iter().map(|r| r.iter().filter(there).collect()).collect()
    }
    /// The thing itself, without what is drawn around it, in design points: a foot pedal's box with its knobs, or the whole panel.
    pub fn body(&self) -> egui::Rect {
        let all = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(self.size.0 as f32, self.size.1 as f32));
        let mut places = self.rows.iter().flatten().filter_map(|s| s.place);
        match self.style.look {
            Look::Stomp => places.next().unwrap_or(all),
            // with the row of small knobs below its box, whose title starts at the very edge
            Look::Framed => places.reduce(|a, b| a.union(b)).map_or(all, |r| r.expand(8.0)),
            _ => all,
        }
    }
    pub fn jacks(&self) -> impl Iterator<Item = &Socket> {
        self.rows.iter().flatten().flat_map(|s| &s.jacks)
    }
    /// The parameters that have a control then, under the lid or not.
    pub fn controls(&self, step: &dyn Fn(usize) -> u8) -> Vec<usize> {
        self.shown(step, None).into_iter().flatten().flat_map(|s| &s.controls)
            .flat_map(|c| std::iter::once(c.index).chain(if let Kind::Stick(y) = c.kind { Some(y) } else { None })).collect()
    }
}

/// An effect on the board that every synth has: a foot switch and a few knobs, by their parameters' numbers.
pub struct Pedal {
    pub name: &'static str,
    pub colour: Color32,
    pub switch: usize,
    pub knobs: Vec<(usize, &'static str)>,
    /// A parameter that counts notes from 1 and then sets the first knob's time; at 0 the knob does. The time is shown from `Shared::effects`.
    pub note: Option<usize>,
    /// It has a meter for how much it turns the sound down, from the same place.
    pub meter: bool,
}

pub struct Editor<P: Params> {
    pub panel: Panel,
    pub pedals: Vec<Pedal>,
    pub library: Arc<Library>,
    pub params: Arc<P>,
    pub size: Arc<EguiState>,
    pub bindings: Arc<RwLock<Bindings>>,
    pub preset: Arc<RwLock<String>>,
    pub surface: Arc<Shared>,
    pub cables: Arc<Board>,
    /// The scale before a drawer opened, and with it open, if the screen had no room for the first.
    pub undrawn: Mutex<Option<(f32, f32)>>,
    /// Its circuit, if the player may change it.
    pub circuit: Option<Arc<Circuit>>,
}

impl<P: Params> Editor<P> {
    /// Asks for the window's other shape, at the same scale, or as large as the screen has room for.
    fn turn_drawer(&self, l: &Layout) {
        if let Some(to) = self.panel.shapes().iter().find(|x| x.1 as f32 != l.size.y) {
            let now = self.size.size().0 as f32 / l.size.x;
            let mut before = self.undrawn.lock().unwrap();
            let scale = if to.1 as f32 > l.size.y {
                let fits = screen::fit(now, to.1 as f32, screen::height());
                *before = (fits < now).then_some((now, fits));
                fits
            } else {
                // a panel that got smaller to make room gets its size back, unless its corner was dragged
                before.take().filter(|b| (b.1 - now).abs() < 0.005).map_or(now, |b| b.0)
            };
            self.size.set_requested_size(((to.0 as f32 * scale).round() as u32, (to.1 as f32 * scale).round() as u32));
        }
    }
}

/// How far the panel can be resized.
pub const MIN_SCALE: f32 = 0.7;
pub const MAX_SCALE: f32 = 2.0;
const HEADER: f32 = 54.0;
const CHEEK: f32 = 22.0;
const KEYS_H: f32 = 116.0;
/// The wooden look: the board between the panel and the keys, and the room for the wheels left of the keys.
const STRIP: f32 = 44.0;
const WHEELS: f32 = 104.0;

/// Where a look puts what is not a control, in design points.
struct Frame {
    /// Where rows of sections without a fixed place flow.
    rows: Rect,
    /// The keyboard, and its first and last keys.
    keys: Rect,
    range: (u8, u8),
    black_h: f32,
    /// Pitch and modulation.
    wheels: Vec<Rect>,
    /// Or one lever for both: sideways for pitch, away from you for modulation.
    bender: Option<Rect>,
    /// Or three pads: flat, vibrato and sharp, by how hard they are pressed.
    pads: Vec<Rect>,
    /// Shows the preset; an arrow sits on either side.
    display: Rect,
    /// The button that opens the effects.
    effects: Rect,
    /// The open preset list. It must leave the display, that button and the keys free; the effects open in its place.
    list: Rect,
}

impl Look {
    /// It hears no MIDI but a foot pedal's, so there is nothing to bind.
    fn is_effect(self) -> bool {
        matches!(self, Look::Outboard | Look::Bench | Look::Sheet | Look::Louvred | Look::Engraved | Look::Treadle | Look::Wedge | Look::Stomp | Look::Framed | Look::Sloped | Look::Outlined | Look::Reels | Look::Units | Look::Looped | Look::Faceplate | Look::Racked | Look::Blackface | Look::Twin)
    }
    fn frame(self, w: f32, h: f32) -> Frame {
        match self {
            Look::Wood => Self::wood(w, h),
            Look::Upright | Look::Ivory => draw::upright::frame(w, h),
            Look::Moulded => draw::moulded::frame(w, h),
            Look::Banded => draw::banded::frame(w, h),
            Look::Diagram => draw::diagram::frame(w, h),
            Look::Outboard => draw::outboard::frame(w, h),
            Look::Bench | Look::Sheet | Look::Louvred | Look::Engraved | Look::Treadle | Look::Wedge | Look::Stomp | Look::Framed | Look::Sloped | Look::Outlined | Look::Reels | Look::Units | Look::Looped | Look::Faceplate | Look::Racked | Look::Blackface | Look::Twin => draw::bench::frame(w, h),
            Look::Console => draw::console::frame(w, h),
            Look::Digital(_) => draw::digital::frame(w),
            Look::Cabinet => draw::cabinet::frame(w, h),
            Look::Rack => draw::rack::frame(w, h),
            Look::Pinstripe(_) => draw::pinstripe::frame(w, h),
            Look::Spectrum(_) => draw::spectrum::frame(w, h),
            Look::Fascia => draw::fascia::frame(w, h),
            Look::Desktop => draw::desktop::frame(w, h),
            Look::Touring => draw::touring::frame(w, h),
            Look::Plated(_) => draw::plated::frame(w),
            Look::Gridded(_) => draw::gridded::frame(w),
            Look::Buttoned(_) => draw::buttoned::frame(w),
            Look::Boxed(_) => draw::boxed::frame(w),
            Look::Slabs(_) => draw::slabs::frame(w),
            Look::Machines(m) => draw::machines::frame(m),
            Look::Patchbay => draw::patchbay::frame(w, h),
            Look::Suitcase => draw::suitcase::frame(w, h),
            Look::Studio(_) => draw::studio::frame(w, h),
            Look::Monitor(_) => draw::monitor::frame(w),
            Look::Keyed(_) => draw::keyed::frame(w),
            Look::Sparse(_) => draw::sparse::frame(w),
            Look::Table => draw::table::frame(w, h),
            Look::Drawbars(organ) => draw::drawbars::frame(organ, w, h),
            Look::Compact => draw::compact::frame(w, h),
        }
    }
    fn wood(w: f32, h: f32) -> Frame {
        let bottom = h - KEYS_H - STRIP;
        let y = h - KEYS_H + 8.0;
        let x = CHEEK + 2.0 + WHEELS;
        Frame {
            rows: Rect::from_min_max(pos2(CHEEK + 8.0, HEADER + 6.0), pos2(w - CHEEK - 8.0, bottom + 6.0)),
            keys: Rect::from_min_max(pos2(x, y), pos2(w - CHEEK - 2.0, h - 2.0)),
            range: (36, 96),
            black_h: 64.0,
            wheels: [0.0, 1.0].map(|i| Rect::from_min_size(pos2(CHEEK + 23.0 + 38.0 * i, y + 10.0), vec2(20.0, 72.0))).to_vec(),
            bender: None,
            pads: Vec::new(),
            display: Rect::from_min_size(pos2(w - 340.0, 13.0), vec2(230.0, 28.0)),
            effects: Rect::from_min_size(pos2(w - 470.0, 15.0), vec2(84.0, 25.0)),
            list: Rect::from_min_max(pos2(CHEEK + 8.0, HEADER + 6.0), pos2(w - CHEEK - 8.0, bottom - 2.0)),
        }
    }
}

fn width(k: Kind) -> f32 {
    match k {
        Kind::Fader | Kind::Centred | Kind::Slider(..) | Kind::Paddle(..) => 42.0,
        Kind::Knob | Kind::Silver(_) | Kind::Tuning => 58.0,
        Kind::Across => 100.0,
        Kind::Button | Kind::Wave(_) | Kind::Cap(_) | Kind::Value => 38.0,
        Kind::Switch(_) | Kind::Rotary(_) | Kind::Slide(_) | Kind::Choice(_) | Kind::Dial(_) | Kind::BigDial(_) | Kind::Rocker(_) | Kind::Pad(_) | Kind::Set(_) | Kind::Latch(_) | Kind::Part(_) | Kind::Pick(_) | Kind::Field(_) | Kind::Stepper | Kind::Pins(_) | Kind::Holes(_) | Kind::Column(_) | Kind::Stick(_) | Kind::Steps | Kind::Note | Kind::Ring(_) => 66.0,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Control(usize),
    Jack(usize),
    /// The button that shows cables in full, faintly or not at all.
    Cables,
    /// A hole of a matrix, by its row and column.
    Hole(usize, usize),
    /// The pins of one colour, beside the matrix.
    Store(u8),
    Key(u8),
    /// 0 pitch, 1 modulation.
    Wheel(usize),
    Bender,
    /// 0 flat, 1 vibrato, 2 sharp.
    Pad(usize),
    Preset(i32),
    /// The display, which opens and closes the list.
    List,
    /// A button or slider of the `digital` look.
    Deck(deck::Part),
    /// A button of the `plated` look.
    Write(writer::Part),
    /// A button of the `gridded`, the `buttoned`, the `boxed` or the `slabs` look.
    Grid(grid::Part),
    /// A button of the `machines` look.
    Machines(machines::Part),
    /// A key beside the display of the `keyed` look.
    Keypad(keypad::Part),
    /// Something of the `studio` look's own.
    Studio(studio::Part),
    /// Something on the screen of the `monitor` look.
    Monitor(monitor::Part),
    /// A button or the display of the `sparse` look.
    Menu(menu::Part),
    /// The button for the effects' board, and the board itself beside its controls.
    Effects,
    Board,
    Lid,
    Ribbon,
    /// A button of the `COMPACT` look that loads a file, or saves one.
    File(bool),
    /// Opens the circuit; brings back the original one.
    Circuit,
    Stock,
    Corner,
}

struct Placed {
    index: usize,
    kind: Kind,
    label: &'static str,
    rect: Rect,
    /// Where across it the control itself is.
    x: f32,
    accent: Color32,
    /// The label goes above, because a group's name is below.
    grouped: bool,
    skin: Skin,
}

/// Where everything is, in design points.
struct Layout {
    size: Vec2,
    sections: Vec<(Rect, &'static str, Color32)>,
    /// The skins of those, in the same order.
    skins: Vec<Skin>,
    controls: Vec<Placed>,
    groups: Vec<(Rect, &'static str)>,
    prints: Vec<(f32, f32, &'static str)>,
    rules: Vec<[f32; 4]>,
    light: Option<Pos2>,
    blocks: Vec<(Rect, &'static str)>,
    figures: Vec<Figure>,
    jacks: Vec<Socket>,
    paths: Vec<Path>,
    lights: Vec<Pos2>,
    /// `studio` only: the modules' plates.
    modules: Vec<(u8, Rect)>,
    keys: Vec<(u8, Rect, bool)>,
    wheels: Vec<Rect>,
    bender: Option<Rect>,
    pads: Vec<Rect>,
    display: Rect,
    list: Rect,
    effects: Rect,
    /// The button for the cables, in `RACK` with jacks.
    cables: Option<Rect>,
    board: Rect,
    cases: Vec<Rect>,
    /// The controls on the effects' board, which are there only while it is open.
    pedals: Vec<Placed>,
}

impl Panel {
    /// Its shapes: the design size, and the one with its drawer open if it has one.
    pub fn shapes(&self) -> Vec<(u32, u32)> {
        let open = match self.style.look { Look::Digital(m) => Some((self.size.0, m.open)), Look::Plated(w) => Some((self.size.0, w.open)), Look::Gridded(g) => Some((self.size.0, g.open)), Look::Buttoned(b) => Some((self.size.0, b.open)), Look::Boxed(b) => Some((self.size.0, b.open)), Look::Machines(m) => Some((self.size.0, m.open)), Look::Keyed(k) => Some((self.size.0, k.open)), Look::Sparse(m) => Some((self.size.0, m.open)), _ => None };
        std::iter::once(self.size).chain(open).collect()
    }
}

impl Layout {
    /// `size` is one of the panel's `shapes`; what lies below it is left out. `step`: where the parameters that decide are.
    fn new(panel: &Panel, pedals: &[Pedal], size: (u32, u32), lid: bool, page: u8, module: Option<u8>, step: &dyn Fn(usize) -> u8) -> Self {
        let (w, h) = (size.0 as f32, size.1 as f32);
        let (mut sections, mut controls, mut groups) = (Vec::new(), Vec::new(), Vec::new());
        let rows = panel.shown(step, Some((lid, page)));
        let own = || rows.iter().flatten();
        let (prints, rules) = (own().flat_map(|s| s.prints.clone()).collect(), own().flat_map(|s| s.rules.clone()).collect());
        let blocks = own().flat_map(|s| s.blocks.clone()).collect();
        let figures = own().flat_map(|s| s.figures.clone()).filter(|f| f.0.min.y < h).collect();
        let frame = panel.style.look.frame(w, h);
        let row_h = frame.rows.height() / rows.len() as f32;
        for (r, row) in rows.iter().enumerate() {
            let inner = frame.rows.width() - 8.0 * (row.iter().filter(|s| s.place.is_none()).count() as f32 - 1.0);
            let natural: f32 = row.iter().filter(|s| s.place.is_none()).flat_map(|s| &s.controls).map(|c| width(c.kind)).sum();
            let stretch = inner / natural;
            let mut x = frame.rows.min.x;
            let y = frame.rows.min.y + r as f32 * row_h;
            for s in row {
                if let Some(place) = s.place {
                    sections.push((place, s.title, s.accent));
                    if !s.middles.is_empty() {
                        controls.extend(s.controls.iter().zip(&s.middles).map(|(c, (x, y))| Placed {
                            index: c.index, kind: c.kind, label: c.label, grouped: false, skin: s.skin,
                            rect: Rect::from_center_size(pos2(*x, *y), draw::reach(panel.style.look, c.kind)), x: *x, accent: s.accent,
                        }));
                        continue;
                    }
                    let lh = (place.height() - 24.0) / s.lines as f32;
                    let mut rects = Vec::new();
                    for (c, (x, left, right)) in s.controls.iter().zip(&s.spots) {
                        let x = place.min.x + x;
                        let rect = Rect::from_min_max(pos2(x - left, place.min.y), pos2(x + right, place.max.y));
                        controls.push(Placed { index: c.index, kind: c.kind, label: c.label, rect, x, accent: s.accent, grouped: false, skin: s.skin });
                        rects.push(Rect::from_center_size(pos2(x, rect.center().y), vec2(0.0, rect.height())));
                    }
                    let flowed: &[Control] = if s.spots.is_empty() { &s.controls } else { &[] };
                    for (k, line) in flowed.chunks(s.controls.len().div_ceil(s.lines).max(1)).enumerate() {
                        let stretch = (place.width() - 8.0) / line.iter().map(|c| width(c.kind)).sum::<f32>();
                        let mut x = place.min.x + 4.0;
                        for c in line {
                            let rect = Rect::from_min_size(pos2(x, place.min.y + 20.0 + k as f32 * lh), vec2(width(c.kind) * stretch, lh));
                            let grouped = s.groups.iter().any(|g| (g.0..=g.1).contains(&rects.len()));
                            controls.push(Placed { index: c.index, kind: c.kind, label: c.label, rect, x: rect.center().x, accent: s.accent, grouped, skin: s.skin });
                            rects.push(rect);
                            x += rect.width();
                        }
                    }
                    groups.extend(s.groups.iter().map(|(a, b, name)| (rects[*a].union(rects[*b]), *name)));
                    continue;
                }
                let sw: f32 = s.controls.iter().map(|c| width(c.kind) * stretch).sum();
                sections.push((Rect::from_min_size(pos2(x, y), vec2(sw, row_h - 10.0)), s.title, s.accent));
                for c in &s.controls {
                    let cw = width(c.kind) * stretch;
                    let rect = Rect::from_min_size(pos2(x, y + 24.0), vec2(cw, row_h - 38.0));
                    controls.push(Placed { index: c.index, kind: c.kind, label: c.label, rect, x: rect.center().x, accent: s.accent, grouped: false, skin: s.skin });
                    x += cw;
                }
                x += 8.0;
            }
        }
        controls.retain(|c| c.rect.min.y < h);
        if let Look::Studio(d) = panel.style.look && page != studio::CONSOLE {
            // these controls are on another page; here they are again
            let of = |s: &Section, c: &Control| Placed { index: c.index, kind: c.kind, label: c.label, rect: Rect::NOTHING, x: 0.0, accent: s.accent, grouped: false, skin: s.skin };
            let all: Vec<(u8, Placed)> = panel.rows.iter().flatten().filter_map(|s| Some((s.module?, s))).flat_map(|(m, s)| s.controls.iter().map(move |c| (m, of(s, c)))).collect();
            if page == studio::SEQUENCER { controls.extend(studio::strip(all, d.sequencer)) } else if let Some(m) = module { controls.extend(studio::dock(&all, m)) }
        }
        let modules = own().filter_map(|s| Some((s.module?, s.place?))).filter(|m| m.1.is_positive()).collect();
        let black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
        let (first, last) = frame.range;
        let whites = (first..=last).filter(|n| !black(*n)).count() as f32;
        let (x0, y0) = (frame.keys.min.x, frame.keys.min.y);
        let kw = frame.keys.width() / whites;
        let mut keys = Vec::new();
        let mut i = 0.0;
        for n in first..=last {
            if black(n) {
                keys.push((n, Rect::from_min_size(pos2(x0 + i * kw - kw * 0.29, y0), vec2(kw * 0.58, frame.black_h)), true));
            } else {
                keys.push((n, Rect::from_min_size(pos2(x0 + i * kw, y0), vec2(kw, frame.keys.height())), false));
                i += 1.0;
            }
        }
        let board = draw::pedals::board(frame.list);
        let (cases, pedals) = draw::pedals::place(board, pedals);
        let skins = own().map(|s| s.skin).collect();
        let cables = (panel.style.look == Look::Rack && panel.jacks().next().is_some()).then(|| draw::rack::cables(w));
        Self { modules, effects: frame.effects, cables, board, cases, pedals, size: vec2(w, h), sections, skins, controls, groups, prints, rules, blocks, figures, jacks: own().flat_map(|s| s.jacks.clone()).collect(), paths: own().flat_map(|s| s.paths.clone()).collect(), lights: own().filter_map(|s| s.light).collect(), light: own().find_map(|s| s.light), keys, wheels: frame.wheels, bender: frame.bender, pads: frame.pads, display: frame.display, list: frame.list }
    }

    fn key_at(&self, p: Pos2) -> Option<u8> {
        let find = |b: bool| self.keys.iter().find(|k| k.2 == b && k.1.contains(p)).map(|k| k.0);
        find(true).or_else(|| find(false))
    }

    fn jack_at(&self, p: Pos2) -> Option<usize> {
        self.jacks.iter().find(|j| pos2(j.x, j.y).distance(p) < cables::REACH).map(|j| j.index)
    }

    /// `open`: so is the effects' board.
    fn hit(&self, look: Look, open: bool, p: Pos2) -> Option<Hit> {
        if p.x > self.size.x - 18.0 && p.y > self.size.y - 18.0 {
            return Some(Hit::Corner);
        }
        if self.effects.contains(p) { return Some(Hit::Effects) }
        if self.cables.is_some_and(|r| r.contains(p)) { return Some(Hit::Cables) }
        if open && self.board.contains(p) {
            return Some(self.pedals.iter().find(|c| c.rect.contains(p)).map_or(Hit::Board, |c| Hit::Control(c.index)));
        }
        if let Some(i) = self.jack_at(p) { return Some(Hit::Jack(i)) }
        if let Some(c) = self.controls.iter().find(|c| c.rect.contains(p) && draw::touches(look, c, p)) {
            return Some(Hit::Control(c.index));
        }
        if let Look::Digital(_) = look {
            if let Some(part) = deck::at(p) { return Some(Hit::Deck(part)) }
            if self.display.contains(p) { return Some(Hit::List) }
        }
        if look == Look::Suitcase && let Some(h) = draw::suitcase::hit(p) { return Some(h) }
        if look == Look::Touring && let Some(h) = draw::touring::hit(p) { return Some(h) }
        if let Look::Plated(w) = look && let Some(part) = writer::at(p, self.size.y >= w.open as f32) { return Some(Hit::Write(part)) }
        if let Look::Gridded(g) = look && let Some(part) = grid::at(p, self.size.y >= g.open as f32) { return Some(Hit::Grid(part)) }
        if let Look::Buttoned(b) = look && let Some(part) = buttons::at(p, self.size.y >= b.open as f32) { return Some(Hit::Grid(part)) }
        if let Look::Boxed(b) = look && let Some(part) = boxed::at(p, b, self.size.y >= b.open as f32) { return Some(Hit::Grid(part)) }
        if let Look::Slabs(b) = look && let Some(part) = slabs::at(p, b) { return Some(Hit::Grid(part)) }
        if let Look::Machines(m) = look && let Some(part) = machines::at(p, m, self.size.y >= m.open as f32) { return Some(Hit::Machines(part)) }
        if let Look::Keyed(_) = look && let Some(part) = keypad::at(p) { return Some(Hit::Keypad(part)) }
        if let Look::Sparse(_) = look && let Some(part) = menu::at(p) { return Some(Hit::Menu(part)) }
        if look == Look::Compact && let Some(save) = draw::compact::file(p) { return Some(Hit::File(save)) }
        let d = self.display;
        // its arrows are buttons of its own
        if let Look::Machines(_) = look { return d.contains(p).then_some(Hit::List) }
        if !matches!(look, Look::Digital(_) | Look::Sparse(_)) && p.y > d.min.y && p.y < d.max.y {
            if (d.min.x - 28.0..d.min.x).contains(&p.x) { return Some(Hit::Preset(-1)); }
            if (d.min.x..d.max.x).contains(&p.x) { return Some(Hit::List); }
            if (d.max.x..d.max.x + 28.0).contains(&p.x) { return Some(Hit::Preset(1)); }
        }
        if let Some(i) = self.wheels.iter().position(|r| r.expand(5.0).contains(p)) { return Some(Hit::Wheel(i)) }
        if self.bender.is_some_and(|r| r.contains(p)) { return Some(Hit::Bender) }
        if let Some(i) = self.pads.iter().position(|r| r.contains(p)) { return Some(Hit::Pad(i)) }
        self.key_at(p).map(Hit::Key)
    }
}

struct Drag {
    hit: Hit,
    from: Pos2,
    value: f32,
    /// The bend last sent. Only a new one is, so that a hardware wheel still works while the lever is held.
    bend: f32,
    moved: bool,
    fine: bool,
    /// Where a joystick's other parameter was.
    up: f32,
}

/// Per-window state.
#[derive(Default)]
struct View {
    drag: Option<Drag>,
    hover: Option<Hit>,
    last_click: Option<(Hit, Instant)>,
    drawn: Vec<u32>,
    /// Where everything is with the deciders at these steps and this shape.
    layout: Option<(Vec<u8>, (u32, u32), (bool, u8, Option<u8>), Arc<Layout>)>,
    resize_to: Option<f32>,
    /// The preset list is open.
    list: bool,
    /// So is the effects' board. Never both.
    effects: bool,
    /// And so is the panel's lid.
    lid: bool,
    over_item: Option<usize>,
    /// The cable in the mouse's hand.
    loose: Option<cables::Loose>,
    /// How the others are drawn.
    shown: cables::Shown,
    /// How hard the finger on the ring was last known to press.
    force: Option<f32>,
    /// It has been known at least once.
    felt: bool,
    /// When it came down.
    pressed: Option<Instant>,
    /// The colour of the pins the next hole gets.
    pin: u8,
    /// What is under the mouse, whatever it drags. Nothing if it has left the window.
    under: Option<Hit>,
    tip: tip::Tip,
    lit: tip::Lit,
    deck: deck::Deck,
    desk: writer::Desk,
    chosen: grid::Desk,
    drums: machines::Desk,
    pad: keypad::Desk,
    menu: menu::Desk,
    studio: studio::Desk,
    monitor: monitor::Desk,
    glow: glow::Glow,
    circuit: circuit::Desk,
    /// The box that turns the glow on and off, while it is open.
    asks: Option<Rect>,
    over_asks: bool,
}

impl View {
    /// Which presets the list has: a card's 64 leave no room for the synth's own.
    fn listed(&self, look: Look) -> Option<bool> {
        matches!(look, Look::Sparse(_)).then_some(self.deck.cartridge)
    }
    /// The layout for the parts chosen now.
    fn place(&mut self, panel: &Panel, pedals: &[Pedal], size: (u32, u32), deciders: &[usize], ps: &[P1]) -> Arc<Layout> {
        let step = |i: usize| (ps[i].value() * ps[i].steps().unwrap_or(1) as f32).round() as u8;
        let now: Vec<u8> = deciders.iter().map(|i| step(*i)).collect();
        let view = (self.lid, self.studio.page.max(self.monitor.page), self.studio.module);
        match &self.layout {
            Some((then, was, seen, l)) if *then == now && *was == size && *seen == view => l.clone(),
            _ => {
                let l = Arc::new(Layout::new(panel, pedals, size, view.0, view.1, view.2, &step));
                self.layout = Some((now, size, view, l.clone()));
                l
            }
        }
    }
}

/// One parameter as the panel needs it.
struct P1 {
    id: String,
    ptr: ParamPtr,
}

/// Safety, for every `unsafe` below: the pointers come from `params`, which the editor's closure keeps alive.
impl P1 {
    fn value(&self) -> f32 { unsafe { self.ptr.unmodulated_normalized_value() } }
    fn plain(&self) -> f32 { self.plain_of(self.value()) }
    fn plain_of(&self, v: f32) -> f32 { unsafe { self.ptr.preview_plain(v) } }
    fn default(&self) -> f32 { unsafe { self.ptr.default_normalized_value() } }
    fn steps(&self) -> Option<usize> { unsafe { self.ptr.step_count() } }
    fn name(&self) -> &str { unsafe { self.ptr.name() } }
    fn text(&self, v: f32) -> String { unsafe { self.ptr.normalized_value_to_string(v, true) } }
    fn begin(&self, s: &ParamSetter) { unsafe { s.raw_context.raw_begin_set_parameter(self.ptr) } }
    /// In range, and for a stepped parameter its nearest step: the host would otherwise keep a value between two.
    fn snap(&self, v: f32) -> f32 {
        let v = v.clamp(0.0, 1.0);
        match self.steps() { Some(n) if n > 0 => (v * n as f32).round() / n as f32, _ => v }
    }
    fn set(&self, s: &ParamSetter, v: f32) { unsafe { s.raw_context.raw_set_parameter_normalized(self.ptr, self.snap(v)) } }
    fn end(&self, s: &ParamSetter) { unsafe { s.raw_context.raw_end_set_parameter(self.ptr) } }
    fn set_once(&self, s: &ParamSetter, v: f32) {
        self.begin(s);
        self.set(s, v);
        self.end(s);
    }
}

/// Whether a control without steps has its lowest value at the top: a paddle, and the pan faders of the `machines` look, with left at the top.
fn downwards(look: Look, k: Kind) -> bool {
    matches!((look, k), (_, Kind::Paddle(..)) | (Look::Machines(_), Kind::Centred))
}

/// Which entry of a `Pick` a value stands for; `n`: the parameter's steps after the first.
fn picked(list: &[Step], v: f32, n: usize) -> usize {
    let step = (v * n as f32).round() as u8;
    list.iter().position(|s| s.steps.contains(&step)).unwrap_or(0)
}

/// The list of presets: headings (no number) and entries, in columns over the controls. A bank starts a column.
/// `only`: the cartridge's alone, or all but those.
fn list_items(list: Rect, presets: &[Arc<Preset>], only: Option<bool>) -> Vec<(Rect, Option<usize>, &str)> {
    const ROW: f32 = 21.0;
    let area = Rect::from_min_max(list.min + vec2(10.0, 8.0), list.max - vec2(10.0, 32.0));
    let rows = (area.height() / ROW) as usize;
    let mut lines = Vec::new();
    let mut k = 0;
    let mut bank = "";
    for (i, p) in presets.iter().enumerate().filter(|(_, p)| only.is_none_or(|c| c == (p.bank == CARTRIDGE))) {
        if p.bank != bank {
            bank = &p.bank;
            k = usize::next_multiple_of(k, rows);
            lines.push((k, None, bank));
            k += 1;
        }
        lines.push((k, Some(i), p.name.as_str()));
        k += 1;
    }
    let columns = k.div_ceil(rows).max(4);
    let w = area.width() / columns as f32;
    let place = |k: usize| Rect::from_min_size(area.min + vec2((k / rows) as f32 * w, (k % rows) as f32 * ROW), vec2(w - 6.0, ROW));
    lines.into_iter().map(|(k, i, t)| (place(k), i, t)).collect()
}

/// `was` has the values that a partial preset leaves alone, if they aren't the present ones.
fn load_preset(s: &ParamSetter, ps: &[P1], preset: &Preset, was: Option<Vec<f32>>, library: Option<&Library>) {
    for (i, p) in ps.iter().enumerate() {
        let v = match preset.values.iter().find(|(id, _)| *id == p.id) {
            _ if library.is_some_and(|l| l.pressed.contains(&i)) => p.default(),
            Some((_, plain)) => unsafe { p.ptr.preview_normalized(*plain) },
            None if preset.partial => was.as_ref().map_or_else(|| p.value(), |w| w[i]),
            None if library.is_some_and(|l| l.kept.contains(&i)) => continue,
            None => p.default(),
        };
        if (v - p.value()).abs() > 1e-6 {
            p.set_once(s, v);
        }
    }
}

/// The panel for whatever shows it: a plug-in's window, or a page in a browser.
pub struct Canvas<P: Params> {
    ed: Editor<P>,
    ps: Vec<P1>,
    shapes: Vec<(u32, u32)>,
    deciders: Vec<usize>,
}
impl<P: Params> Canvas<P> {
    pub fn new(ed: Editor<P>) -> Self {
        let (shapes, deciders) = (ed.panel.shapes(), ed.panel.deciders());
        let ps = ed.params.param_map().into_iter().map(|(id, ptr, _)| P1 { id, ptr }).collect();
        Self { ed, ps, shapes, deciders }
    }
    /// Once, before the first `show`.
    pub fn dress(ctx: &egui::Context) {
        ctx.set_visuals(egui::Visuals::dark());
        ctx.set_fonts(draw::fonts());
    }
    /// The mouse has hold of something.
    pub fn held(&self, ctx: &egui::Context) -> bool {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<View>>>(egui::Id::new("panel")).clone()).lock().is_ok_and(|v| v.drag.is_some())
    }
    /// Takes the input and draws. A pass that would show what the last one did gives no shapes: the picture is then to stay.
    pub fn show(&self, ctx: &egui::Context, setter: &ParamSetter) {
        #[cfg(target_arch = "wasm32")]
        clock::set(ctx.input(|i| i.time));
        let view = ctx.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<View>>>(egui::Id::new("panel")).clone());
        let Ok(mut view) = view.lock() else { return };
        frame(ctx, setter, &self.ed, &self.ps, &self.shapes, &self.deciders, &mut view);
    }
    /// The size that it would like now, for whoever shows several panels in one window: a circuit needs more room than its pedal.
    pub fn wants(&self) -> (u32, u32) {
        if self.ed.circuit.as_ref().is_some_and(|c| c.is_open()) { circuit::SIZE } else { self.ed.panel.size }
    }
}

pub fn create<P: Params + 'static>(ed: Editor<P>) -> Option<Box<dyn nih_plug::prelude::Editor>> {
    let size = ed.size.clone();
    let canvas = Canvas::new(ed);
    create_egui_editor(size, (), |ctx, _| Canvas::<P>::dress(ctx), move |ctx, setter, _| canvas.show(ctx, setter))
}

/// One look at the mouse, the keys and the parameters, and a new picture if that shows something else.
fn frame<P: Params>(ctx: &egui::Context, setter: &ParamSetter, ed: &Editor<P>, ps: &[P1], shapes: &[(u32, u32)], deciders: &[usize], view: &mut View) {
    surface_to_params(ed, setter, ps, &mut view.deck.edited);
    if let Some(c) = ed.circuit.as_ref().filter(|c| c.is_open()) {
        // the panel is drawn afresh when it comes back
        view.drawn.clear();
        (view.drag, view.hover, view.under) = (None, None, None);
        return circuit::frame(ctx, setter, ed, ps, c, &mut view.circuit);
    }
    let by = ed.surface.take_patch_steps();
    if by != 0 { step_preset(setter, ed, ps, by, None) }
    let full = ctx.screen_rect();
    // the window's shape says which: a drawer is open if the window has room for it
    let off = |s: &(u32, u32)| (s.1 as f32 / s.0 as f32 - full.height() / full.width()).abs();
    let Some(&size) = shapes.iter().min_by(|a, b| off(a).total_cmp(&off(b))) else { return };
    let presets = ed.library.all();
    let layout = view.place(&ed.panel, &ed.pedals, size, deciders, ps);
    let scale = (full.width() / layout.size.x).min(full.height() / layout.size.y);
    let scrolled = input(ctx, setter, ed, ps, &layout, view, scale);
    // a click may have changed what is there
    let layout = view.place(&ed.panel, &ed.pedals, size, deciders, ps);
    if let Look::Keyed(k) = ed.panel.style.look { k.refresh(&mut view.pad, ps) }
    let screen = if let (Look::Monitor(m), Some(b)) = (ed.panel.style.look, &ed.surface.bank) { view.monitor.refresh(b, monitor::chosen(m, ps)); true } else { false };

    // Draw only when what is shown changed: an idle window then costs nothing.
    let sh = &ed.surface;
    let (time, at) = ctx.input(|i| (i.time, i.pointer.latest_pos().map(|p| (p.to_vec2() / scale).to_pos2())));
    let mut glow = std::mem::take(&mut view.glow);
    glow.look(|| draw::glow::played(ed.panel.style.look, ps, sh, view));
    view.glow = glow;
    let learning = sh.learning().is_some();
    let mouse = tip::watch(ed.panel.style.look, &layout, ps, &ed.cables, view, at, scrolled.map(Hit::Control));
    view.tip.step(time, if learning { Default::default() } else { mouse });
    view.lit.step(time, sh.take_turned());
    if let Some(s) = view.tip.wait(time).into_iter().chain(view.lit.wait(time)).min_by(f64::total_cmp) { ctx.request_repaint_after(std::time::Duration::from_secs_f64(s)) }
    let mut now: Vec<u32> = ps.iter().map(|p| p.value().to_bits()).collect();
    now.extend((0..ps.len()).map(|i| sh.ghost(i).map_or(0, f32::to_bits)));
    let number = |h: Option<Hit>| match h { Some(Hit::Control(i)) => i as u32, Some(Hit::Preset(d)) => 1000 + (d + 1) as u32, Some(Hit::List) => 1003, Some(Hit::Wheel(i)) => 1004 + i as u32, Some(Hit::Bender) => 1006, Some(Hit::Pad(i)) => 1007 + i as u32, Some(Hit::Effects) => 1010, Some(Hit::Lid) => 1011, Some(Hit::Ribbon) => 1012, Some(Hit::Cables) => 1013, Some(Hit::File(save)) => 1014 + save as u32, Some(Hit::Deck(p)) => 1100 + p.number(), Some(Hit::Write(p)) => 1200 + p.number(), Some(Hit::Jack(i)) => 1300 + i as u32, Some(Hit::Keypad(p)) => 1400 + p.number(), Some(Hit::Store(k)) => 1500 + k as u32, Some(Hit::Grid(p)) => 1700 + p.number(), Some(Hit::Menu(p)) => 1600 + p.number(), Some(Hit::Machines(p)) => 1800 + p.number(), Some(Hit::Studio(p)) => 1 << 24 | p.number(), Some(Hit::Monitor(p)) => 1 << 25 | p.number(), Some(Hit::Hole(r, c)) => 2000 + (r << 8 | c) as u32, Some(Hit::Circuit) => 1016, Some(Hit::Stock) => 1017, _ => 999 };
    let keys = sh.sounding();
    now.extend((0..4).map(|i| (keys >> (32 * i)) as u32));
    now.extend([
        sh.learning().map_or(999, |p| p as u32),
        sh.panel_pad.load(Relaxed) as u32,
        (layout.light.is_some() && sh.light.load(Relaxed)) as u32,
        sh.step.load(Relaxed) as u32,
        view.desk.mode as u32 + 4 * view.desk.step as u32 + 256 * view.desk.sure as u32,
        view.chosen.row as u32 + 256 * view.chosen.sure as u32,
        view.drums.digest(),
        match ed.panel.style.look { Look::Machines(m) => m.lit(sh), _ => 0 },
        sh.wheel(0).to_bits(),
        sh.wheel(1).to_bits(),
        number(view.hover),
        number(view.tip.shown().map(|t| t.0)),
        view.tip.turned().map_or(999, |i| i as u32),
        view.pad.digest(),
        match view.drag.as_ref().map(|d| d.hit) { Some(Hit::Keypad(p)) => p.number(), Some(Hit::Menu(p)) => 100 + p.number(), _ => 999 },
        view.effects as u32 + 2 * view.lid as u32,
        sh.ribbon().map_or(9, f32::to_bits),
        view.list as u32 + view.over_item.map_or(0, |i| 2 + 2 * i as u32),
        full.width().to_bits(),
        full.height().to_bits(),
        ctx.pixels_per_point().to_bits(),
        view.resize_to.unwrap_or(0.0).to_bits(),
    ]);
    let preset = ed.preset.read().map(|p| p.clone()).unwrap_or_default();
    now.extend(sh.readings().map(f32::to_bits));
    if view.effects { now.extend(draw::pedals::shown(sh)) }
    now.extend(preset.bytes().map(u32::from));
    view.deck.digest(&mut now);
    view.menu.digest(&mut now);
    let studio = matches!(ed.panel.style.look, Look::Studio(_));
    let moved = studio && view.studio.moved(sh) || screen && view.monitor.moved(sh);
    now.push(sh.tape.as_ref().map_or(0, |t| t.version()));
    monitor::compose::digest(sh, &view.monitor.paper, &mut now);
    view.studio.digest(&mut now);
    view.monitor.digest(&mut now);
    cables::digest(&ed.cables, view, &mut now);
    view.lit.digest(&mut now);
    now.push(view.pin as u32);
    now.push(ed.circuit.as_ref().is_some_and(|c| c.bench.is_changed()) as u32);
    view.glow.digest(&mut now);
    now.extend(view.asks.iter().flat_map(|r| [r.min.x.to_bits(), r.min.y.to_bits(), view.over_asks as u32]));
    now.push(Arc::as_ptr(&presets) as usize as u32);
    if now == view.drawn && !moved {
        return;
    }
    view.drawn = now;
    if studio { view.studio.look(sh) }
    if screen { view.monitor.look(sh) }
    ctx.request_repaint();
    draw::panel(ctx, scale, &ed.panel, &ed.pedals, &layout, ps, sh, view, &preset, &ed.library, &ed.cables);
    if let Some(c) = &ed.circuit { draw::circuit(ctx, scale, &ed.panel, circuit::places(c), c.bench.is_changed(), view.hover) }
    if view.list { draw::list(ctx, scale, &ed.panel, &layout, &list_items(layout.list, &presets, view.listed(ed.panel.style.look)), view.over_item, &preset, view.over_item.and_then(|i| presets.get(i)).map_or("", |p| &p.about)) }
    if let Some(r) = view.asks { draw::question(ctx, scale, &ed.panel, r, view.glow.on, view.over_asks) }
}

/// Sends hardware moves on to the host's parameters, and saves newly learned bindings.
/// They also go into `edited`, the values put aside while the original is compared; a new patch ends that.
fn surface_to_params<P: Params>(ed: &Editor<P>, s: &ParamSetter, ps: &[P1], edited: &mut Option<Vec<f32>>) {
    for (i, p) in ps.iter().enumerate() {
        if let Some(v) = ed.surface.to_commit(i, p.value()) {
            // a switch settles on a step: commit the value the parameter will really have
            p.set_once(s, v);
            ed.surface.committed(i, v);
            if let Some(e) = edited { e[i] = v }
        }
        ed.surface.arrived(i, p.value());
    }
    if let (Some(name), Ok(mut p)) = (ed.surface.pending_name.lock().ok().and_then(|mut n| n.take()), ed.preset.write()) {
        *p = name;
        *edited = None;
    }
    if let Some((ch, cc, i)) = ed.surface.take_learned() {
        if let (Ok(mut b), Some(p)) = (ed.bindings.write(), ps.get(i)) {
            b.retain(|x| x.2 != p.id && (x.0, x.1) != (ch, cc));
            b.push((ch, cc, p.id.clone()));
        }
    }
}

fn choose<P: Params>(s: &ParamSetter, ed: &Editor<P>, ps: &[P1], preset: &Preset, was: Option<Vec<f32>>) {
    load_preset(s, ps, preset, was, Some(&ed.library));
    // the engine of a matrix is to know that a patch came, whatever pins were in
    if !preset.partial && (ed.cables.is_matrix() || ed.cables.cables() != preset.cables) {
        ed.cables.set(&preset.cables);
        cables::changed(s, ps);
    }
    if let Some(notes) = preset.sequence.as_ref().or(ed.surface.empty(preset.partial).as_ref()) {
        ed.surface.play_back(notes);
        cables::changed(s, ps);
    }
    if let Some(names) = &preset.sounds && ed.surface.bank.is_some() {
        ed.surface.take_sounds(names);
        cables::changed(s, ps);
    }
    rename(ed, &preset.name);
}
fn rename<P: Params>(ed: &Editor<P>, name: &str) {
    if let Ok(mut p) = ed.surface.pending_name.lock() { *p = None }
    if let Ok(mut p) = ed.preset.write() { *p = name.into() }
}
/// The preset this many places on from the current one, or the first.
fn step_preset<P: Params>(s: &ParamSetter, ed: &Editor<P>, ps: &[P1], step: i32, was: Option<Vec<f32>>) {
    let list = ed.library.all();
    let name = ed.preset.read().map(|p| p.clone()).unwrap_or_default();
    let next = list.iter().position(|p| p.name == name).map_or(0, |c| (c as i32 + step).rem_euclid(list.len() as i32) as usize);
    choose(s, ed, ps, &list[next], was);
}

/// The mouse on a ring: its place is the parameter's, and the engine hears of the finger. Gives the place.
fn ring(s: &ParamSetter, sh: &Shared, p: &P1, by: &P1, at: Pos2, v: &mut View) -> f32 {
    let (to, high) = draw::table::finger(at);
    // a trackpad that has told before will tell again: a soft press must not begin as loud as its place is high
    let soon = v.felt && v.pressed.is_some_and(|t| t.elapsed().as_millis() < 100);
    v.force = force::now().or(v.force);
    v.felt |= v.force.is_some();
    let hard = v.force.or(soon.then_some(0.0));
    let forced = (by.value() * by.steps().unwrap_or(1) as f32).round() == 1.0;
    sh.press_ribbon(hard.filter(|_| forced).unwrap_or(high));
    if to != p.value() { p.set(s, to) }
    sh.touch_ribbon(Some(to));
    to
}

/// The mouse on a pad: the lower, the harder.
fn press(sh: &Shared, pad: Rect, i: usize, at: Pos2, sent: &mut f32) {
    let hard = ((at.y - pad.min.y) / pad.height()).clamp(0.02, 1.0);
    match i {
        1 => sh.push_modulation(hard),
        _ => {
            let bend = hard * (i as f32 - 1.0);
            // only a new one is sent, so that a hardware wheel still works while the pad is held
            if bend != *sent {
                *sent = bend;
                sh.move_wheel(0, bend);
            }
        }
    }
}

/// A key, or a button that plays a drum.
fn played_with(h: Hit) -> bool {
    matches!(h, Hit::Key(_) | Hit::Grid(grid::Part::Name(_)) | Hit::Machines(machines::Part::Drum(_)))
}

/// Gives the control that the mouse's wheel has turned, if it has.
fn input<P: Params>(ctx: &egui::Context, s: &ParamSetter, ed: &Editor<P>, ps: &[P1], l: &Layout, v: &mut View, scale: f32) -> Option<usize> {
    let sh = &ed.surface;
    let (pos, pressed, down, secondary, fine, wheel, escape) = ctx.input(|i| {
        let wheel: f32 = i.events.iter().map(|e| match e {
            egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta, .. } => delta.y,
            egui::Event::MouseWheel { delta, .. } => delta.y / 20.0,
            _ => 0.0,
        }).sum();
        // a Mac turns a wheel with Shift into one that goes sideways, and egui-baseview turns that round
        let aside = |i: &egui::InputState| -> f32 {
            i.events.iter().map(|e| match e { egui::Event::MouseWheel { unit, delta, .. } if delta.y == 0.0 => -delta.x / if *unit == egui::MouseWheelUnit::Line { 1.0 } else { 20.0 }, _ => 0.0 }).sum()
        };
        let wheel = if wheel == 0.0 && i.modifiers.shift && matches!(ed.panel.style.look, Look::Studio(_)) { aside(i) } else { wheel };
        // a button that came up outside the window, when the same look hears that the mouse has left
        let up = || i.events.iter().rev().find_map(|e| match e { egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, .. } => Some(*pos), _ => None });
        (i.pointer.latest_pos().or_else(up), i.pointer.primary_pressed(), i.pointer.primary_down(), i.pointer.secondary_pressed(),
         i.modifiers.shift || i.modifiers.command, wheel, i.key_pressed(egui::Key::Escape))
    });
    if escape {
        sh.learn(None);
        (v.list, v.effects, v.asks) = (false, false, None);
    }
    deck::attend(s, ed, ps, v);
    if let Look::Studio(st) = ed.panel.style.look {
        studio::typed(ctx, &mut v.studio);
        studio::within(st, &ed.cables, &mut v.studio);
    }
    if let Look::Monitor(m) = ed.panel.style.look {
        monitor::typed(ctx, s, ed, m, ps, &mut v.monitor);
        monitor::attend(ctx, s, ed, m, ps, &mut v.monitor);
    }
    // without a mouse too, what it held is let go
    let held = v.drag.as_ref().filter(|_| !down).map(|d| d.from);
    let Some(at) = pos.map(|p| (p.to_vec2() / scale).to_pos2()).or(held) else {
        // it has left the window
        (v.under, v.over_item, v.over_asks, v.hover) = (None, None, false, v.drag.as_ref().map(|d| d.hit));
        return None;
    };
    v.over_asks = v.asks.is_some_and(|r| r.contains(at));
    if v.asks.is_some() && (pressed || secondary) {
        // a click anywhere closes it, and does nothing else
        v.asks = None;
        if pressed && v.over_asks {
            let on = v.glow.setting.on();
            v.glow.setting.set(!on);
        }
        return None;
    }
    let mut hit = l.hit(ed.panel.style.look, v.effects, at);
    if let (None, Look::Studio(st)) = (hit, ed.panel.style.look) { hit = studio::at(st, &ed.cables, l, &v.studio, at).map(Hit::Studio) }
    if let (None, Look::Monitor(_)) = (hit, ed.panel.style.look) { hit = monitor::at(&v.monitor, at).map(Hit::Monitor) }
    if let (None | Some(Hit::Control(_)), Some(c)) = (hit, &ed.circuit) { hit = circuit::hit(c, at).or(hit) }
    if v.over_asks { hit = None }
    v.under = hit;
    v.over_item = None;
    if v.list && v.drag.is_none() {
        // the list covers the controls; a click anywhere closes it
        let presets = ed.library.all();
        v.over_item = list_items(l.list, &presets, v.listed(ed.panel.style.look)).iter().find(|(r, i, _)| i.is_some() && r.contains(at)).and_then(|x| x.1);
        if matches!(hit, Some(Hit::Control(_) | Hit::Deck(_) | Hit::Lid | Hit::File(_) | Hit::Write(_) | Hit::Grid(_) | Hit::Machines(_) | Hit::Jack(_) | Hit::Keypad(_) | Hit::Hole(..) | Hit::Store(_) | Hit::Menu(_) | Hit::Studio(_) | Hit::Monitor(_))) && l.list.contains(at) { hit = None }
        if pressed && hit != Some(Hit::List) {
            v.list = matches!(hit, Some(Hit::Preset(_) | Hit::Machines(machines::Part::Back | machines::Part::On) | Hit::Key(_) | Hit::Wheel(_) | Hit::Bender | Hit::Pad(_) | Hit::Ribbon));
            if let Some(i) = v.over_item {
                let was = v.deck.edited.take();
                v.menu.keep(ed, was.clone().unwrap_or_else(|| ps.iter().map(P1::value).collect()));
                choose(s, ed, ps, &presets[i], was);
            }
        }
    }
    v.hover = v.drag.as_ref().map(|d| d.hit).or(hit);
    let kind = |i: usize| l.controls.iter().chain(&l.pedals).find(|c| c.index == i);

    if secondary && !ed.panel.style.look.is_effect() {
        if v.drag.is_none() && !v.list && hit.is_some_and(played_with) { v.asks = Some(draw::glow::asks(at, l.size)) }
        if let Some(Hit::Control(i)) = hit {
            // a joystick has two: beside its middle the one for sideways, above and below it the other
            let i = match kind(i) {
                Some(Placed { kind: Kind::Stick(y), rect, .. }) if { let d = at - rect.center(); d.y.abs() > d.x.abs() } => *y,
                _ => i,
            };
            if fine {
                sh.unbind(i);
                if let Ok(mut b) = ed.bindings.write() {
                    b.retain(|x| x.2 != ps[i].id);
                    // an empty CC marks "unbound on purpose", so the default binding does not come back
                    b.push((0, 0xff, ps[i].id.clone()));
                }
            } else {
                sh.learn(if sh.learning() == Some(i) { None } else { Some(i) });
            }
        }
    }
    // the first touch of a control while voices are compared brings the edited one back
    if (pressed || wheel != 0.0) && matches!(hit, Some(Hit::Control(_))) && let Some(e) = v.deck.edited.take() {
        deck::put(s, ps, &e);
        return None;
    }
    let mut scrolled = None;
    let pad = |i: usize| kind(i).is_some_and(|c| matches!(c.kind, Kind::Pad(_)));
    if wheel != 0.0 {
        if let (Look::Studio(st), Some(Hit::Studio(part))) = (ed.panel.style.look, hit) { studio::wheel(st, &ed.cables, &mut v.studio, Some(part), wheel, fine) }
        if hit == Some(Hit::Wheel(1)) {
            sh.move_wheel(1, (sh.wheel(1) + wheel * if fine { 0.002 } else { 0.02 }).clamp(0.0, 1.0));
        }
        // the wheel must not run over RECORD, which empties the tape or the sequence
        let keys = |i: usize| match ed.panel.style.look {
            Look::Reels | Look::Suitcase => kind(i).is_some_and(|c| matches!(c.kind, Kind::Choice(_))),
            Look::Studio(st) => i == st.run as usize || kind(i).is_some_and(|c| c.kind == Kind::Button),
            _ => false,
        };
        if let Some(Hit::Control(i)) = hit && !pad(i) && !keys(i) && kind(i).is_none_or(|c| !matches!(c.kind, Kind::Steps | Kind::Holes(_) | Kind::Ring(_))) {
            let p = &ps[i];
            let next = match p.steps() {
                Some(n) if let Some(Placed { kind: Kind::Slide(names), .. }) = kind(i) => {
                    // along the switch, whatever order the parameter has
                    let now = names.iter().position(|x| x.1 as usize == (p.value() * n as f32).round() as usize).unwrap_or(0);
                    names[(now as f32 + wheel.signum()).clamp(0.0, n as f32) as usize].1 as f32 / n as f32
                }
                Some(n) if let Some(Placed { kind: Kind::Pick(list), .. }) = kind(i) => {
                    let now = picked(list, p.value(), n) as f32 - wheel.signum();
                    list[now.clamp(0.0, list.len() as f32 - 1.0) as usize].steps[0] as f32 / n.max(1) as f32
                }
                Some(n) => {
                    // a slide switch and a paddle count downwards, and so do the rows of pins
                    let up = if matches!(kind(i), Some(Placed { kind: Kind::Switch(_) | Kind::Pins(_) | Kind::Paddle(..), .. })) { -1.0 } else { 1.0 };
                    p.value() + up * wheel.signum() / n as f32
                }
                None => p.value() + wheel * if kind(i).is_some_and(|c| downwards(ed.panel.style.look, c.kind)) { -1.0 } else { 1.0 } * if fine { 0.002 } else { 0.02 },
            };
            p.set_once(s, next);
            scrolled = Some(i);
        }
    }
    if pressed {
        v.studio.typing = false;
        if let Look::Monitor(m) = ed.panel.style.look && hit != Some(Hit::Monitor(monitor::Part::Name)) { monitor::name_it(s, ed, m, ps, &mut v.monitor) }
        let Some(h) = hit else { return scrolled };
        let double = v.last_click.is_some_and(|(x, t)| x == h && t.elapsed().as_millis() < 350);
        v.last_click = Some((h, Instant::now()));
        let (mut value, mut up) = (0.0, 0.0);
        // PATTERN CLEAR asks again unless its second press comes next
        if h != Hit::Write(writer::Part::Clear) { v.desk.sure = false }
        if h != Hit::Grid(grid::Part::Clear) { v.chosen.sure = false }
        v.drums.pressed(if let Hit::Machines(part) = h { Some(part) } else { None });
        if !matches!(h, Hit::Studio(studio::Part::Tool(i)) if i == v.studio.roll.sure) { v.studio.roll.sure = 0 }
        match h {
            Hit::Control(i) if pad(i) => sh.panel_pad.store(i as u16, Relaxed),
            Hit::Control(i) => {
                let p = &ps[i];
                p.begin(s);
                value = p.value();
                if let Some(Kind::Stick(y)) = kind(i).map(|c| c.kind) {
                    ps[y].begin(s);
                    if double { ps[y].set(s, ps[y].default()) }
                    up = ps[y].value();
                }
                if let Some(Kind::Ring(by)) = kind(i).map(|c| c.kind) {
                    (v.force, v.pressed) = (None, Some(Instant::now()));
                    value = ring(s, sh, p, &ps[by], at, v);
                } else if let Some(v) = kind(i).filter(|_| fine).and_then(|c| draw::outboard::beside(c, p.value(), at)) {
                    value = v;
                    p.set(s, value);
                } else if let Some(v) = kind(i).and_then(|c| draw::pointed(ed.panel.style.look, c, p, at, false)) {
                    if let (Look::Plated(w), Some(Kind::Column(_))) = (ed.panel.style.look, kind(i).map(|c| c.kind)) { writer::cell(s, w, ps, i, value, v) }
                    value = v;
                    p.set(s, value);
                } else if kind(i).is_some_and(|c| c.kind.is_button()) {
                    value = 1.0 - p.value().round();
                    p.set(s, value);
                } else if let (Some(n @ 1..=3), Some(Kind::Value)) = (p.steps(), kind(i).map(|c| c.kind)) {
                    // round and round
                    value = ((p.value() * n as f32).round() as usize + 1) as f32 % (n + 1) as f32 / n as f32;
                    p.set(s, value);
                } else if double {
                    value = p.default();
                    p.set(s, value);
                }
            }
            Hit::Key(n) => {
                let sounds = match ed.panel.style.look {
                    Look::Plated(w) if v.desk.mode == writer::Mode::Pitch => writer::key(s, w, ps, sh, &mut v.desk, n),
                    _ => Some(n),
                };
                if let Some(n) = sounds { sh.panel_note.store(n, Relaxed) }
            }
            Hit::Wheel(i) => {
                if double { sh.move_wheel(i, 0.0) }
                value = sh.wheel(i);
            }
            Hit::Bender => value = sh.wheel(0),
            Hit::Pad(i) => {
                value = sh.wheel(0);
                press(sh, l.pads[i], i, at, &mut value);
            }
            Hit::List => (v.list, v.effects) = (!v.list, false),
            Hit::Effects => v.effects = !v.effects,
            Hit::Cables => v.shown = v.shown.next(),
            Hit::Lid => (v.lid, v.effects) = (!v.lid, false),
            Hit::File(save) => v.deck.file(ed, save),
            Hit::Ribbon => sh.touch_ribbon(Some(draw::touring::along(at))),
            Hit::Preset(step) => step_preset(s, ed, ps, step, None),
            Hit::Deck(part) => value = deck::press(s, ed, ps, l, v, part),
            Hit::Write(part) => if let Look::Plated(w) = ed.panel.style.look { writer::press(s, ed, w, ps, l, &mut v.desk, part) }
            Hit::Grid(part) => match ed.panel.style.look {
                Look::Gridded(g) => grid::press(s, ed, g, ps, l, &mut v.chosen, part),
                Look::Buttoned(b) => buttons::press(s, ed, b, ps, l, &mut v.chosen, part),
                Look::Boxed(b) => boxed::press(s, ed, b, ps, l, &mut v.chosen, part),
                Look::Slabs(b) => slabs::press(ed, b, part),
                _ => {}
            },
            Hit::Machines(part) => if let Look::Machines(m) = ed.panel.style.look { machines::press(s, ed, m, ps, l, &mut v.drums, part) }
            Hit::Jack(i) => v.loose = Some(cables::Loose::pick(&ed.cables, i, at)),
            Hit::Keypad(part) => if let Look::Keyed(k) = ed.panel.style.look { keypad::press(s, ed, k, ps, l, &mut v.pad, part) }
            Hit::Hole(r, c) => {
                cables::poke(&ed.cables, r, c, v.pin);
                cables::changed(s, ps);
            }
            Hit::Store(k) => v.pin = k,
            Hit::Studio(part) => if let Look::Studio(st) = ed.panel.style.look { studio::press(s, ed, st, ps, v, part, at) }
            Hit::Monitor(part) => if let Look::Monitor(m) = ed.panel.style.look { monitor::press(s, ed, m, ps, &mut v.monitor, part, at) }
            Hit::Menu(part) => if let Look::Sparse(m) = ed.panel.style.look { value = menu::press(s, ed, m, ps, l, v, part) }
            Hit::Stock => if let Some(c) = &ed.circuit { circuit::stock(s, ps, c) },
            // it opens when the button comes up, so that the mouse isn't held over what comes
            Hit::Circuit | Hit::Corner | Hit::Board => {}
        }
        v.drag = Some(Drag { hit: h, from: at, value, bend: value, moved: false, fine, up });
        return scrolled;
    }
    let Some(d) = v.drag.as_mut() else { return scrolled };
    if down {
        match d.hit {
            Hit::Control(i) => {
                let p = &ps[i];
                if fine != d.fine {
                    (d.from, d.value, d.fine) = (at, p.value(), fine);
                    if let Some(Kind::Stick(y)) = kind(i).map(|c| c.kind) { d.up = ps[y].value() }
                }
                let Some(c) = kind(i) else { return scrolled };
                if let Kind::Ring(by) = c.kind {
                    ring(s, sh, p, &ps[by], at, v);
                    return scrolled;
                }
                d.moved |= (at - d.from).length() > 2.0;
                if !d.moved { return scrolled }
                let new = match c.kind {
                    // the pin has just been taken out: a hand that shakes doesn't put it back
                    Kind::Pins(_) if p.value() == 0.0 && (at.y - d.from.y).abs() < Kind::PIN => return scrolled,
                    Kind::Switch(_) | Kind::Slide(_) | Kind::Pins(_) => match draw::pointed(ed.panel.style.look, c, p, at, true) { Some(v) => v, None => return scrolled },
                    k if tip::still(k, p.steps()) => return scrolled,
                    Kind::Stick(y) => {
                        let by = (at - d.from) / draw::suitcase::THROW * if fine { 0.1 } else { 1.0 };
                        if ps[y].snap(d.up - by.y) != ps[y].value() { ps[y].set(s, d.up - by.y) }
                        d.value + by.x
                    }
                    Kind::Across => d.value + (at.x - d.from.x) / draw::fader_travel(ed.panel.style.look, c.rect) * if fine { 0.1 } else { 1.0 },
                    k => {
                        let travel = match k {
                            Kind::Fader | Kind::Centred | Kind::Slider(..) => draw::fader_travel(ed.panel.style.look, c.rect),
                            Kind::Paddle(..) if matches!(ed.panel.style.look, Look::Drawbars(_)) => draw::drawbars::THROW,
                            Kind::Paddle(..) => draw::touring::THROW,
                            // a long scale moves at least 1.5 points a step
                            Kind::Stepper => (1.5 * p.steps().unwrap_or(0) as f32).max(180.0),
                            _ => 180.0,
                        };
                        let way = if downwards(ed.panel.style.look, k) { -1.0 } else { 1.0 };
                        d.value + way * (d.from.y - at.y) / travel * if fine { 0.1 } else { 1.0 }
                    }
                };
                if p.snap(new) != p.value() { p.set(s, new) }
            }
            Hit::Wheel(i) => {
                if fine != d.fine { (d.from, d.value, d.fine) = (at, sh.wheel(i), fine) }
                // the pitch wheel's travel is twice as long in value
                let v = d.value + (d.from.y - at.y) / 50.0 * if i == 0 { 2.0 } else { 1.0 } * if fine { 0.1 } else { 1.0 };
                sh.move_wheel(i, v.clamp(if i == 0 { -1.0 } else { 0.0 }, 1.0));
            }
            Hit::Bender => {
                let to = (d.value + (at.x - d.from.x) / draw::moulded::BEND).clamp(-1.0, 1.0);
                if to != d.bend {
                    d.bend = to;
                    sh.move_wheel(0, to);
                }
                // a little slack, so that bending alone adds no modulation
                let push = (d.from.y - at.y - 6.0) / 30.0;
                d.moved |= push > 0.0;
                if d.moved { sh.push_modulation(push.max(0.0)) }
            }
            Hit::Pad(i) => press(sh, l.pads[i], i, at, &mut d.bend),
            // a button that writes has written once
            Hit::Key(_) if v.desk.mode == writer::Mode::Pitch => {}
            Hit::Key(_) => {
                if let Some(n) = l.key_at(at) { sh.panel_note.store(n, Relaxed) }
            }
            Hit::Deck(part) => {
                if fine != d.fine { (d.from, d.value, d.fine) = (at, deck::held(ed, ps, &v.deck), fine) }
                deck::drag(s, ed, ps, &v.deck, part, d.value, d.from.y - at.y, fine);
            }
            Hit::Menu(part) => if let Look::Sparse(m) = ed.panel.style.look {
                if fine != d.fine { (d.from, d.value, d.fine) = (at, menu::held(m, ps, &v.menu), fine) }
                menu::drag(s, m, ps, &v.menu, part, d.value, (d.from.y - at.y) * if fine { 0.1 } else { 1.0 });
            },
            Hit::Jack(_) => {
                d.moved |= (at - d.from).length() > 3.0;
                if let Some(c) = v.loose.as_mut().filter(|_| d.moved) && c.pull(&ed.cables, at) { cables::changed(s, ps) }
            }
            Hit::Corner => {
                let want: Vec2 = at.to_vec2() * scale;
                v.resize_to = Some((want.x / l.size.x).clamp(MIN_SCALE, MAX_SCALE));
            }
            Hit::Ribbon => sh.touch_ribbon(Some(draw::touring::along(at))),
            Hit::Monitor(part) => if let Look::Monitor(m) = ed.panel.style.look { monitor::drag(s, ed, m, ps, &mut v.monitor, part, at) },
            Hit::Studio(part) => if studio::drag(&ed.cables, sh, &mut v.studio, part, at) { cables::changed(s, ps) },
            Hit::Preset(_) | Hit::List | Hit::Effects | Hit::Cables | Hit::Board | Hit::Lid | Hit::Write(_) | Hit::Grid(_) | Hit::Machines(_) | Hit::Keypad(_) | Hit::Hole(..) | Hit::Store(_) | Hit::File(_) | Hit::Circuit | Hit::Stock => {}
        }
        return scrolled;
    }
    // the button came up
    match d.hit {
        Hit::Control(i) if pad(i) => sh.panel_pad.store(synth_surface::NO_PARAM, Relaxed),
        Hit::Control(i) => {
            ps[i].end(s);
            match kind(i).map(|c| c.kind) {
                Some(Kind::Stick(y)) => ps[y].end(s),
                Some(Kind::Ring(_)) => sh.touch_ribbon(None),
                _ => {}
            }
        }
        Hit::Key(_) | Hit::Grid(_) | Hit::Machines(_) => sh.panel_note.store(0xff, Relaxed),
        Hit::Wheel(0) if ed.panel.style.wheel_stays() => {}
        Hit::Wheel(0) => sh.move_wheel(0, 0.0), // sprung
        Hit::Wheel(_) => {}
        Hit::Bender => {
            if d.bend != d.value { sh.move_wheel(0, 0.0) }
            sh.release_modulation();
        }
        Hit::Pad(1) => sh.release_modulation(),
        Hit::Pad(_) => sh.move_wheel(0, 0.0),
        Hit::Corner => if let Some(k) = v.resize_to.take() {
            ed.size.set_requested_size(((l.size.x * k) as u32, (l.size.y * k) as u32));
        },
        Hit::Deck(part) => deck::release(s, ed, ps, &v.deck, part),
        Hit::Menu(part) => if let Look::Sparse(m) = ed.panel.style.look { menu::release(s, m, ps, &mut v.menu, part) },
        Hit::Ribbon => sh.touch_ribbon(None),
        Hit::Preset(_) | Hit::List | Hit::Effects | Hit::Cables | Hit::Board | Hit::Lid | Hit::File(_) | Hit::Write(_) | Hit::Keypad(_) | Hit::Hole(..) | Hit::Store(_) | Hit::Stock => {}
        Hit::Circuit => if let Some(c) = ed.circuit.as_ref().filter(|_| hit == Some(Hit::Circuit)) { c.show(&ed.size, ed.panel.size) },
        Hit::Studio(_) => v.studio.roll.let_go(),
        Hit::Monitor(part) => monitor::release(sh, s, ps, &mut v.monitor, part),
        Hit::Jack(_) => if let Some(c) = v.loose.take() && c.drop(&ed.cables, l.jack_at(at)) { cables::changed(s, ps) },
    }
    v.drag = None;
    scrolled
}
