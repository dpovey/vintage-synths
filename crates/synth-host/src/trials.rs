//! What a program that hosts plug-ins tests with those it has: saved settings that are damaged, and values that aren't numbers.
//! A crash ends the whole test program, as it would a host.

use crate::clap::{MAX_FRAMES, Synth, call, events_ignore};
use clap_sys::audio_buffer::clap_audio_buffer;
use clap_sys::events::*;
use clap_sys::ext::params::*;
use clap_sys::process::clap_process;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use synth_plugin::Linked;

thread_local! {
    /// What each synth has told this thread's host to read again.
    pub static RESCANS: RefCell<Vec<clap_param_rescan_flags>> = const { RefCell::new(Vec::new()) };
}

/// The same numbers every time: each call gives one below `n`.
fn random(mut x: u64) -> impl FnMut(usize) -> usize {
    move |n| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 16) as usize % n
    }
}

/// As nih-plug saves it: the length, then JSON.
fn framed(json: &[u8]) -> Vec<u8> {
    [&(json.len() as u64).to_le_bytes(), json].concat()
}
fn json_of(saved: &[u8]) -> Value {
    serde_json::from_slice(&saved[8..]).unwrap()
}
fn plays(s: &mut Synth) {
    let (mut l, mut r) = ([0.0; 512], [0.0; 512]);
    s.start();
    s.process(&[[0x90, 60, 100]], &mut l, &mut r);
    s.process(&[[0x80, 60, 0]], &mut l, &mut r);
    s.stop();
    assert!(l.iter().chain(&r).all(|x| x.is_finite()));
}

pub fn unreadable_settings_leave_the_defaults(all: &[Linked]) {
    let mut random = random(1);
    for e in all {
        let mut s = Synth::new(e);
        s.activate(48000.0);
        let (f, good) = (s.face(), s.face().save());
        let refused = |bad: &[u8], what: &str| {
            assert!(!f.load(bad), "{}: {what} was accepted", e.name);
            assert!(f.save() == good, "{}: {what} changed something", e.name);
        };
        for n in (0..20).chain((20..good.len()).step_by(97)).chain([good.len() - 1]) { refused(&good[..n], &format!("the first {n} bytes")) }
        // a length that isn't true, on real settings and on noise
        let noise: Vec<u8> = (0..1 << 20).map(|_| random(256) as u8).collect();
        for n in [0, 1, good.len() as u64 - 9, good.len() as u64, 1 << 40, i64::MAX as u64, i64::MAX as u64 + 1, u64::MAX] {
            for data in [&good[8..], &noise] { refused(&[&n.to_le_bytes(), data].concat(), &format!("a length of {n}")) }
        }
        refused(&noise, "noise");
        refused(&framed(&noise), "noise with its length");
        refused(&framed(&[b'['; 100_000]), "deep nesting");
        for wrong in ["null", "[]", "{}", r#"{"params":7,"fields":{}}"#] { refused(&framed(wrong.as_bytes()), wrong) }
        plays(&mut s);
    }
}

pub fn wrong_values_become_right_ones(all: &[Linked]) {
    let mut random = random(2);
    for e in all {
        let mut s = Synth::new(e);
        s.activate(48000.0);
        let (f, good) = (s.face(), s.face().save());
        let (all, size) = (json_of(&good), f.size());
        // what is loaded can be saved, loaded again and played, and no value is out of its range
        let mut sound = |bad: &[u8], what: &str| {
            if !f.load(bad) { return }
            let again = f.save();
            assert!(f.load(&again), "{}: {what} was saved as something unreadable", e.name);
            assert!(f.save() == again, "{}: {what} does not settle", e.name);
            for (id, v) in json_of(&again)["params"].as_object().unwrap() {
                let kind = |v: &Value| v.as_object().unwrap().keys().next().unwrap().clone();
                assert_eq!(kind(v), kind(&all["params"][id]), "{}: {what}: {id}", e.name);
                assert!(v[kind(v)].is_number(), "{}: {what}: {id} is {v}", e.name);
            }
            let (w, h) = f.size();
            assert!(w >= size.0 / 2 && w <= size.0 * 2 && h >= size.1 / 2 && h <= size.1 * 2, "{}: {what}: a window of {w} x {h}", e.name);
            plays(&mut s);
        };
        for v in [json!({"f32": 1e300}), json!({"f32": -1e300}), json!({"f32": 0}), json!({"i32": i32::MAX}), json!({"i32": i32::MIN}), json!({"i32": 3e9}), json!({"f32": null}), json!({"string": "x"})] {
            let mut bad = all.clone();
            for p in bad["params"].as_object_mut().unwrap().values_mut() { *p = v.clone() }
            sound(&framed(&serde_json::to_vec(&bad).unwrap()), &v.to_string());
        }
        // the wrong kind of value is as good as none
        let mut bad = all.clone();
        for (n, p) in bad["params"].as_object_mut().unwrap().values_mut().enumerate() { *p = [json!({"bool": true}), json!({"f32": null}), json!(null)][n % 3].clone() }
        assert!(f.load(&framed(&serde_json::to_vec(&bad).unwrap())));
        let now = json_of(&f.save());
        for (id, v) in all["params"].as_object().unwrap() {
            // the default comes back through its rounded place on the dial
            let number = |v: &Value| v["f32"].as_f64().or(v["i32"].as_f64()).unwrap();
            let (a, b) = (number(v), number(&now["params"][id]));
            assert!((a - b).abs() <= 1e-3 * a.abs().max(1e-3), "{}: {id} is {b}, not {a}", e.name);
        }
        let fields = [
            ("window", r#"{"size":[4294967295,4294967295]}"#), ("window", r#"{"size":[0,0]}"#), ("window", r#"{"size":[-1,"x"]}"#), ("window", "\u{0}"),
            ("bindings", r#"[[255,255,"cutoff"],[200,200,"nothing"]]"#), ("bindings", "{}"), ("preset", "7"),
            ("cartridge", r#""f0430900""#), ("cartridge", r#""not a file""#), ("cartridge", "[]"),
        ];
        for (k, v) in fields {
            let mut bad = all.clone();
            bad["fields"][k] = v.into();
            sound(&framed(&serde_json::to_vec(&bad).unwrap()), v);
        }
        let mut bad = all.clone();
        bad["fields"]["window"] = json!({"size": [size.0 * 1000, size.1 * 1000]}).to_string().into();
        sound(&framed(&serde_json::to_vec(&bad).unwrap()), "a huge window of the right shape");
        // real settings with a few bytes changed
        for n in 0..400 {
            let mut bad = good.clone();
            for _ in 0..1 + n % 4 {
                let at = 8 + random(bad.len() - 8);
                bad[at] = if n % 2 == 0 { b"0123456789-e.\",:{}[]"[random(20)] } else { random(128) as u8 };
            }
            sound(&bad, &String::from_utf8_lossy(&bad));
        }
    }
}

pub fn the_host_is_told_to_read_the_values_after_a_load(all: &[Linked]) {
    for e in all {
        let s = Synth::new(e);
        let good = s.face().save();
        RESCANS.take();
        assert!(s.face().load(&good));
        assert_eq!(RESCANS.take(), [CLAP_PARAM_RESCAN_VALUES], "{}", e.name);
    }
}

/// Events of any kind, and where the song is, for one run of samples. Gives the left channel.
fn send(s: &mut Synth, events: &[&clap_event_header], song: Option<&clap_event_transport>) -> Vec<f32> {
    unsafe extern "C" fn len(l: *const clap_input_events) -> u32 {
        unsafe { (&*((*l).ctx as *const &[&clap_event_header])).len() as u32 }
    }
    unsafe extern "C" fn get(l: *const clap_input_events, i: u32) -> *const clap_event_header {
        unsafe { (&*((*l).ctx as *const &[&clap_event_header]))[i as usize] }
    }
    let (mut l, mut r) = (vec![0.0; 256], vec![0.0; 256]);
    let mut channels = [l.as_mut_ptr(), r.as_mut_ptr()];
    let mut out = clap_audio_buffer { data32: channels.as_mut_ptr(), data64: null_mut(), channel_count: 2, latency: 0, constant_mask: 0 };
    call!(s.plugin, process, &clap_process {
        steady_time: -1, frames_count: 256, transport: song.map_or(null(), |t| t), audio_inputs: null(), audio_outputs: &mut out,
        audio_inputs_count: 0, audio_outputs_count: 1,
        in_events: &clap_input_events { ctx: &raw const events as *mut c_void, size: Some(len), get: Some(get) },
        out_events: &clap_output_events { ctx: null_mut(), try_push: Some(events_ignore) },
    });
    l
}
fn header<T>(type_: u16) -> clap_event_header {
    clap_event_header { size: size_of::<T>() as u32, time: 0, space_id: CLAP_CORE_EVENT_SPACE_ID, type_, flags: 0 }
}

/// A host may send what isn't a number: as a parameter's value or modulation, with a note, or as the song's tempo. A synth that takes it
/// may calculate for ever, and the host's audio with it.
pub fn what_is_not_a_number_changes_nothing(all: &[Linked]) {
    fn one(e: &Linked) {
        let mut s = Synth::new(e);
        for rate in [f64::NAN, f64::INFINITY, 0.0, -48000.0, 1e-30, 1e30] { assert!(!call!(s.plugin, activate, rate, 1, MAX_FRAMES as u32), "{} plays at {rate} Hz", e.name) }
        s.activate(48000.0);
        let (f, good) = (s.face(), s.face().save());
        let params = f.extension::<clap_plugin_params>(CLAP_EXT_PARAMS);
        let ids: Vec<u32> = (0..unsafe { params.count.unwrap()(s.plugin) }).map(|i| {
            let mut info = unsafe { std::mem::zeroed::<clap_param_info>() };
            assert!(unsafe { params.get_info.unwrap()(s.plugin, i, &mut info) });
            info.id
        }).collect();
        let note = |type_, velocity| clap_event_note { header: header::<clap_event_note>(type_), note_id: -1, port_index: 0, channel: 0, key: 60, velocity };
        let (on, off) = (note(CLAP_EVENT_NOTE_ON, 0.8), note(CLAP_EVENT_NOTE_OFF, f64::NAN));
        s.start();
        send(&mut s, &[&on.header], None);
        for id in &ids {
            let value = clap_event_param_value {
                header: header::<clap_event_param_value>(CLAP_EVENT_PARAM_VALUE), param_id: *id, cookie: null_mut(), note_id: -1, port_index: -1, channel: -1, key: -1, value: f64::NAN,
            };
            let amount = clap_event_param_mod {
                header: header::<clap_event_param_mod>(CLAP_EVENT_PARAM_MOD), param_id: *id, cookie: null_mut(), note_id: -1, port_index: -1, channel: -1, key: -1, amount: f64::NAN,
            };
            send(&mut s, &[&value.header, &amount.header], None);
        }
        for odd in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            send(&mut s, &[&note(CLAP_EVENT_NOTE_ON, odd).header], None);
            for expression_id in [
                CLAP_NOTE_EXPRESSION_VOLUME, CLAP_NOTE_EXPRESSION_PAN, CLAP_NOTE_EXPRESSION_TUNING, CLAP_NOTE_EXPRESSION_VIBRATO, CLAP_NOTE_EXPRESSION_EXPRESSION,
                CLAP_NOTE_EXPRESSION_BRIGHTNESS, CLAP_NOTE_EXPRESSION_PRESSURE,
            ] {
                // one key, and all of them
                for key in [60, -1] {
                    let x = clap_event_note_expression {
                        header: header::<clap_event_note_expression>(CLAP_EVENT_NOTE_EXPRESSION), expression_id, note_id: -1, port_index: 0, channel: 0, key, value: odd,
                    };
                    send(&mut s, &[&x.header], None);
                }
            }
            // the place in beats, or in seconds, from which the beats are then worked out with the tempo
            for timeline in [CLAP_TRANSPORT_HAS_BEATS_TIMELINE, CLAP_TRANSPORT_HAS_SECONDS_TIMELINE] {
                let mut t = unsafe { std::mem::zeroed::<clap_event_transport>() };
                t.header = header::<clap_event_transport>(CLAP_EVENT_TRANSPORT);
                t.flags = CLAP_TRANSPORT_HAS_TEMPO | timeline | CLAP_TRANSPORT_HAS_TIME_SIGNATURE | CLAP_TRANSPORT_IS_PLAYING;
                (t.tempo, t.tsig_num, t.tsig_denom) = (odd, 4, 4);
                (t.song_pos_beats, t.song_pos_seconds) = (clap_sys::fixedpoint::CLAP_BEATTIME_FACTOR, clap_sys::fixedpoint::CLAP_SECTIME_FACTOR);
                for _ in 0..4 { send(&mut s, &[], Some(&t)); }
            }
        }
        send(&mut s, &[&off.header], None);
        s.stop();
        assert!(f.save() == good, "{}: a setting has changed", e.name);
        plays(&mut s);
    }
    for e in all {
        // on a thread of its own, or a synth that never comes back would take the test with it
        let (done, wait) = std::sync::mpsc::channel();
        let e = *e;
        std::thread::spawn(move || { one(&e); let _ = done.send(()); });
        match wait.recv_timeout(std::time::Duration::from_secs(600)) {
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => panic!("{} hangs", e.name),
            r => assert!(r.is_ok(), "{} failed: see above", e.name),
        }
    }
}

/// What takes long to make is made on the main thread, as a synth is made, loaded or given a rate: none waits for that, or for another synth's, as it plays.
/// `asked`: how often this thread has asked for such a part, `synth_dsp::made::asked`.
pub fn nothing_slow_is_made_on_the_audio_thread(all: &[Linked], asked: fn() -> usize) {
    for e in all {
        let mut s = Synth::new(e);
        s.activate(48000.0);
        let made = asked();
        plays(&mut s);
        call!(s.plugin, reset);
        plays(&mut s);
        assert_eq!(asked(), made, "{}", e.name);
    }
    assert!(asked() > 0);
}
