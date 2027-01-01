//! The pictures on the panel: the envelopes, and what the warp does to a line's waves.

use super::{Env, Ix, env, waves_of};
use synth_dsp::phase_distortion::{Wave, drawn};
use synth_panel::{Color32, Sketch};

const PAPER: Color32 = Color32::from_rgb(0x0d, 0x12, 0x14);
const GRID: Color32 = Color32::from_rgb(0x24, 0x2c, 0x30);
const DIM: Color32 = Color32::from_rgb(0x50, 0x5c, 0x62);
const PRINT: Color32 = Color32::from_rgb(0xa8, 0xb0, 0xb4);
const TRACE: [Color32; 2] = [Color32::from_rgb(0x7c, 0xc4, 0xf4), Color32::from_rgb(0xf4, 0x92, 0x84)];

/// In the parameters' order: pitch, warp and amplitude of line 1, then of line 2.
pub const ENVELOPES: [fn(&Sketch); 6] = [|s| envelope(s, 0), |s| envelope(s, 1), |s| envelope(s, 2), |s| envelope(s, 3), |s| envelope(s, 4), |s| envelope(s, 5)];
pub const WAVES: [fn(&Sketch); 2] = [|s| waves(s, 0), |s| waves(s, 1)];

fn paper(s: &Sketch) {
    let (w, h) = s.size();
    s.fill(0.0, 0.0, w, h, PAPER);
    for i in 1..4 { s.line(&[(0.0, h * i as f32 / 4.0), (w, h * i as f32 / 4.0)], 0.5, GRID) }
}

/// Every step up to the last: a slow one takes more room, but far less than its time, which goes from 2 ms to a minute and more. A line stands where the key is let go.
fn envelope(s: &Sketch, n: usize) {
    paper(s);
    let (w, h) = s.size();
    let value = |i: Env| s.value(env(n, i));
    let step = |i: Env, k: usize| s.value(env(n, i) + k);
    let (sustain, end) = (value(Env::sus) as usize, (value(Env::end) as usize).clamp(1, 8));
    let level = |k: usize| if k + 1 == end { 0.0 } else { step(Env::l1, k) / 99.0 };
    let wide = |k: usize| {
        let from = if k == 0 { 0.0 } else { level(k - 1) };
        let far = (level(k) - from).abs();
        if far < 0.005 { 0.03 } else { 0.05 + far.sqrt() * (1.0 - step(Env::r1, k) / 99.0).powi(2) }
    };
    const HOLD: f32 = 0.3;
    let holds = sustain > 0 && sustain < end;
    let all = (0..end).map(wide).sum::<f32>() + if holds { HOLD } else { 0.0 };
    let k = (w - 8.0) / all.max(1.2);
    let y = |l: f32| h - 5.0 - l * (h - 14.0);
    let mut x = 4.0;
    let mut points = vec![(x, y(0.0))];
    for i in 0..end {
        x += wide(i) * k;
        points.push((x, y(level(i))));
        if holds && i + 1 == sustain {
            x += HOLD * k;
            points.push((x, y(level(i))));
            s.line(&[(x, 3.0), (x, h - 3.0)], 0.7, DIM);
        }
    }
    let colour = TRACE[n / 3];
    s.line(&points, 1.5, colour);
    points.iter().for_each(|p| s.dot(p.0, p.1, 1.8, colour));
}

/// Two cycles: the sine that every wave starts from, half way, and at full warp.
fn waves(s: &Sketch, line: usize) {
    paper(s);
    let (w, h) = s.size();
    let v = |i: Ix, j: Ix| s.value(if line == 0 { i } else { j } as usize) as usize;
    let (waves, window) = waves_of(v(Ix::first1, Ix::first2), v(Ix::second1, Ix::second2), v(Ix::window1, Ix::window2));
    s.line(&[(w / 2.0, 0.0), (w / 2.0, h)], 0.5, DIM);
    // a wave's edge is never as steep as the chip's highest warp in a note that can be drawn
    for (warp, colour, thick) in [(0.0f32, DIM, 0.8), (0.5, TRACE[line].gamma_multiply(0.5), 0.9), (0.93, TRACE[line], 1.4)] {
        let n = 2 * w as usize;
        let points: Vec<_> = (0..=n).map(|i| {
            let t = 2.0 * i as f32 / n as f32;
            let half = (t as usize).min(1);
            (w * i as f32 / n as f32, h - 5.0 - (h - 10.0) * drawn(waves[half], window, (t - half as f32).min(0.9999), if waves[half] == Wave::Resonance { warp.max(1.0 / 16.0) } else { warp }))
        }).collect();
        s.line(&points, thick, colour);
    }
    if s.value(if line == 0 { Ix::second1 } else { Ix::second2 } as usize) == 0.0 { s.text(w - 12.0, 7.0, 6.5, "x 2", PRINT) }
}
