//! Real MIDI, through ports that only exist here. One test, as macOS tells only one thread about ports that come and go.
#![cfg(target_os = "macos")]

use midir::MidiOutput;
use midir::os::unix::VirtualOutput;
use std::time::{Duration, Instant};
use synth_app::{audio::{Link, Sound}, midi::Midi, rack::Rack, settings::Store};

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopDefaultMode: *const std::ffi::c_void;
    fn CFRunLoopRunInMode(mode: *const std::ffi::c_void, seconds: f64, after_one: u8) -> i32;
}

/// Lets the system deliver its news, until `done` or for three seconds.
fn wait(mut done: impl FnMut() -> bool) -> bool {
    let since = Instant::now();
    while since.elapsed() < Duration::from_secs(3) {
        // Safety: this thread's own run loop
        unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.05, 0) };
        if done() { return true }
    }
    false
}

fn keyboard(name: &str) -> midir::MidiOutputConnection {
    MidiOutput::new("test").unwrap().create_virtual(name).unwrap()
}

#[test]
fn keyboards_come_play_and_go() {
    let name = format!("Test keys {}", std::process::id());
    let link = std::sync::Arc::new(Link::default());
    let mut midi = Midi::new(link.clone());
    midi.scan(&[]);
    // leave the real ones alone
    let mut off: Vec<String> = midi.keyboards.iter().map(|k| k.name.clone()).collect();
    midi.scan(&off);
    while link.midi.pop().is_some() {}

    // plugged in while the app runs
    let mut keys = keyboard(&name);
    assert!(wait(|| { midi.scan(&off); midi.listening() == 1 }), "a new keyboard isn't noticed");
    let sent = [[0x90, 60, 100], [0xE3, 12, 99], [0xB0, 1, 64], [0xB0, 64, 127], [0xBF, 21, 5], [0xA0, 60, 70], [0x80, 60, 0]];
    for m in sent { keys.send(&m).unwrap() }
    keys.send(&[0xD0, 33]).unwrap();
    keys.send(&[0xF8]).unwrap();
    assert!(wait(|| link.midi.len() >= 8), "{} arrived", link.midi.len());
    let got: Vec<_> = std::iter::from_fn(|| link.midi.pop()).collect();
    assert_eq!(got, [&sent[..], &[[0xD0, 33, 0]]].concat());

    // turned off, and on again
    off.push(name.clone());
    midi.scan(&off);
    assert_eq!(midi.listening(), 0);
    off.pop();
    midi.scan(&off);
    assert_eq!(midi.listening(), 1);

    // unplugged with a key down: everything is let go
    while link.midi.pop().is_some() {}
    drop(keys);
    assert!(wait(|| { midi.scan(&off); midi.listening() == 0 }), "a keyboard that has gone is still listed");
    assert!(std::iter::from_fn(|| link.midi.pop()).any(|m| m == [0xB0, 123, 0]));

    // the whole way to the sound
    let dir = std::env::temp_dir().join(format!("synth-app-test-{}", std::process::id()));
    let mut rack = Rack::new(Store::new(Some(dir.clone())), Sound::Off);
    for k in &off { rack.listen(k, false) }
    rack.pick(&synth_app::synths::ALL[0]);
    let mut keys = keyboard(&name);
    assert!(wait(|| { rack.midi.scan(&off); rack.midi.listening() == 1 }));
    keys.send(&[0x90, 57, 100]).unwrap();
    assert!(wait(|| rack.audio.peak() > 0.02), "a note from a keyboard makes no sound");
    drop(rack);

    // what was chosen is there the next time
    let again = Rack::new(Store::new(Some(dir.clone())), Sound::Off);
    assert_eq!(again.playing.as_ref().map(|p| p.entry.id), Some(synth_app::synths::ALL[0].id));
    assert_eq!(again.settings.midi_off, off);
    drop(again);
    std::fs::remove_dir_all(dir).unwrap();
}
