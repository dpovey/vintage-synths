use super::*;
use std::fs;

fn folder(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("synth-app-{name}-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d
}

fn window(r: &Rack) -> (u32, u32) {
    r.playing.as_ref().unwrap().face.size()
}

/// As if the corner of the panel had been dragged.
fn resize(r: &Rack) {
    let f = &r.playing.as_ref().unwrap().face;
    let (w, h) = f.size();
    let text = String::from_utf8(f.save()[8..].to_vec()).unwrap().replace(&format!("[{w},{h}]"), &format!("[{},{}]", w * 3 / 4, h * 3 / 4));
    assert!(f.load(&[&(text.len() as u64).to_le_bytes()[..], text.as_bytes()].concat()));
    assert_eq!(f.size(), (w * 3 / 4, h * 3 / 4));
}

#[test]
fn a_change_that_cannot_be_written_waits_until_it_can() {
    let d = folder("full");
    let (a, b) = (&synths::ALL[0], &synths::ALL[1]);
    // a folder where the file should go: nothing can be written there
    let block = d.join(format!("{}.part", a.kept()));
    fs::create_dir_all(&block).unwrap();
    let mut r = Rack::new(Store::new(Some(d.clone())), Sound::Off);
    r.pick(a);
    resize(&r);
    let size = window(&r);
    r.pick(b);
    r.keep();
    assert!(r.unsaved.is_some(), "no warning");
    r.pick(a);
    assert_eq!(window(&r), size, "lost while the app runs");
    r.pick(b);
    fs::remove_dir(&block).unwrap();
    r.keep();
    assert!(r.unsaved.is_none());
    drop(r);
    let mut r = Rack::new(Store::new(Some(d.clone())), Sound::Off);
    assert_eq!(r.playing.as_ref().unwrap().entry.id, b.id);
    r.pick(a);
    assert_eq!(window(&r), size, "lost after a restart");
    drop(r);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn settings_that_cannot_be_read_are_set_aside() {
    let d = folder("damaged");
    let e = &synths::ALL[0];
    fs::write(d.join(format!("{}.state", e.kept())), b"not a state").unwrap();
    fs::write(d.join("app.json"), b"{").unwrap();
    let mut r = Rack::new(Store::new(Some(d.clone())), Sound::Off);
    r.pick(e);
    assert!(r.damaged.is_some());
    assert_eq!(fs::read(d.join(format!("{}.state.bad", e.kept()))).unwrap(), b"not a state");
    drop(r);
    fs::remove_dir_all(d).unwrap();
}

/// A keyboard's volume slider, which sends CC 7, turns the volume of the synth, and the synth's own settings don't mention it.
#[test]
fn a_volume_slider_works() {
    let e = synths::ALL.iter().find(|e| e.id == "monor82").unwrap();
    let mut s = crate::clap::Synth::new(&e.synth);
    s.activate(48000.0);
    s.start();
    let mut play = |midi: &[[u8; 3]]| s.process(midi, &mut [0.0; 256], &mut [0.0; 256]);
    for v in [127, 90, 40] { play(&[[0xb0, 7, v]]) }
    s.stop();
    let saved = String::from_utf8(s.face().save()[8..].to_vec()).unwrap();
    assert!(saved.contains(r#""[{\"volume\":0.3149"#), "{saved}");
    assert!(saved.contains("\"bindings\":\"[]\""), "{saved}");
}

#[test]
fn the_keyboards_menu_says_what_is_heard() {
    let off = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    for (all, not, says) in [
        (&[][..], &[][..], "None connected"), (&["A"], &[], "All keyboards"), (&["A", "B"], &[], "All keyboards"), (&["A", "B"], &["B"], "A"),
        (&["A", "B", "C"], &["B"], "2 of 3 keyboards"), (&["A", "B"], &["A", "B"], "No keyboard"), (&["A"], &["B"], "A"),
    ] { assert_eq!(heard(all, &off(not)), says, "{all:?} without {not:?}") }
}

/// Settings from before there was an input.
#[test]
fn older_settings_are_read() {
    let d = folder("older");
    fs::write(d.join("app.json"), br#"{"synth":null,"device":"coreaudio:x","buffer":64,"midi_off":["B"]}"#).unwrap();
    let s = Store::new(Some(d.clone())).settings();
    assert_eq!((s.device.as_deref(), s.buffer, s.input, s.channel, s.midi_off), (Some("coreaudio:x"), 64, None, 0, vec!["B".to_string()]));
    fs::remove_dir_all(d).unwrap();
}
