//! Saved settings that are damaged, given to every synth. A crash ends the whole test program, as it would a host.

use super::*;
use crate::synths;
use serde_json::{Value, json};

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

#[test]
fn unreadable_settings_leave_the_defaults() {
    let mut random = random(1);
    for e in synths::ALL {
        let mut s = Synth::new(&e.synth);
        s.activate(48000.0);
        let (f, good) = (s.face(), s.face().save());
        let refused = |bad: &[u8], what: &str| {
            assert!(!f.load(bad), "{}: {what} was accepted", e.id);
            assert!(f.save() == good, "{}: {what} changed something", e.id);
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

#[test]
fn wrong_values_become_right_ones() {
    let mut random = random(2);
    for e in synths::ALL {
        let mut s = Synth::new(&e.synth);
        s.activate(48000.0);
        let (f, good) = (s.face(), s.face().save());
        let (all, size) = (json_of(&good), f.size());
        // what is loaded can be saved, loaded again and played, and no value is out of its range
        let mut sound = |bad: &[u8], what: &str| {
            if !f.load(bad) { return }
            let again = f.save();
            assert!(f.load(&again), "{}: {what} was saved as something unreadable", e.id);
            assert!(f.save() == again, "{}: {what} does not settle", e.id);
            for (id, v) in json_of(&again)["params"].as_object().unwrap() {
                let kind = |v: &Value| v.as_object().unwrap().keys().next().unwrap().clone();
                assert_eq!(kind(v), kind(&all["params"][id]), "{}: {what}: {id}", e.id);
                assert!(v[kind(v)].is_number(), "{}: {what}: {id} is {v}", e.id);
            }
            let (w, h) = f.size();
            assert!(w >= size.0 / 2 && w <= size.0 * 2 && h >= size.1 / 2 && h <= size.1 * 2, "{}: {what}: a window of {w} x {h}", e.id);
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
            assert!((a - b).abs() <= 1e-3 * a.abs().max(1e-3), "{}: {id} is {b}, not {a}", e.id);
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

#[test]
fn the_host_is_told_to_read_the_values_after_a_load() {
    for e in synths::ALL {
        let s = Synth::new(&e.synth);
        let good = s.face().save();
        RESCANS.take();
        assert!(s.face().load(&good));
        assert_eq!(RESCANS.take(), [CLAP_PARAM_RESCAN_VALUES], "{}", e.id);
    }
}
