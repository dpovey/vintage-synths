//! For the synths' tests: every sound at every rate. A filter whose corner lies above half the rate can grow without end, which at 44.1 kHz nobody hears.

use super::*;

/// What hosts use, and the odd ones between them and around them that clap-validator and its like ask for.
pub const RATES: [f32; 18] = [
    1234.5678, 8000.0, 10_000.0, 11_025.0, 12_345.678, 16_000.0, 17_000.0, 22_050.0, 32_000.0, 44_100.0, 45_678.9, 48_000.0, 88_200.0, 96_000.0, 123_456.78, 192_000.0, 384_000.0, 768_000.0,
];

impl<I: Instrument> Synth<I> {
    /// As it opens, and with each patch of its own: random keys, pedal and wheels in blocks of any size, and never a number that isn't one.
    pub fn check_rates() {
        let library: serde_json::Value = serde_json::from_str(I::PATCHES).expect("the patch library is JSON");
        let patches = std::iter::once(None).chain(library.as_array().into_iter().flatten().map(|p| Some(&p["patch"])));
        let own = I::Params::default();
        let params = own.param_map();
        let mut wrong = Vec::new();
        for (k, saved) in patches.enumerate() {
            let values = saved.map(|p| &p["values"]);
            // Safety: `own` lives
            let patch = I::patch(&mut |i| unsafe {
                let Some((_, p, _)) = params.get(i) else { return 0.0 };
                let v = values.and_then(|v| v[I::IDS[i]].as_f64()).map_or(p.default_normalized_value(), |v| p.preview_normalized(v as f32));
                p.preview_plain(v)
            });
            for sr in RATES {
                let (mut e, mut dice) = (I::Engine::new(sr), synth_dsp::Noise::new(0x1234_5678 + k as u32));
                let mut dice = |n: u32| ((0.5 + 0.5 * dice.next()) * n as f32).min(n as f32 - 1.0).max(0.0) as u32;
                // what grows does so with every sample, so the high rates get no more of them
                let (mut at, end) = (0, (0.2 * sr).min(6000.0) as usize + 600);
                while at < end {
                    match dice(40) {
                        0..8 => e.note_on(24 + dice(84) as u8, 0.2 + 0.1 * dice(8) as f32, &patch),
                        8..14 => e.note_off(24 + dice(84) as u8, &patch),
                        14 => e.pedal(dice(2) == 1, &patch),
                        15 => e.bend(dice(3) as f32 - 1.0),
                        16 => e.wheel(0.5 * dice(3) as f32),
                        _ => {}
                    }
                    let n = 1 + dice(BLOCK as u32) as usize;
                    let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
                    e.render(&patch, &mut l[..n], &mut r[..n]);
                    if let Some(i) = (0..n).find(|i| !(l[*i].abs() < 1e3 && r[*i].abs() < 1e3)) {
                        wrong.push(format!("{} at {sr} Hz: {} and {} at sample {}", saved.map_or("Init", |p| p["name"].as_str().unwrap_or("?")), l[i], r[i], at + i));
                        break;
                    }
                    at += n;
                }
            }
        }
        assert!(wrong.is_empty(), "{}:\n{}", I::NAME, wrong.join("\n"));
    }
}
