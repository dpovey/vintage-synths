//! The panel: a rack in which a slot's module changes with its part. `parts` gives each part's face the controls it has, by what
//! `synth-parts` says of it, so a part added there appears here.
use super::*;
use synth_panel::{Color32, Control, Kind, RACK, Section, Skin, Step};

type Cell = (Ix, &'static str, Kind);

const WHITE: Color32 = Color32::from_rgb(0xec, 0xea, 0xe6);
const RED: Color32 = Color32::from_rgb(0xb4, 0x12, 0x20);
const BLUE: Color32 = Color32::from_rgb(0x0c, 0x4c, 0xc0);
const GREEN: Color32 = Color32::from_rgb(0x1e, 0x8a, 0x62);
const YELLOW: Color32 = Color32::from_rgb(0xf4, 0xb8, 0x1e);

/// A list that has just these of a parameter's steps; `means(step)`: the one that sounds for it.
fn picks<T: Copy + PartialEq>(all: &[T], has: &[T], label: impl Fn(T) -> &'static str, means: impl Fn(T) -> T) -> Vec<Step> {
    has.iter().map(|&t| {
        let mut steps: Vec<u8> = (0..all.len()).filter(|i| means(all[*i]) == t).map(|i| i as u8).collect();
        // a click sets the wave itself, not one that falls back to it
        steps.sort_by_key(|i| all[*i as usize] != t);
        Step { label: label(t), steps }
    }).collect()
}
fn plain(names: &[&'static str]) -> Vec<Step> {
    names.iter().enumerate().map(|(i, n)| Step { label: n, steps: vec![i as u8] }).collect()
}

const SUB_KINDS: [Sub; 3] = [Sub::Oct1, Sub::Oct2, Sub::Oct2Pulse];
/// Made once, because a panel's lists live for ever.
struct Lists {
    waves: Vec<Vec<Step>>,
    lfo_waves: Vec<Vec<Step>>,
    colours: Vec<Step>,
    tails: Vec<Step>,
    sync: Vec<Step>,
    sources: Vec<Step>,
    triggers: Vec<Step>,
    /// By the chorus, those it has. The last also stands for what other parts have beyond it.
    settings: Vec<Vec<Step>>,
    modes: Vec<Step>,
    subs: Vec<Step>,
}
static LISTS: LazyLock<Lists> = LazyLock::new(|| Lists {
    waves: OSCILLATORS.iter().map(|i| picks(&Wave::ALL, i.has.waves, |w| if w == Wave::SawPulse { "Both" } else { w.name() }, |w| i.has.wave(w))).collect(),
    lfo_waves: LFOS.iter().map(|i| picks(&LfoWave::ALL, i.has.waves, LfoWave::name, |w| i.has.wave(w))).collect(),
    colours: plain(COLOURS),
    tails: plain(TAILS),
    sync: plain(&["Free", "Sync"]),
    sources: plain(SH_SOURCES),
    triggers: plain(TRIGGERS),
    settings: CHORUSES.iter().map(|i| {
        let mut own = plain(i.has);
        if let Some(last) = own.last_mut() { last.steps.extend(i.has.len() as u8..SETTINGS.len() as u8) }
        own
    }).collect(),
    modes: plain(MODES),
    subs: plain(SUBS),
});

/// Where a module hangs: its left edge, its width and its row.
#[derive(Clone, Copy)]
struct Place(f32, f32, usize);
const HEIGHT: f32 = 162.0;
/// The strip for the jacks below each module.
const STRIP: f32 = 32.0;
const fn top(row: usize) -> f32 {
    54.0 + (HEIGHT + STRIP + 6.0) * row as f32
}

/// The jacks below a module, whatever part is in it: inputs first, then outputs.
fn strip(Place(x, w, row): Place, jacks: &[(J, &'static str)]) -> Section {
    let y = top(row) + HEIGHT;
    let each = (w - 8.0) / jacks.len() as f32;
    // under a wide module they stay together
    let each = each.min(76.0);
    let first = x + w / 2.0 - each * (jacks.len() as f32 - 1.0) / 2.0;
    jacks.iter().enumerate().fold(Section::new("", WHITE, vec![]).at(x, y, w, STRIP).skin(Skin::Strip), |s, (i, (j, name))| s.jack(first + each * i as f32, y + 21.0, *j as usize, name, ""))
}

fn module(Place(x, w, row): Place, title: &'static str, skin: Skin, accent: Color32, part: Option<(Ix, &'static [&'static str])>, cells: &[Cell]) -> Section {
    let y = top(row);
    let mut s = Section::new(title, accent, vec![]).at(x, y, w, HEIGHT).skin(skin);
    if let Some((ix, names)) = part { s = s.place(x + w / 2.0, y + 33.0, Control { index: ix as usize, label: "", kind: Kind::Part(names) }) }
    let room = |k: Kind| match k { Kind::Pick(_) => 62.0, _ => 50.0 };
    let natural: f32 = cells.iter().map(|c| room(c.2)).sum();
    // spread over the width, but not so far that they no longer look like one module
    let stretch = ((w - 16.0) / natural).min(1.5);
    let mut at = x + (w - natural * stretch) / 2.0;
    for (ix, label, kind) in cells {
        let half = room(*kind) * stretch / 2.0;
        s = s.place(at + half, y + 90.0, Control { index: *ix as usize, label, kind: *kind });
        at += 2.0 * half;
    }
    s
}

/// One module for each part of a slot, there while it is chosen.
fn parts<T: ?Sized, H>(
    place: Place, title: &'static str, slot: Ix, names: &'static [&'static str], accent: impl Fn(Skin) -> Color32, list: &'static [Info<T, H>],
    cells: impl Fn(usize, &'static H) -> Vec<Cell>,
) -> impl Iterator<Item = Section> {
    list.iter().enumerate().map(move |(i, info)| {
        let skin = Skin::of(info.from);
        module(place, title, skin, accent(skin), Some((slot, names)), &cells(i, &info.has)).when(slot as usize, &[i as u8])
    }).collect::<Vec<_>>().into_iter()
}
/// Poly-R82's title bars are red for what sounds and blue for what moves it, as on its own panel.
fn colours(bar: Color32, tip: Color32) -> impl Fn(Skin) -> Color32 {
    move |s| match s { Skin::PolyR82 => bar, Skin::DuoA78 => tip, _ => WHITE }
}

pub fn panel() -> Panel {
    use Kind::{Centred, Fader, Field, Pick, Stepper};
    let l: &'static Lists = &LISTS;
    let mut all = Vec::new();

    let osc = |second: bool, i: usize, has: &'static OscillatorHas| {
        let [wave, semi, fine, width, pwm, vibrato, sub, kind] = if second {
            [Ix::osc2_wave, Ix::osc2_semi, Ix::osc2_fine, Ix::osc2_width, Ix::osc2_pwm, Ix::osc2_lfo, Ix::osc2_sub, Ix::osc2_sub_kind]
        } else {
            [Ix::osc1_wave, Ix::osc1_semi, Ix::osc1_fine, Ix::osc1_width, Ix::osc1_pwm, Ix::osc1_lfo, Ix::osc1_sub, Ix::osc1_sub_kind]
        };
        let mut c = vec![(semi, "Pitch", Stepper), (fine, "Fine", Centred), (vibrato, "Pitch\nLFO", Fader)];
        if has.waves.len() > 1 { c.insert(0, (wave, "Wave", Pick(&l.waves[i]))) }
        if has.pair {
            let [ratio, more, index, feedback, attack, decay, sustain] = if second {
                [Ix::osc2_ratio, Ix::osc2_ratio_fine, Ix::osc2_index, Ix::osc2_feedback, Ix::osc2_index_a, Ix::osc2_index_d, Ix::osc2_index_s]
            } else {
                [Ix::osc1_ratio, Ix::osc1_ratio_fine, Ix::osc1_index, Ix::osc1_feedback, Ix::osc1_index_a, Ix::osc1_index_d, Ix::osc1_index_s]
            };
            c.extend([
                (ratio, "Ratio", Stepper), (more, "Ratio\nfine", Stepper), (index, "Index", Fader), (feedback, "Feed-\nback", Fader),
                (attack, "Index\nattack", Fader), (decay, "Index\ndecay", Fader), (sustain, "Index\nsustain", Fader),
            ]);
        }
        if has.width {
            let [by, lfo] = match OSCILLATORS[i].id {
                // its gates, partly closed
                "stringa74" => ["Mellow", "Mellow\nLFO"],
                "tablep82" => ["Place in\ntable", "Place\nLFO"],
                "gride71" => ["Shape", "Shape\nLFO"],
                _ => ["Pulse\nwidth", "Width\nLFO"],
            };
            c.extend([(width, by, Fader), (pwm, lfo, Fader)]);
        }
        if !has.subs.is_empty() { c.push((sub, "Sub", Fader)) }
        if has.subs.len() > 1 {
            // so far a part has one kind or all of them
            assert!(has.subs == SUB_KINDS);
            c.push((kind, "Sub\nwave", Pick(&l.subs)));
        }
        if second && has.syncs { c.push((Ix::osc2_sync, "To osc 1", Pick(&l.sync))) }
        c
    };
    all.extend(parts(Place(22.0, 490.0, 0), "OSCILLATOR 1", Ix::osc1, &OSC_NAMES, colours(RED, BLUE), OSCILLATORS, |i, h| osc(false, i, h)));
    all.extend(parts(Place(520.0, 540.0, 0), "OSCILLATOR 2", Ix::osc2, &OSC_NAMES, colours(RED, GREEN), OSCILLATORS, |i, h| osc(true, i, h)));
    all.push(module(Place(1068.0, 350.0, 0), "MIXER", Skin::Plain, WHITE, None, &[
        (Ix::mix1, "Osc 1", Fader), (Ix::mix2, "Osc 2", Fader), (Ix::ring, "Ring\nmod", Fader), (Ix::noise, "Noise", Fader),
        (Ix::noise_colour, "Noise", Pick(&l.colours)), (Ix::drive, "Drive", Fader),
    ]));

    all.extend(parts(Place(22.0, 108.0, 1), "HIGH-PASS", Ix::hpf, &HPF_NAMES, colours(RED, YELLOW), HIGH_PASSES, |i, has| match (HIGH_PASSES[i].from, has.steps.len()) {
        ("", _) => vec![],
        _ if has.resonance => vec![(Ix::hpf_freq, "Cutoff", Fader), (Ix::hpf_peak, "Reso-\nnance", Fader)],
        (_, 0) => vec![(Ix::hpf_freq, "Cutoff", Fader)],
        _ => vec![(Ix::hpf_pos, "Position", Fader)],
    }));
    all.extend(parts(Place(138.0, 340.0, 1), "FILTER", Ix::filter, &FILTER_NAMES, colours(RED, YELLOW), FILTERS, |i, _| {
        let mut c = vec![(Ix::cutoff, "Cutoff", Fader), (Ix::resonance, "Reso-\nnance", Fader), (Ix::filter_env, "Env 1", Centred), (Ix::filter_lfo, "LFO", Fader), (Ix::filter_key, "Key", Fader)];
        if FILTERS[i].id == "twiny77" {
            (c[0].1, c[1].1) = ("Low-\npass", "LP\nreso.");
            c.splice(0..0, [(Ix::pair_freq, "High-\npass", Fader), (Ix::pair_res, "HP\nreso.", Fader)]);
        }
        c
    }));
    let env = |i: usize, [a, d, s, r, tail]: [Ix; 5]| match ENVELOPES[i].id {
        "monom70" => vec![(a, "Attack", Fader), (d, "Decay", Fader), (s, "Sustain", Fader), (tail, "On\nrelease", Pick(&l.tails))],
        "duoa78" => vec![(a, "Attack", Fader), (r, "Release", Fader)],
        _ => vec![(a, "Attack", Fader), (d, "Decay", Fader), (s, "Sustain", Fader), (r, "Release", Fader)],
    };
    all.extend(parts(Place(486.0, 212.0, 1), "ENVELOPE 1", Ix::env1, &ENV_NAMES, colours(BLUE, RED), ENVELOPES, |i, _| env(i, [Ix::env1_a, Ix::env1_d, Ix::env1_s, Ix::env1_r, Ix::env1_tail])));
    all.extend(parts(Place(706.0, 212.0, 1), "ENVELOPE 2 / AMP", Ix::env2, &ENV_NAMES, colours(BLUE, RED), ENVELOPES, |i, _| env(i, [Ix::env2_a, Ix::env2_d, Ix::env2_s, Ix::env2_r, Ix::env2_tail])));
    all.extend(parts(Place(926.0, 244.0, 1), "RING MODULATOR", Ix::rm, &RING_NAMES, colours(RED, WHITE), RING_MODS, |i, _| if RING_MODS[i].from.is_empty() { vec![] } else {
        vec![(Ix::rm_mix, "Mix", Fader), (Ix::rm_speed, "Speed", Fader), (Ix::rm_depth, "Depth", Fader), (Ix::rm_a, "Attack", Fader), (Ix::rm_d, "Decay", Fader)]
    }));
    all.extend(parts(Place(1178.0, 124.0, 1), "AMPLIFIER", Ix::amp, &AMP_NAMES, colours(RED, WHITE), AMPS, |_, drives| {
        let mut c = vec![(Ix::amp_velocity, "Velocity", Fader)];
        if *drives { c.insert(0, (Ix::amp_drive, "Over-\nload", Fader)) }
        c
    }));
    all.extend(parts(Place(1310.0, 108.0, 1), "CHORUS", Ix::chorus, &CHORUS_NAMES, colours(RED, WHITE), CHORUSES, |i, settings| {
        if settings.is_empty() { vec![] } else { vec![(Ix::chorus_set, "Mode", Pick(&l.settings[i]))] }
    }));

    all.extend(parts(Place(22.0, 206.0, 2), "LFO", Ix::lfo, &LFO_NAMES, colours(BLUE, BLUE), LFOS, |i, has| {
        let mut c = vec![(Ix::lfo_rate, "Rate", Fader)];
        if has.waves.len() > 1 { c.push((Ix::lfo_wave, "Wave", Pick(&l.lfo_waves[i]))) }
        if has.delay.is_some() { c.push((Ix::lfo_delay, "Delay", Fader)) }
        c
    }));
    all.extend(parts(Place(236.0, 214.0, 2), "SAMPLE & HOLD", Ix::sh, &SH_NAMES, colours(BLUE, GREEN), SAMPLERS, |_, has| if has.clock {
        vec![(Ix::sh_rate, "Rate", Fader)]
    } else {
        vec![(Ix::sh_source, "Source", Pick(&l.sources)), (Ix::sh_trigger, "Trigger", Pick(&l.triggers)), (Ix::sh_lag, "Lag", Fader)]
    }));
    let mut matrix = module(Place(458.0, 468.0, 2), "MODULATION", Skin::Plain, WHITE, None, &[]);
    let y0 = top(2);
    for x in [466.0, 694.0] {
        matrix = matrix.print(x + 45.0, y0 + 34.0, "From").print(x + 134.0, y0 + 34.0, "To").print(x + 201.0, y0 + 34.0, "Amount");
    }
    for (i, [from, to, amount]) in MATRIX.into_iter().enumerate() {
        let (x, y) = (466.0 + 228.0 * (i / 3) as f32, y0 + 56.0 + 38.0 * (i % 3) as f32);
        let c = |index: Ix, w| Control { index: index as usize, label: "", kind: Field(w) };
        matrix = matrix.place(x + 45.0, y, c(from, 88.0)).place(x + 134.0, y, c(to, 88.0)).place(x + 201.0, y, c(amount, 42.0));
    }
    all.push(matrix);
    let play = [
        (Ix::volume, "Volume", Fader), (Ix::tune, "Tune", Centred), (Ix::mode, "Mode", Pick(&l.modes)), (Ix::glide, "Glide", Fader),
        (Ix::spread, "Pan\nspread", Fader), (Ix::drift, "Drift", Fader), (Ix::bend, "Bend\nrange", Stepper), (Ix::detune, "Detune", Fader),
    ];
    let place = Place(934.0, 484.0, 2);
    all.push(module(place, "PLAY", Skin::Plain, WHITE, None, &play[..7]).when(Ix::mode as usize, &[0, 1]));
    all.push(module(place, "PLAY", Skin::Plain, WHITE, None, &play).when(Ix::mode as usize, &[2]));

    all.extend([
        strip(Place(22.0, 490.0, 0), &[(J::key1, "PITCH"), (J::fm1, "FM"), (J::pw1, "WIDTH"), (J::osc1, "OSC 1"), (J::sub1, "SUB 1")]),
        strip(Place(520.0, 540.0, 0), &[(J::key2, "PITCH"), (J::fm2, "FM"), (J::pw2, "WIDTH"), (J::sync2, "SYNC"), (J::osc2, "OSC 2"), (J::sub2, "SUB 2")]),
        strip(Place(1068.0, 350.0, 0), &[(J::in1, "OSC 1"), (J::in2, "OSC 2"), (J::ring_a, "RING A"), (J::ring_b, "RING B"), (J::in_ring, "RING"), (J::in_noise, "NOISE"), (J::ring, "RING"), (J::noise, "NOISE"), (J::mix, "MIX")]),
        strip(Place(22.0, 108.0, 1), &[(J::hpf_in, "IN"), (J::hpf, "OUT")]),
        strip(Place(138.0, 340.0, 1), &[(J::filter_in, "IN"), (J::cut_env, "ENV"), (J::cut_lfo, "LFO"), (J::cut_key, "KEY"), (J::filter, "OUT")]),
        strip(Place(486.0, 212.0, 1), &[(J::gate1, "GATE"), (J::env1, "ENV 1")]),
        strip(Place(706.0, 212.0, 1), &[(J::vca_in, "IN"), (J::vca_add, "ADD"), (J::vca_cv, "LEVEL"), (J::env2, "ENV 2"), (J::voice, "VOICE")]),
        strip(Place(926.0, 244.0, 1), &[(J::rm_in, "IN"), (J::voices, "VOICES"), (J::rm, "OUT")]),
        strip(Place(1178.0, 124.0, 1), &[(J::amp_in, "IN"), (J::amp, "OUT")]),
        strip(Place(1310.0, 108.0, 1), &[(J::chorus_in, "IN"), (J::chorus, "OUT")]),
        strip(Place(22.0, 206.0, 2), &[(J::lfo, "LFO")]),
        strip(Place(236.0, 214.0, 2), &[(J::sh_in, "IN"), (J::sh_trig, "TRIG"), (J::held, "S&H")]),
        strip(Place(458.0, 468.0, 2), &[(J::row1, "ROW 1"), (J::row2, "ROW 2"), (J::row3, "ROW 3"), (J::row4, "ROW 4"), (J::row5, "ROW 5"), (J::row6, "ROW 6")]),
        strip(place, &[(J::out_in, "TO OUT"), (J::key, "KEY"), (J::gate, "GATE"), (J::velocity, "VELOC."), (J::wheel, "WHEEL"), (J::pressure, "PRESS.")]),
    ]);

    Panel { name: "Frankensynth-26", tagline: "Built from parts of the other synths", size: (1440, 796), style: RACK, rows: vec![all] }
}
