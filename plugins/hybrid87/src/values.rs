//! Every setting: its id, its names, its range in the original's own numbers, and the byte that holds it in the original's memory.
//!
//! The order is that of the parameters, so new ones go at the end of the last table.
use synth_dsp::hybrid::{eight, rooms::ROOMS, sounds};

/// How a value is written.
#[derive(Clone, Copy)]
pub enum Show {
    Number,
    List(&'static [&'static str]),
    /// A key, 0 being this one of MIDI's.
    Key(i32),
    /// Below or above a key.
    Bias,
    Sound,
    Chorus,
    Room,
    Hertz(&'static [u16]),
    /// 0..1, shown as 0 to 10; the only kind that is not a whole number.
    Amount,
}
pub struct Value {
    pub name: &'static str,
    /// Under its box on the panel.
    pub label: &'static str,
    pub lo: i32,
    pub hi: i32,
    pub start: f32,
    /// Its place in its block of 64 bytes, where the byte 0 means `lo`; `OURS` if the original has none.
    pub byte: u8,
    pub show: Show,
}
pub const OURS: u8 = 255;

pub const OFF_ON: &[&str] = &["Off", "On"];
const FOLLOW: &[&str] = &["-1", "-1/2", "-1/4", "0", "1/8", "1/4", "3/8", "1/2", "5/8", "3/4", "7/8", "1", "5/4", "3/2", "2", "s1", "s2"];
const FOLLOW_15: &[&str] = &["-1", "-1/2", "-1/4", "0", "1/8", "1/4", "3/8", "1/2", "5/8", "3/4", "7/8", "1", "5/4", "3/2", "2"];
const LFO_MODES: &[&str] = &["Off", "+", "-", "A&L"];
const ENV_MODES: &[&str] = &["Off", "+", "-"];
const BEND_MODES: &[&str] = &["Off", "Key", "Norm"];
const LFOS: &[&str] = &["+1", "-1", "+2", "-2", "+3", "-3"];
const LFO_WAVES: &[&str] = &["Tri", "Saw", "Squ", "Rnd"];
const SYNCS: &[&str] = &["Off", "On", "Key"];
const LOW_HZ: &[u16] = &[63, 75, 88, 105, 125, 150, 175, 210, 250, 300, 350, 420, 500, 600, 700, 840];
const HIGH_HZ: &[u16] = &[250, 300, 350, 420, 500, 600, 700, 840, 1000, 1200, 1400, 1700, 2000, 2400, 2800, 3400, 4000, 4800, 5700, 6700, 8000, 9500];
const QS: &[&str] = &["0.3", "0.5", "0.7", "1.0", "1.4", "2.0", "3.0", "4.2", "6.0"];
const PEDALS: &[&str] = &["U", "L", "UL"];
/// The original's two modes on two MIDI channels are left out: a host has a track for each sound.
pub const KEY_MODES: &[&str] = &["Whole", "Dual", "Split", "Whole Solo", "Dual Solo", "Split U Solo", "Split L Solo"];
pub const STRUCTURES: usize = 7;

pub fn low_hz(v: f32) -> f32 { LOW_HZ[(v as usize).min(15)] as f32 }
pub fn high_hz(v: f32) -> f32 { HIGH_HZ[(v as usize).min(21)] as f32 }
pub fn q(v: f32) -> f32 { [0.3, 0.5, 0.7, 1.0, 1.4, 2.0, 3.0, 4.2, 6.0][(v as usize).min(8)] }
/// How far the pitch or cutoff goes along with the keys.
pub fn follow(v: f32) -> f32 {
    [-1.0, -0.5, -0.25, 0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0, 1.25, 1.5, 2.0, 1.0 + 1.0 / 1200.0, 1.0 + 5.0 / 1200.0][(v as usize).min(16)]
}

fn key(n: i32) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    // middle C is C3, as on every synth here
    format!("{}{}", NAMES[n.rem_euclid(12) as usize], n.div_euclid(12) - 2)
}
impl Show {
    pub fn text(&self, v: i32) -> String {
        match self {
            Self::Number => v.to_string(),
            Self::List(l) => l.get(v as usize).copied().unwrap_or("?").into(),
            Self::Key(from) => key(from + v),
            Self::Bias => format!("{}{}", if v < 64 { '<' } else { '>' }, key(33 + v % 64)),
            Self::Sound => sounds::NAMES.get(v as usize).copied().unwrap_or("?").into(),
            Self::Chorus => eight::NAMES.get(v as usize).copied().unwrap_or("?").into(),
            Self::Room => ROOMS.get(v as usize).map_or("?", |r| r.0).into(),
            Self::Hertz(l) => l.get(v as usize).map_or("?".into(), |hz| if *hz < 1000 { hz.to_string() } else { format!("{:.1}k", *hz as f32 / 1000.0) }),
            Self::Amount => format!("{:.1}", v as f32 / 10.0),
        }
    }
}

macro_rules! ids {
    ($p:literal, $($id:ident)*) => { [$(concat!($p, stringify!($id))),*] };
}
macro_rules! table {
    ($(#[$doc:meta])* $Name:ident $TABLE:ident $COUNT:ident $list:ident; $($id:ident $name:literal $label:literal $lo:literal $hi:literal $start:literal $byte:tt $show:expr;)*) => {
        $(#[$doc])*
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum $Name { $($id),* }
        pub const $COUNT: usize = [$(stringify!($id)),*].len();
        pub static $TABLE: [Value; $COUNT] = [$(Value { name: $name, label: $label, lo: $lo, hi: $hi, start: $start as f32, byte: $byte, show: $show }),*];
        macro_rules! $list { ($p:literal) => { ids!($p, $($id)*) } }
    };
}
use Show::*;

table! {
    /// One of a tone's two partials. `wave` to `amp_touch`: WG, TVF and TVA are the original's names for pitch and wave, filter, and level.
    Pa PARTIAL PARTIALS partial_ids;
    coarse "WG Coarse" "Coarse" 0 72 36 0 Key(24);
    fine "WG Fine" "Fine" -50 50 0 1 Number;
    follow "WG Keyfollow" "Keyfollow" 0 16 11 2 List(FOLLOW);
    lfo_mode "WG LFO Mode" "LFO mode" 0 3 1 3 List(LFO_MODES);
    env_mode "WG P-Env Mode" "P-ENV" 0 2 0 4 List(ENV_MODES);
    bend_mode "WG Bender Mode" "Bender" 0 2 1 5 List(BEND_MODES);
    wave "WG Wave" "Wave" 0 1 1 6 List(&["Square", "Saw"]);
    sound "WG Sound" "Sound" 0 99 0 7 Sound;
    width "WG Pulse Width" "Width" 0 100 50 8 Number;
    width_vel "WG PW Velocity" "PW vel" -7 7 0 9 Number;
    width_sel "WG PW LFO" "PW LFO" 0 5 0 10 List(LFOS);
    width_lfo "WG PW LFO Depth" "PW depth" 0 100 0 11 Number;
    width_touch "WG PW Aftertouch" "PW touch" -7 7 0 12 Number;
    cutoff "TVF Cutoff" "Cutoff" 0 100 80 13 Number;
    resonance "TVF Resonance" "Reso" 0 30 0 14 Number;
    cut_follow "TVF Keyfollow" "Keyfollow" 0 14 7 15 List(FOLLOW_15);
    cut_bias_at "TVF Bias Point" "Bias pt" 0 127 91 16 Bias;
    cut_bias "TVF Bias Level" "Bias lvl" -7 7 0 17 Number;
    cut_env "TVF Env Depth" "Env dep" 0 100 0 18 Number;
    cut_vel "TVF Env Velocity" "Velocity" 0 100 0 19 Number;
    cut_env_follow "TVF Env Depth KF" "Depth KF" 0 4 0 20 Number;
    cut_time_follow "TVF Env Time KF" "Time KF" 0 4 0 21 Number;
    ft1 "TVF Env T1" "T1" 0 100 0 22 Number;
    ft2 "TVF Env T2" "T2" 0 100 50 23 Number;
    ft3 "TVF Env T3" "T3" 0 100 50 24 Number;
    ft4 "TVF Env T4" "T4" 0 100 50 25 Number;
    ft5 "TVF Env T5" "T5" 0 100 50 26 Number;
    fl1 "TVF Env L1" "L1" 0 100 100 27 Number;
    fl2 "TVF Env L2" "L2" 0 100 100 28 Number;
    fl3 "TVF Env L3" "L3" 0 100 100 29 Number;
    fsus "TVF Env Sustain" "Sustain" 0 100 100 30 Number;
    fend "TVF Env End" "End" 0 1 0 31 List(&["0", "100"]);
    cut_sel "TVF LFO" "LFO" 0 5 0 32 List(LFOS);
    cut_lfo "TVF LFO Depth" "LFO dep" 0 100 0 33 Number;
    cut_touch "TVF Aftertouch" "Touch" -7 7 0 34 Number;
    level "TVA Level" "Level" 0 100 70 35 Number;
    vel "TVA Velocity" "Velocity" -50 50 20 36 Number;
    amp_bias_at "TVA Bias Point" "Bias pt" 0 127 91 37 Bias;
    amp_bias "TVA Bias Level" "Bias lvl" -12 0 0 38 Number;
    at1 "TVA Env T1" "T1" 0 100 0 39 Number;
    at2 "TVA Env T2" "T2" 0 100 50 40 Number;
    at3 "TVA Env T3" "T3" 0 100 50 41 Number;
    at4 "TVA Env T4" "T4" 0 100 50 42 Number;
    at5 "TVA Env T5" "T5" 0 100 40 43 Number;
    al1 "TVA Env L1" "L1" 0 100 100 44 Number;
    al2 "TVA Env L2" "L2" 0 100 100 45 Number;
    al3 "TVA Env L3" "L3" 0 100 100 46 Number;
    asus "TVA Env Sustain" "Sustain" 0 100 100 47 Number;
    aend "TVA Env End" "End" 0 1 0 48 List(&["0", "100"]);
    amp_vel_time "TVA Velocity Time" "Vel > T1" 0 4 0 49 Number;
    amp_time_follow "TVA Env Time KF" "Time KF" 0 4 0 50 Number;
    amp_sel "TVA LFO" "LFO" 0 5 0 51 List(LFOS);
    amp_lfo "TVA LFO Depth" "LFO dep" 0 100 0 52 Number;
    amp_touch "TVA Aftertouch" "Touch" -7 7 0 53 Number;
    on "On" "Partial" 0 1 1 OURS List(OFF_ON);
}
table! {
    /// What a tone's partials share.
    To TONE TONES tone_ids;
    structure "Structure" "Structure" 1 7 1 10 Number;
    pe_vel "P-Env Velocity" "Velocity" 0 2 0 11 Number;
    pe_follow "P-Env Time KF" "Time KF" 0 4 0 12 Number;
    pt1 "P-Env T1" "T1" 0 50 0 13 Number;
    pt2 "P-Env T2" "T2" 0 50 0 14 Number;
    pt3 "P-Env T3" "T3" 0 50 0 15 Number;
    pt4 "P-Env T4" "T4" 0 50 0 16 Number;
    pl0 "P-Env L0" "L0" -50 50 0 17 Number;
    pl1 "P-Env L1" "L1" -50 50 0 18 Number;
    pl2 "P-Env L2" "L2" -50 50 0 19 Number;
    psus "P-Env Sustain" "Sustain" -50 50 0 20 Number;
    pend "P-Env End" "End" -50 50 0 21 Number;
    vib_lfo "Pitch LFO1 Depth" "LFO-1" 0 100 0 22 Number;
    vib_lever "Pitch Lever Depth" "Lever" 0 100 30 23 Number;
    vib_touch "Pitch Touch Depth" "Touch" 0 100 0 24 Number;
    l1_wave "LFO1 Wave" "Wave" 0 3 0 25 List(LFO_WAVES);
    l1_rate "LFO1 Rate" "Rate" 0 100 78 26 Number;
    l1_delay "LFO1 Delay" "Delay" 0 100 0 27 Number;
    l1_sync "LFO1 Sync" "Sync" 0 2 0 28 List(SYNCS);
    l2_wave "LFO2 Wave" "Wave" 0 3 0 29 List(LFO_WAVES);
    l2_rate "LFO2 Rate" "Rate" 0 100 50 30 Number;
    l2_delay "LFO2 Delay" "Delay" 0 100 0 31 Number;
    l2_sync "LFO2 Sync" "Sync" 0 1 0 32 List(OFF_ON);
    l3_wave "LFO3 Wave" "Wave" 0 3 0 33 List(LFO_WAVES);
    l3_rate "LFO3 Rate" "Rate" 0 100 60 34 Number;
    l3_delay "LFO3 Delay" "Delay" 0 100 0 35 Number;
    l3_sync "LFO3 Sync" "Sync" 0 1 0 36 List(OFF_ON);
    lo_hz "EQ Low Freq" "Lo freq" 0 15 8 37 Hertz(LOW_HZ);
    lo_db "EQ Low Gain" "Lo gain" -12 12 0 38 Number;
    hi_hz "EQ High Freq" "Hi freq" 0 21 16 39 Hertz(HIGH_HZ);
    hi_q "EQ High Q" "Hi Q" 0 8 2 40 List(QS);
    hi_db "EQ High Gain" "Hi gain" -12 12 0 41 Number;
    ch_type "Chorus Type" "Chorus" 0 7 0 42 Chorus;
    ch_rate "Chorus Rate" "Rate" 0 100 40 43 Number;
    ch_depth "Chorus Depth" "Depth" 0 100 50 44 Number;
    ch_bal "Chorus Balance" "Balance" 0 100 0 45 Number;
    part_bal "Partial Balance" "Partials" 0 100 50 47 Number;
}
table! {
    /// What both tones share.
    Pt PATCH PATCHES patch_ids;
    key_mode "Key Mode" "Key mode" 0 6 0 18 List(KEY_MODES);
    split "Split Point" "Split" 0 60 24 19 Key(36);
    porta_mode "Portamento Mode" "Por mode" 0 2 2 20 List(PEDALS);
    hold_mode "Hold Mode" "Hold" 0 2 2 21 List(PEDALS);
    u_shift "Upper Key Shift" "U shift" -24 24 0 22 Number;
    l_shift "Lower Key Shift" "L shift" -24 24 0 23 Number;
    u_fine "Upper Fine Tune" "U fine" -50 50 0 24 Number;
    l_fine "Lower Fine Tune" "L fine" -50 50 0 25 Number;
    bend "Bender Range" "Bender" 0 12 2 26 Number;
    touch_bend "Aftertouch Bend" "Touch bnd" -12 12 0 27 Number;
    porta_time "Portamento Time" "Por time" 0 100 40 28 Number;
    out_mode "Output Mode" "Output" 0 3 0 29 List(&["1", "2", "3", "4"]);
    room "Reverb Type" "Reverb" 0 31 1 30 Room;
    room_bal "Reverb Balance" "Rev bal" 0 100 25 31 Number;
    total "Total Volume" "Total vol" 0 100 80 32 Number;
    balance "Tone Balance" "Tones" 0 100 50 33 Number;
    chase_mode "Chase Mode" "Ch mode" 0 2 0 34 List(&["UL", "ULL", "ULU"]);
    chase_level "Chase Level" "Ch level" 0 100 60 35 Number;
    chase_time "Chase Time" "Ch time" 0 100 50 36 Number;
    porta "Portamento" "Porta on" 0 1 0 OURS List(OFF_ON);
    chase "Chase" "Chase on" 0 1 0 OURS List(OFF_ON);
    tune "Master Tune" "Tune" -50 50 0 OURS Number;
    volume "Volume" "Volume" 0 10 8 OURS Amount;
    quality "Sound" "Sound" 0 1 0 OURS List(&["Original", "Clean"]);
    edit "Edit Tone" "Tone" 0 1 0 OURS List(&["Upper", "Lower"]);
}

/// Upper 1, Upper 2, Lower 1, Lower 2.
pub const PARTS: usize = 4;
pub const PATCH_AT: usize = PARTS * PARTIALS + 2 * TONES;
pub const COUNT: usize = PATCH_AT + PATCHES;

pub const fn partial(n: usize, i: Pa) -> usize { n * PARTIALS + i as usize }
pub const fn tone(n: usize, i: To) -> usize { PARTS * PARTIALS + n * TONES + i as usize }
pub const fn patch(i: Pt) -> usize { PATCH_AT + i as usize }

pub const IDS: [&str; COUNT] = {
    let mut all = [""; COUNT];
    let parts = [partial_ids!("u1_"), partial_ids!("u2_"), partial_ids!("l1_"), partial_ids!("l2_")];
    let tones = [tone_ids!("u_"), tone_ids!("l_")];
    let own = patch_ids!("");
    let mut i = 0;
    while i < COUNT {
        all[i] = if i < PARTS * PARTIALS { parts[i / PARTIALS][i % PARTIALS] }
            else if i < PATCH_AT { tones[(i - PARTS * PARTIALS) / TONES][(i - PARTS * PARTIALS) % TONES] }
            else { own[i - PATCH_AT] };
        i += 1;
    }
    all
};
/// What a parameter's name starts with, and its entry.
pub fn about(i: usize) -> (&'static str, &'static Value) {
    if i < PARTS * PARTIALS { (["U1 ", "U2 ", "L1 ", "L2 "][i / PARTIALS], &PARTIAL[i % PARTIALS]) }
    else if i < PATCH_AT { let i = i - PARTS * PARTIALS; (["Upper ", "Lower "][i / TONES], &TONE[i % TONES]) }
    else { ("", &PATCH[i - PATCH_AT]) }
}
/// What it is in a new sound: one saw. The other three partials wait to be switched on.
pub fn start(i: usize) -> f32 {
    if i == partial(1, Pa::on) || i == partial(3, Pa::on) { 0.0 } else { about(i).1.start }
}

/// All the values, in their tables' numbers.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Patch {
    pub parts: [[f32; PARTIALS]; PARTS],
    pub tones: [[f32; TONES]; 2],
    pub own: [f32; PATCHES],
}
impl Patch {
    pub fn from(mut read: impl FnMut(usize) -> f32) -> Self {
        Self {
            parts: std::array::from_fn(|n| std::array::from_fn(|i| read(n * PARTIALS + i))),
            tones: std::array::from_fn(|n| std::array::from_fn(|i| read(PARTS * PARTIALS + n * TONES + i))),
            own: std::array::from_fn(|i| read(PATCH_AT + i)),
        }
    }
    #[inline]
    pub fn own(&self, i: Pt) -> f32 { self.own[i as usize] }
    #[inline]
    pub fn tone(&self, n: usize, i: To) -> f32 { self.tones[n][i as usize] }
}
impl Default for Patch {
    fn default() -> Self { Self::from(start) }
}
