//! Where everything is on the panel, in the drawer and on the display.

use super::figures;
use super::values::{PARTIALS, PARTS, PATCH_AT, Pa, Pt, Show, TONES, To, about, partial, patch, tone};
use super::voice::structure;
use synth_panel::{Book, Color32, Control, Kind, Menu, Panel, SPARSE_STICK, SPARSE_SWITCHES, SPARSE_VOLUME, Section, sparse};

const WAVE: [Pa; 14] = [Pa::on, Pa::wave, Pa::sound, Pa::coarse, Pa::fine, Pa::follow, Pa::lfo_mode, Pa::env_mode, Pa::bend_mode, Pa::width, Pa::width_vel, Pa::width_sel, Pa::width_lfo, Pa::width_touch];
/// The rows of the drawer.
const FILTER: [[Pa; 11]; 2] = [
    [Pa::ft1, Pa::ft2, Pa::ft3, Pa::ft4, Pa::ft5, Pa::cutoff, Pa::resonance, Pa::cut_follow, Pa::cut_env, Pa::cut_vel, Pa::cut_env_follow],
    [Pa::fl1, Pa::fl2, Pa::fl3, Pa::fsus, Pa::fend, Pa::cut_bias_at, Pa::cut_bias, Pa::cut_time_follow, Pa::cut_sel, Pa::cut_lfo, Pa::cut_touch],
];
const LEVEL: [&[Pa]; 2] = [
    &[Pa::at1, Pa::at2, Pa::at3, Pa::at4, Pa::at5, Pa::level, Pa::vel, Pa::amp_vel_time, Pa::amp_time_follow],
    &[Pa::al1, Pa::al2, Pa::al3, Pa::asus, Pa::aend, Pa::amp_bias_at, Pa::amp_bias, Pa::amp_sel, Pa::amp_lfo, Pa::amp_touch],
];
const PITCH: [To; 16] = [To::structure, To::part_bal, To::pl0, To::pt1, To::pl1, To::pt2, To::pl2, To::pt3, To::psus, To::pt4, To::pend, To::pe_vel, To::pe_follow, To::vib_lfo, To::vib_lever, To::vib_touch];
const MOVE: [To; 21] = [
    To::l1_wave, To::l1_rate, To::l1_delay, To::l1_sync, To::l2_wave, To::l2_rate, To::l2_delay, To::l2_sync, To::l3_wave, To::l3_rate, To::l3_delay, To::l3_sync,
    To::lo_hz, To::lo_db, To::hi_hz, To::hi_q, To::hi_db, To::ch_type, To::ch_rate, To::ch_depth, To::ch_bal,
];

pub static MENU: Menu = Menu {
    open: 808,
    edit: patch(Pt::edit),
    groups: ["WG 1", "TVF 1", "TVA 1", "WG 2", "TVF 2", "TVA 2", "PITCH", "LFO/EQ/CHO"],
    group,
    heading: |book, g| match book {
        Book::Patch => ["KEYS", "CONTROL", "CHASE", "OUTPUT", "FUNCTION"].get(g).copied().unwrap_or("").into(),
        _ => format!("{} {}", if book == Book::Upper { "U" } else { "L" }, ["WG 1", "TVF 1", "TVA 1", "WG 2", "TVF 2", "TVA 2", "PITCH", "LFO EQ"][g.min(7)]),
    },
    quick: [patch(Pt::u_fine), patch(Pt::key_mode), patch(Pt::split), patch(Pt::balance)],
    label: |i| match i {
        _ if i < PATCH_AT && i >= PARTS * PARTIALS => {
            const T: usize = PARTS * PARTIALS;
            // three oscillators and an equalizer are on one group's pages
            const NAMES: [&str; 12] = ["LFO1 Wav", "LFO1 Rat", "LFO1 Dly", "LFO1 Syn", "LFO2 Wav", "LFO2 Rat", "LFO2 Dly", "LFO2 Syn", "LFO3 Wav", "LFO3 Rat", "LFO3 Dly", "LFO3 Syn"];
            match ((i - T) % TONES).checked_sub(To::l1_wave as usize).and_then(|k| NAMES.get(k)) { Some(n) => n, None => match (i - T) % TONES {
                k if k == To::ch_rate as usize => "Cho rate", k if k == To::ch_depth as usize => "Cho dep", k if k == To::ch_bal as usize => "Cho bal", _ => about(i).1.label,
            } }
        }
        _ => about(i).1.label,
    },
    typed: |i, n| {
        let v = about(i).1;
        match v.show {
            Show::Number => n as f32,
            Show::Amount => n as f32 / v.hi as f32,
            // a key is typed as MIDI's number for it
            Show::Key(from) => (n - from) as f32,
            Show::Bias => n as f32,
            _ => (n - 1 + v.lo) as f32,
        }
    },
    twin,
    status: |text| {
        // each tone's structure, and what its partials are: S synthesized, P a sampled sound, - off
        let of = |n: usize| {
            let number = text(tone(n, To::structure));
            let kinds = structure(number.parse().unwrap_or(1.0)).0;
            let part = |k: usize| if text(partial(2 * n + k, Pa::on)) != "On" { '-' } else if kinds[k] { 'P' } else { 'S' };
            format!("{number}:{}{}", part(0), part(1))
        };
        format!("{:<14}Upper {}  Lower {}", text(patch(Pt::key_mode)), of(0), of(1))
    },
    chart: figures::chart,
};

fn group(book: Book, g: usize) -> Vec<usize> {
    let own = |l: &[Pt]| l.iter().map(|i| patch(*i)).collect();
    let n = (book == Book::Lower) as usize;
    match (book, g) {
        (Book::Play, _) => vec![],
        (Book::Patch, 0) => own(&[Pt::key_mode, Pt::split, Pt::balance, Pt::u_shift, Pt::l_shift, Pt::u_fine, Pt::l_fine]),
        (Book::Patch, 1) => own(&[Pt::bend, Pt::touch_bend, Pt::hold_mode, Pt::porta, Pt::porta_mode, Pt::porta_time]),
        (Book::Patch, 2) => own(&[Pt::chase, Pt::chase_mode, Pt::chase_level, Pt::chase_time]),
        (Book::Patch, 3) => own(&[Pt::out_mode, Pt::room, Pt::room_bal, Pt::total]),
        (Book::Patch, 4) => own(&[Pt::tune, Pt::quality, Pt::volume]),
        (Book::Patch, _) => vec![],
        (_, 6) => PITCH.iter().map(|i| tone(n, *i)).collect(),
        (_, 7) => MOVE.iter().map(|i| tone(n, *i)).collect(),
        (_, g) => {
            let p = 2 * n + g / 3;
            match g % 3 {
                0 => WAVE.iter().map(|i| partial(p, *i)).collect(),
                1 => (Pa::cutoff as usize..=Pa::cut_touch as usize).map(|i| p * PARTIALS + i).collect(),
                _ => (Pa::level as usize..=Pa::amp_touch as usize).map(|i| p * PARTIALS + i).collect(),
            }
        }
    }
}
fn twin(i: usize) -> Option<usize> {
    const T: usize = PARTS * PARTIALS;
    if i < T { Some((i + 2 * PARTIALS) % T) } else if i < PATCH_AT { Some(T + (i - T + TONES) % (2 * TONES)) } else { None }
}

const LEFT: f32 = 12.0;
const TOP: f32 = 490.0;
/// Between a section's top and the middles of its first row of boxes, and between rows.
const FIRST: f32 = 32.0;
const ROW: f32 = 30.0;
const HIGH: [f32; 2] = [50.0, 80.0];
const PART: f32 = 512.0;

/// A row of boxes from this left edge; the number is how many columns of `step` one takes.
fn row(mut s: Section, x: f32, y: f32, step: f32, boxes: impl IntoIterator<Item = (usize, f32)>) -> Section {
    let mut x = x;
    for (i, n) in boxes {
        s = s.place(x + n * step / 2.0, y, Control { index: i, label: about(i).1.label, kind: Kind::Field(n * step) });
        x += n * step;
    }
    s
}

fn drawer() -> Vec<Section> {
    let (blue, violet, teal, grey) = (Color32::from_rgb(0x6c, 0x96, 0xff), Color32::from_rgb(0xa0, 0x88, 0xe8), Color32::from_rgb(0x4c, 0xb8, 0xb0), Color32::from_rgb(0xa8, 0xac, 0xb4));
    let edit = patch(Pt::edit);
    let new = |title, colour, x: f32, y: f32, w: f32, h: f32| Section::new(title, colour, vec![]).at(x, y, w, h);
    let mut all = Vec::new();
    for p in 0..PARTS {
        let here = [(p / 2) as u8];
        let of = |i: Pa| (partial(p, i), if i == Pa::sound { 2.0 } else { 1.0 });
        let (x, colour) = (LEFT + (p % 2) as f32 * (PART + 6.0), [blue, violet][p % 2]);
        let titles = [["U-PARTIAL 1   WAVE GENERATOR", "U-PARTIAL 1   FILTER", "U-PARTIAL 1   AMPLIFIER"], ["U-PARTIAL 2   WAVE GENERATOR", "U-PARTIAL 2   FILTER", "U-PARTIAL 2   AMPLIFIER"],
            ["L-PARTIAL 1   WAVE GENERATOR", "L-PARTIAL 1   FILTER", "L-PARTIAL 1   AMPLIFIER"], ["L-PARTIAL 2   WAVE GENERATOR", "L-PARTIAL 2   FILTER", "L-PARTIAL 2   AMPLIFIER"]][p];
        let mut y = TOP;
        all.push(row(new(titles[0], colour, x, y, PART, HIGH[0]), x + 4.0, y + FIRST, (PART - 8.0) / 15.0, WAVE.map(of)).when(edit, &here));
        y += HIGH[0] + 5.0;
        let step = 35.5;
        let boxes = x + PART - 4.0 - 11.0 * step;
        let graph = |s: Section, y: f32, f| s.figure(x + 6.0, y + 18.0, boxes - x - 12.0, HIGH[1] - 24.0, f);
        let mut s = graph(new(titles[1], colour, x, y, PART, HIGH[1]), y, figures::FILTERS[p]);
        for (k, r) in FILTER.iter().enumerate() { s = row(s, boxes, y + FIRST + ROW * k as f32, step, r.map(of)) }
        all.push(s.when(edit, &here));
        y += HIGH[1] + 5.0;
        let mut s = graph(new(titles[2], colour, x, y, PART, HIGH[1]), y, figures::LEVELS[p]);
        for (k, r) in LEVEL.iter().enumerate() { s = row(s, boxes, y + FIRST + ROW * k as f32, step, r.iter().map(|i| of(*i))) }
        all.push(s.when(edit, &here));
    }
    let own = |i: Pt| (patch(i), 1.0);
    let wide = |i: Pt, n: f32| (patch(i), n);
    let (x, w) = (LEFT + 2.0 * (PART + 6.0), 1360.0 - 2.0 * LEFT - 2.0 * (PART + 6.0));
    let step = (w - 8.0) / 7.0;
    let at = |k: usize| TOP + k as f32 * 55.0;
    let (l, first) = (x + 4.0, |k: usize| at(k) + FIRST);
    all.push(row(new("PATCH", grey, x, at(0), w, 50.0), l, first(0), step, [wide(Pt::key_mode, 2.6), own(Pt::split), own(Pt::out_mode), wide(Pt::total, 1.2), wide(Pt::tune, 1.2)]));
    all.push(row(new("KEY SHIFT AND FINE TUNE", grey, x, at(1), 4.0 * step + 4.0, 50.0), x + 2.0, first(1), step, [Pt::u_shift, Pt::l_shift, Pt::u_fine, Pt::l_fine].map(own)));
    let right = x + 4.0 * step + 10.0;
    let third = (x + w - right - 4.0) / 3.0;
    all.push(row(new("CHASE", grey, right, at(1), x + w - right, 50.0), right + 2.0, first(1), third, [Pt::chase_mode, Pt::chase_level, Pt::chase_time].map(own)));
    all.push(row(new("CONTROL", grey, x, at(2), w, 50.0), l, first(2), (w - 8.0) / 5.0, [Pt::bend, Pt::touch_bend, Pt::hold_mode, Pt::porta_mode, Pt::porta_time].map(own)));
    all.push(row(new("REVERB", grey, x, at(3), w, 50.0), l, first(3), step, [wide(Pt::room, 5.0), wide(Pt::room_bal, 2.0)]));

    // what a tone's partials share, along the foot
    let y = TOP + HIGH[0] + 2.0 * HIGH[1] + 15.0;
    let (high, y1, y2) = (HIGH[1] + 4.0, y + FIRST + 1.0, y + FIRST + ROW + 2.0);
    all.push(row(new("TONE", teal, LEFT, y, 154.0, high), LEFT + 98.0, y1, 50.0, [own(Pt::edit)]));
    for n in 0..2 {
        let of = |i: To| (tone(n, i), 1.0);
        let here = [n as u8];
        let step = 41.0;
        all.push(row(new("", teal, LEFT, y, 1.0, 1.0).figure(LEFT + 6.0, y + 17.0, 86.0, high - 22.0, figures::JOINS[n]), LEFT + 98.0, y2, 50.0, [of(To::structure)]).when(edit, &here));
        let x = LEFT + 160.0;
        let s = new("PITCH ENVELOPE AND MODULATION", teal, x, y, 114.0 + 7.0 * step, high).figure(x + 6.0, y + 18.0, 98.0, high - 24.0, figures::PITCHES[n]);
        let s = row(s, x + 110.0, y1, step, [To::pt1, To::pt2, To::pt3, To::pt4, To::pe_follow, To::pe_vel, To::vib_lfo].map(of));
        all.push(row(s, x + 110.0, y2, step, [To::pl0, To::pl1, To::pl2, To::psus, To::pend, To::vib_lever, To::vib_touch].map(of)).when(edit, &here));
        let x = x + 114.0 + 7.0 * step + 6.0;
        let mut a = x;
        for (title, r) in [("LFO 1", [[To::l1_wave, To::l1_rate], [To::l1_delay, To::l1_sync]]), ("LFO 2", [[To::l2_wave, To::l2_rate], [To::l2_delay, To::l2_sync]]), ("LFO 3", [[To::l3_wave, To::l3_rate], [To::l3_delay, To::l3_sync]])] {
            let w = 2.0 * step + 8.0;
            all.push(row(row(new(title, teal, a, y, w, high), a + 4.0, y1, step, r[0].map(of)), a + 4.0, y2, step, r[1].map(of)).when(edit, &here));
            a += w + 6.0;
        }
        let w = 3.0 * step + 8.0;
        let s = row(new("EQUALIZER", teal, a, y, w, high), a + 4.0, y1, step, [To::hi_hz, To::hi_q, To::hi_db].map(of));
        let s = row(s, a + 4.0, y2, step, [of(To::lo_hz)]);
        all.push(row(s, a + 4.0 + 2.0 * step, y2, step, [of(To::lo_db)]).when(edit, &here));
        a += w + 6.0;
        let w = 1360.0 - LEFT - a;
        let step = (w - 8.0) / 3.0;
        let s = row(new("CHORUS", teal, a, y, w, high), a + 4.0, y1, step, [(tone(n, To::ch_type), 3.0)]);
        all.push(row(s, a + 4.0, y2, step, [To::ch_rate, To::ch_depth, To::ch_bal].map(of)).when(edit, &here));
    }
    all
}

pub fn panel() -> Panel {
    let blue = Color32::from_rgb(0x6c, 0x96, 0xff);
    let own = |i: Pt, label, kind| Control { index: patch(i), label, kind };
    let mut s = Section::new("", blue, vec![]).at(0.0, 0.0, 1.0, 1.0).place(SPARSE_VOLUME.0, SPARSE_VOLUME.1, own(Pt::volume, "Volume", Kind::Fader));
    for ((x, y), (i, label)) in SPARSE_SWITCHES.into_iter().zip([(Pt::quality, "Clean"), (Pt::chase, "Chase"), (Pt::porta, "Portamento")]) { s = s.place(x, y, own(i, label, Kind::Button)) }
    let sticks = (0..2).map(|n| Section::new("", blue, vec![]).at(0.0, 0.0, 1.0, 1.0)
        .place(SPARSE_STICK.0, SPARSE_STICK.1, Control { index: tone(n, To::part_bal), label: "", kind: Kind::Stick(patch(Pt::balance)) }).when(patch(Pt::edit), &[n as u8]));
    Panel {
        name: "Hybrid-R87",
        tagline: "Sampled sound synthesizer",
        size: (1360, 482),
        style: sparse(&MENU),
        rows: vec![std::iter::once(s).chain(sticks).chain(drawer()).collect()],
    }
}

#[cfg(test)]
mod tests {
    use super::super::values::COUNT;
    use super::*;

    #[test]
    fn the_display_reaches_everything_that_a_patch_keeps() {
        let books = [Book::Patch, Book::Upper, Book::Lower];
        let mut found: Vec<usize> = books.into_iter().flat_map(|b| (0..8).flat_map(move |g| {
            let l = group(b, g);
            assert!(l.len() <= 24, "eight pages of three");
            if !l.is_empty() { assert!((MENU.heading)(b, g).len() <= 9) }
            l
        })).collect();
        found.push(patch(Pt::edit));
        found.sort();
        assert_eq!(found, (0..COUNT).collect::<Vec<_>>());
        for i in 0..COUNT { assert!((MENU.label)(i).len() <= 9, "{}", (MENU.label)(i)) }
        for i in MENU.quick { assert!((0..8).any(|g| group(Book::Patch, g).contains(&i))) }
    }

    #[test]
    fn a_twin_is_the_same_setting_of_the_other_tone() {
        for i in 0..COUNT {
            match twin(i) {
                Some(t) => { assert_ne!(t, i); assert_eq!((twin(t), about(t).1.name), (Some(i), about(i).1.name)) }
                None => assert!(i >= PATCH_AT),
            }
        }
    }

    #[test]
    fn numbers_typed_reach_every_step_of_a_list() {
        for i in 0..COUNT {
            let v = about(i).1;
            if matches!(v.show, Show::List(_) | Show::Sound | Show::Room | Show::Chorus) { assert_eq!((MENU.typed)(i, 1), v.lo as f32) }
        }
        assert_eq!((MENU.typed)(partial(0, Pa::coarse), 60), 36.0);
    }
}
