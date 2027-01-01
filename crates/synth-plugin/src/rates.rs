//! Every sound at every rate, tested in each plug-in by `check_panel_and_presets`. A filter whose corner lies above half the rate can grow without end, which at 44.1 kHz nobody hears.

use super::*;
use crate::outboard::{Outboard, Unit};
use synth_dsp::{Noise, tape::Song};

/// What hosts use, and the odd ones between them and around them that clap-validator and its like ask for.
const RATES: [f32; 18] = [
    1234.5678, 8000.0, 10_000.0, 11_025.0, 12_345.678, 16_000.0, 17_000.0, 22_050.0, 32_000.0, 44_100.0, 45_678.9, 48_000.0, 88_200.0, 96_000.0, 123_456.78, 192_000.0, 384_000.0, 768_000.0,
];
/// So many patches at each rate at least, besides the sound it opens with. They take turns; `EVERY_PATCH=1` plays all at all rates, and the knobs at random a dozen times.
const AT_ONCE: usize = 1;
/// What grows does so with every sample, so the high rates get no more of them than this.
const MOST: f32 = 1200.0;
const TEMPO: f64 = 120.0;
/// 120 dB over full scale. Talk-E76 with all its levels up and eight keys down comes to 99 with loud noise, and stays there; what runs off passes any limit.
const LOUDEST: f32 = 1e6;

struct Dice(Noise);
impl Dice {
    fn new(k: usize) -> Self { Self(Noise::new(0x1234_5678 + k as u32)) }
    fn share(&mut self) -> f32 { 0.5 + 0.5 * self.0.next() }
    fn below(&mut self, n: usize) -> usize { ((self.share() * n as f32) as usize).min(n - 1) }
    /// Noise for a while, then nothing for a while.
    fn sound(&mut self, at: usize, to: &mut [f32]) { to.iter_mut().for_each(|x| *x = if at / 700 % 3 < 2 { self.0.next() } else { 0.0 }) }
}

/// Plays blocks of any size until the end or the first sample that is no number, or far too large for one, and says what was wrong.
fn play(what: &str, sr: f32, dice: &mut Dice, mut block: impl FnMut(&mut Dice, usize, &mut [f32], &mut [f32])) -> Option<String> {
    let (mut at, end) = (0, (0.2 * sr).min(MOST) as usize + 600);
    while at < end {
        let n = 1 + dice.below(BLOCK);
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        block(dice, at, &mut l[..n], &mut r[..n]);
        if let Some(i) = (0..n).find(|i| !(l[*i].abs() < LOUDEST && r[*i].abs() < LOUDEST)) { return Some(format!("{what} at {sr} Hz: {} and {} at sample {}", l[i], r[i], at + i)) }
        at += n;
    }
    None
}
fn beat(at: usize, sr: f32) -> f64 { at as f64 / sr as f64 * TEMPO / 60.0 }

impl<I: Instrument> Synth<I> {
    /// As it opens, with patches of its own, and with the knobs where no patch has them: random keys, pedal and wheels, the song running, and noise where it takes a sound in.
    pub(super) fn check_rates() {
        let mut s = Self::ready();
        let all = s.library.clone();
        let patches = all.all();
        let (every, chances) = if std::env::var_os("EVERY_PATCH").is_some() { (1, 12) } else { ((patches.len() - 1).div_ceil(AT_ONCE).clamp(1, RATES.len()), 1) };
        let mut wrong = Vec::new();
        for (j, sr) in RATES.into_iter().enumerate() {
            s.engine = I::Engine::new(sr);
            for (k, p) in patches.iter().enumerate().filter(|(k, _)| *k == 0 || (k + j) % every == 0) {
                s.put(p);
                wrong.extend(s.play_at(sr, &p.name, k));
            }
            for n in 0..=chances {
                s.put(&patches[0]);
                let (up, mut dice) = (n == 0, Dice::new(100 * n + j));
                for i in 0..s.ptrs.len() {
                    // Safety: see `Send` for `Synth`
                    let host = unsafe { s.ptrs[i].unmodulated_normalized_value() };
                    s.shared.drive(i, if up { 1.0 } else { dice.share() }, host);
                }
                wrong.extend(s.play_at(sr, if up { "all up" } else { "at random" }, j));
            }
        }
        assert!(wrong.is_empty(), "{}:\n{}", I::NAME, wrong.join("\n"));
    }
    /// With everything as it stands, from silence.
    fn play_at(&mut self, sr: f32, what: &str, k: usize) -> Option<String> {
        self.engine.reset();
        let patch = self.patch();
        play(what, sr, &mut Dice::new(k), |dice, at, l, r| {
            self.connect(&Transport { tempo: TEMPO, beat: Some(beat(at, sr)) });
            self.strike(dice, &patch);
            if I::INPUTS != Inputs::None {
                let mut ins = [[0.0; BLOCK]; 2];
                ins.iter_mut().for_each(|x| dice.sound(at, &mut x[..l.len()]));
                self.engine.hear(&ins[0][..l.len()], &ins[1][..l.len()]);
            }
            self.engine.render(&patch, l, r);
        })
    }
    /// An engine with cables makes silence of what is no number, so a filter that runs off in it shows only in how loud a patch is: at low rates as at 22,050 Hz.
    pub(super) fn check_levels() {
        if I::JACKS.is_empty() && !I::MATRIX { return }
        let mut s = Self::ready();
        let all = s.library.clone();
        let mut wrong = Vec::new();
        for (k, p) in all.all().iter().enumerate() {
            s.put(p);
            let [usual, low @ ..] = [22_050.0, 8000.0, 12_345.678, 16_000.0].map(|sr| (sr, s.level(sr, k)));
            for (sr, db) in low {
                if (db - usual.1).abs() > 20.0 { wrong.push(format!("{} at {sr} Hz: {db:.1} dB, and {:.1} at {} Hz", p.name, usual.1, usual.0)) }
            }
        }
        assert!(wrong.is_empty(), "{}:\n{}", I::NAME, wrong.join("\n"));
    }
    /// In dB, over 0.4 s with the same strikes at the same times at every rate, one in each 5 ms.
    fn level(&mut self, sr: f32, k: usize) -> f64 {
        self.engine = I::Engine::new(sr);
        let (patch, mut dice, mut noise) = (self.patch(), Dice::new(k), Dice::new(k));
        let (mut at, mut sum) = (0, 0.0);
        for tick in 1..=80 {
            self.strike(&mut dice, &patch);
            let end = (tick as f32 * 0.005 * sr) as usize;
            while at < end {
                let n = (end - at).min(BLOCK);
                self.connect(&Transport { tempo: TEMPO, beat: Some(beat(at, sr)) });
                if I::INPUTS != Inputs::None {
                    // as much of it in each band at every rate
                    let x: [f32; BLOCK] = std::array::from_fn(|_| (sr / 48_000.0).sqrt() * noise.0.next());
                    self.engine.hear(&x[..n], &x[..n]);
                }
                let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
                self.engine.render(&patch, &mut l[..n], &mut r[..n]);
                sum += l.iter().chain(&r).map(|x| (*x as f64).powi(2)).sum::<f64>();
                at += n;
            }
        }
        10.0 * (sum / (2 * at) as f64 + 1e-10).log10()
    }
    /// A key, the pedal, a wheel or nothing.
    fn strike(&mut self, dice: &mut Dice, patch: &Patch<I>) {
        let (e, key) = (&mut self.engine, 30 + dice.below(56) as u8);
        match dice.below(40) {
            0..16 => e.note_on(key, 0.2 + 0.8 * dice.share(), patch),
            16..24 => e.note_off(key, patch),
            24 => e.pedal(dice.below(2) == 1, patch),
            25 => e.bend(dice.below(3) as f32 - 1.0),
            26 => e.wheel(0.5 * dice.below(3) as f32),
            _ => {}
        }
    }
}

impl<U: Unit> Outboard<U> {
    /// As it opens, with every knob at either end, and with the knobs at random.
    pub(super) fn check_rates() {
        let (own, shared, mut wrong) = (U::Params::default(), Shared::default(), Vec::new());
        let params = own.param_map();
        for (k, name) in ["as it opens", "all down", "all up", "at random", "at random again", "and again"].into_iter().enumerate() {
            let mut dice = Dice::new(k);
            // Safety: `own` lives
            let knobs: Vec<f32> = params.iter().map(|(_, p, _)| unsafe { p.preview_plain(match k { 0 => p.default_normalized_value(), 1 => 0.0, 2 => 1.0, _ => dice.share() }) }).collect();
            for sr in RATES {
                let mut sound = U::make(sr);
                wrong.extend(play(name, sr, &mut dice, |dice, at, l, r| {
                    dice.sound(at, l);
                    dice.sound(at, r);
                    U::run(&mut sound, &|i| knobs[i], &Song { playing: true, beat: beat(at, sr), tempo: TEMPO, beats_in_bar: 4.0 }, &shared, l, r);
                }));
            }
        }
        assert!(wrong.is_empty(), "{}:\n{}", U::NAME, wrong.join("\n"));
    }
}

/// The effects that every synth has, all on at once.
#[cfg(test)]
#[test]
fn the_effects_after_a_synth_sound_at_every_rate() {
    let own = effects::FxParams::default();
    let params = own.param_map();
    let mut wrong = Vec::new();
    for (k, name) in ["as they open", "all down", "all up", "at random", "at random again", "and again"].into_iter().enumerate() {
        let mut dice = Dice::new(k);
        let mut values = [0.0; effects::COUNT];
        // Safety: `own` lives
        for (v, (id, p, _)) in values.iter_mut().zip(&params) {
            let on = synth_dsp::fx::ALL.iter().any(|e| *id == format!("fx_{}", e.id));
            *v = unsafe { p.preview_plain(if on { 1.0 } else { match k { 0 => p.default_normalized_value(), 1 => 0.0, 2 => 1.0, _ => dice.share() } }) };
        }
        for sr in RATES {
            let mut chain = effects::Chain::new(sr);
            wrong.extend(play(name, sr, &mut dice, |dice, at, l, r| {
                dice.sound(at, l);
                dice.sound(at, r);
                chain.process(&values, TEMPO, l, r);
            }));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
