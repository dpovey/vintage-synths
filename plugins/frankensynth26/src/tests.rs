use super::*;
use synth_dsp::value::Position;

#[test]
fn the_panel_shows_every_parameter_and_presets_fit() {
    synth_plugin::Synth::<Frankensynth26>::check_panel_and_presets();
}
#[test]
fn it_sounds_at_every_rate() {
    synth_plugin::Synth::<Frankensynth26>::check_rates();
}

/// Patches save numbers. If this fails, something was put anywhere but at the end of its list.
#[test]
fn the_matrix_keeps_its_numbers() {
    let sources: Vec<_> = Origin::ALL.iter().map(|o| format!("{o:?}")).collect();
    assert_eq!(sources, ["Off", "Lfo", "LfoWheel", "Held", "Env1", "Env2", "Velocity", "Key", "Wheel", "Osc1", "Osc2", "Noise", "Pressure"]);
    let ends: Vec<_> = Target::ALL.iter().map(|t| format!("{t:?}")).collect();
    assert_eq!(ends, ["Off", "Pitch", "Pitch1", "Pitch2", "Width", "Cutoff", "Resonance", "HighPass", "Osc1", "Osc2", "Ring", "Noise", "Amp", "Pan", "Index1", "Index2", "FilterHigh"]);
    assert!(Origin::ALL.iter().enumerate().all(|(i, o)| *o as usize == i) && Target::ALL.iter().enumerate().all(|(i, t)| *t as usize == i));
    assert_eq!((SOURCES.len(), DESTINATIONS.len()), (Origin::ALL.len(), Target::ALL.len()));
}

/// The ratio's two controls together, as Digi-Y83 has them.
#[test]
fn a_ratio_is_a_half_or_a_whole_number_and_up_to_99_percent_more() {
    let p = SynthParams::default();
    let map = p.param_map();
    let reads = |i: Ix, text: &str| unsafe { map[i as usize].1.string_to_normalized_value(text).map(|v| map[i as usize].1.preview_plain(v)) };
    for (text, coarse) in [("0.5", 0.0), ("1", 1.0), ("31", 31.0)] { assert_eq!(reads(Ix::osc1_ratio, text), Some(coarse), "{text}") }
    for (text, fine) in [("x1.41", 41.0), ("1.05", 5.0), ("x1", 0.0), ("7", 7.0)] { assert_eq!(reads(Ix::osc2_ratio_fine, text), Some(fine), "{text}") }
    assert_eq!(reads(Ix::osc1_ratio, "3.9"), None);
    let ratio = |coarse: i32, fine: i32| {
        let mut read = |i: usize| match i {
            i if i == Ix::osc1_ratio as usize => coarse as f32,
            i if i == Ix::osc1_ratio_fine as usize => fine as f32,
            _ => unsafe { map[i].1.preview_plain(map[i].1.default_normalized_value()) },
        };
        Frankensynth26::patch(&mut read).osc[0].pair.ratio
    };
    assert_eq!([ratio(0, 0), ratio(1, 0), ratio(3, 50), ratio(31, 99)].map(|r| (100.0 * r).round()), [50.0, 100.0, 450.0, 6169.0]);
}

/// Every step of every parameter arrives in the patch it stands for, and only there.
#[test]
fn each_parameter_reaches_the_sound() {
    let params = SynthParams::default();
    let map = params.param_map();
    let at = |changed: usize, v: f32| {
        let mut read = |i: usize| unsafe { map[i].1.preview_plain(if i == changed { v } else { map[i].1.default_normalized_value() }) };
        format!("{:?}", Frankensynth26::patch(&mut read))
    };
    let default = at(usize::MAX, 0.0);
    for (i, (id, p, _)) in map.iter().enumerate() {
        let steps = unsafe { p.step_count() }.unwrap_or(4);
        let mut seen: Vec<String> = (0..=steps).map(|s| at(i, s as f32 / steps as f32)).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), steps + 1, "{id}");
        assert!(unsafe { p.step_count() }.is_none() || seen.contains(&default), "{id}");
    }
}
