//! A parameter that a release had goes on meaning the same. A saved project keeps its value, or an option's number, and a host's automation in
//! VST3 its place between 0 and 1: if a range or a curve changes, or an option is added to others, one or both play something else.
//!
//! `scripts/release/parameters.txt` is what they meant in the last release; `scripts/release/parameters.py` writes it. `parameters-changed.txt` beside it
//! names the defaults and texts that have changed since on purpose. An ID that has gone is `scripts/release/ids.py`'s to find, too, but it does so only
//! at a release.

use nih_plug::prelude::Params;
use std::collections::HashMap;

/// The unit, how many steps, and the value and text at 41 places of its travel.
type Scale = (String, Option<usize>, Vec<(f32, String)>);
type Parameters = HashMap<String, (f32, Scale)>;

fn now(params: &impl Params) -> Parameters {
    params.param_map().into_iter().map(|(id, p, _)| {
        // Safety: the pointers are to what `params` owns
        let (default, scale) = unsafe {
            let places = (0..=40).map(|i| i as f32 / 40.0).map(|at| (p.preview_plain(at), p.normalized_value_to_string(at, true))).collect();
            (p.preview_plain(p.default_normalized_value()), (p.unit().to_string(), p.step_count(), places))
        };
        (id, (default, scale))
    }).collect()
}

/// What the list has of this plug-in. None if it is newer than the release.
fn released(list: &str, plugin: &str) -> Option<Parameters> {
    let head = format!("[\"{plugin}\",");
    let its = list.lines().find(|l| l.starts_with(&head))?;
    let (_, its): (String, HashMap<String, (f32, usize)>) = serde_json::from_str(its).unwrap();
    let scales: Vec<&str> = list.lines().collect();
    Some(its.into_iter().map(|(id, (default, n))| (id, (default, serde_json::from_str(scales[n]).unwrap()))).collect())
}

/// Close enough to be the same on every processor.
fn same(a: f32, b: f32) -> bool {
    a == b || (a - b).abs() <= 1e-5 * a.abs().max(b.abs())
}

/// Everything that a parameter has that it hadn't: "value", "steps", "text" or "default", and that in words.
fn differences(was: &(f32, Scale), now: &(f32, Scale)) -> Vec<(&'static str, String)> {
    let mut all = Vec::new();
    let ((d0, (unit0, steps0, places0)), (d1, (unit1, steps1, places1))) = (was, now);
    if !same(*d0, *d1) { all.push(("default", format!("starts at {d1}, not {d0}"))) }
    if steps0 != steps1 { all.push(("steps", format!("has the steps {steps1:?}, not {steps0:?}"))) }
    if unit0 != unit1 { all.push(("text", format!("has the unit {unit1:?}, not {unit0:?}"))) }
    let pairs = || places0.iter().zip(places1).enumerate();
    let moved: Vec<_> = pairs().filter(|(_, (a, b))| !same(a.0, b.0)).collect();
    if let Some((i, (a, b))) = moved.first() { all.push(("value", format!("is {} ({}) at {i}/40 of its travel, not {} ({}); so at {} of 41 places", b.0, b.1, a.0, a.1, moved.len()))) }
    // where the value has changed its text has, too
    let said: Vec<_> = pairs().filter(|(_, (a, b))| same(a.0, b.0) && a.1 != b.1).collect();
    if let Some((_, (a, b))) = said.first() { all.push(("text", format!("says {:?} at {}, not {:?}; other texts at {} of 41 places", b.1, b.0, a.1, said.len()))) }
    all
}

/// What is wrong, a line for each thing.
fn compare(list: &str, changed: &str, plugin: &str, now: &Parameters) -> Vec<String> {
    let mut allowed: Vec<(&str, &str)> = changed.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|w| w[0] == plugin).map(|w| {
        assert!(w.len() == 4 && ["default", "text"].contains(&w[2]) && !w[3].trim().is_empty(), "parameters-changed.txt: {w:?} must be a CLAP ID, a parameter, default or text, and why");
        (w[1], w[2])
    }).collect();
    let mut bad = Vec::new();
    let mut was: Vec<_> = released(list, plugin).unwrap_or_default().into_iter().collect();
    was.sort_by(|a, b| a.0.cmp(&b.0));
    let known = allowed.clone();
    for (id, was) in &was {
        let Some(now) = now.get(id) else { bad.push(format!("{plugin} {id} has gone")); continue };
        for (kind, what) in differences(was, now) {
            if known.contains(&(id, kind)) { allowed.retain(|a| *a != (id.as_str(), kind)) } else { bad.push(format!("{plugin} {id} {what}")) }
        }
    }
    bad.extend(allowed.iter().map(|a| format!("{plugin} {} has the {} of the last release: take it out of parameters-changed.txt", a.0, a.1)));
    bad
}

pub(crate) fn check(plugin: &str, params: &impl Params) {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/release/");
    let read = |name: &str| std::fs::read_to_string(format!("{folder}{name}")).unwrap();
    let bad = compare(&read("parameters.txt"), &read("parameters-changed.txt"), plugin, &now(params));
    assert!(bad.is_empty(), "saved projects of the last release would change:\n{}", bad.join("\n"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knob(low: f32, high: f32) -> (f32, Scale) {
        (low, (" Hz".into(), None, (0..=40).map(|i| low + (high - low) * i as f32 / 40.0).map(|v| (v, format!("{v:.1} Hz"))).collect()))
    }
    fn options(names: &[&str]) -> (f32, Scale) {
        let last = names.len() - 1;
        (0.0, (String::new(), Some(last), (0..=40).map(|i| (i * last + 20) / 40).map(|n| (n as f32, names[n].to_string())).collect()))
    }

    #[test]
    fn a_release_s_parameters_must_mean_what_they_did() {
        let list = |p: &(f32, Scale)| format!("{}\n[\"a.b\",{{\"x\":[{},0]}}]\n", serde_json::to_string(&p.1).unwrap(), p.0);
        let bad = |was: &(f32, Scale), now: &(f32, Scale), changed: &str| compare(&list(was), changed, "a.b", &HashMap::from([("x".to_string(), now.clone())]));
        let (cutoff, wave) = (knob(20.0, 20000.0), options(&["Saw", "Square"]));
        for p in [&cutoff, &wave] { assert_eq!(bad(p, p, "# nothing\n"), [""; 0]) }

        let wider = bad(&cutoff, &knob(20.0, 22000.0), "a.b\tx\ttext\tno reason will do\n");
        assert!(wider.len() == 2 && wider[0].contains("at 40 of 41 places"), "a range: {wider:?}");
        let middle = bad(&wave, &options(&["Saw", "Triangle", "Square"]), "");
        assert!(middle.iter().any(|b| b.contains("steps Some(2), not Some(1)")) && middle.iter().any(|b| b.contains("is 1 (Triangle)")), "an option in the middle: {middle:?}");
        assert!(!bad(&wave, &options(&["Saw", "Square", "Triangle"]), "").is_empty(), "an option at the end moves the others along the travel, too");
        assert_eq!(bad(&wave, &options(&["Square", "Saw"]), "").len(), 1, "options that change places");

        let mut later = cutoff.clone();
        later.0 = 440.0;
        assert_eq!(bad(&cutoff, &later, "").len(), 1, "a default");
        assert_eq!(bad(&cutoff, &later, "c.d\tx\ttext\tanother's\na.b\tx\tdefault\tthe old one was silent\n"), [""; 0]);
        assert_eq!(bad(&cutoff, &cutoff, "a.b\tx\tdefault\tthe old one was silent\n").len(), 1, "a reason that has served");
        assert_eq!(compare(&list(&cutoff), "", "a.b", &HashMap::new()), ["a.b x has gone"]);
        assert_eq!(compare(&list(&cutoff), "", "c.d", &HashMap::new()), [""; 0], "a plug-in that the release hadn't");
    }
}
