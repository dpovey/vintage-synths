use super::*;

#[test]
fn the_panel_shows_every_parameter_and_presets_fit() {
    synth_plugin::Synth::<Graft26>::check_panel_and_presets();
}

/// Patches save numbers. If this fails, something was put anywhere but at the end of its list.
#[test]
fn the_matrix_keeps_its_numbers() {
    let sources: Vec<_> = Origin::ALL.iter().map(|o| format!("{o:?}")).collect();
    assert_eq!(sources, ["Off", "Lfo", "LfoWheel", "Held", "Env1", "Env2", "Velocity", "Key", "Wheel", "Osc1", "Osc2", "Noise", "Pressure"]);
    let ends: Vec<_> = Target::ALL.iter().map(|t| format!("{t:?}")).collect();
    assert_eq!(ends, ["Off", "Pitch", "Pitch1", "Pitch2", "Width", "Cutoff", "Resonance", "HighPass", "Osc1", "Osc2", "Ring", "Noise", "Amp", "Pan"]);
    assert!(Origin::ALL.iter().enumerate().all(|(i, o)| *o as usize == i) && Target::ALL.iter().enumerate().all(|(i, t)| *t as usize == i));
    assert_eq!((SOURCES.len(), DESTINATIONS.len()), (Origin::ALL.len(), Target::ALL.len()));
}

/// Every step of every parameter arrives in the patch it stands for, and only there.
#[test]
fn each_parameter_reaches_the_sound() {
    let params = SynthParams::default();
    let map = params.param_map();
    let at = |changed: usize, v: f32| {
        let mut read = |i: usize| unsafe { map[i].1.preview_plain(if i == changed { v } else { map[i].1.default_normalized_value() }) };
        format!("{:?}", Graft26::patch(&mut read))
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
