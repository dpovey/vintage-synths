//! A synth plays the same whatever blocks the host asks for, tested in each plug-in by what `export!` adds. A block may end anywhere, so what an engine
//! does only now and then goes by a count of its own (`synth_dsp::around::Pace`), and never by how long a run is or how many there have been.

use super::*;
use synth_dsp::Noise;

/// What hosts use and what they don't; 0: another at each.
const SIZES: [usize; 6] = [1, 37, 64, 480, 4096, 0];
const USUAL: usize = 512;
const RATES: [f32; 3] = [48_000.0, 44_100.0, 96_000.0];
const TEMPO: f64 = 127.0;
/// -100 dB: a host's position in the song is rounded at each block.
const SAME: f32 = 1e-5;
/// Those that don't yet, and why is in F-2036. The long test says when one does.
const DIFFERENT: [&str; 17] = [
    "Digi-C84", "Digi-Y83", "Duo-A78", "Frankensynth-26", "Mono-K78", "Mono-K78 Insert", "Mono-M70", "Mono-Ob74", "Octa-Ob80", "Organ-H55", "Poly-R82", "Poly-S78", "Quad-R78",
    "Sample-F83", "String-A74", "Twin-Y77", "Wire-Om75",
];

/// What happens at a sample, wherever that is in a block.
#[derive(Clone, Copy, Debug)]
enum Do { On(u8, f32), Off(u8), Pedal(bool), Bend(f32), Wheel(f32), Press(f32), Set(usize, f32) }

struct Dice(Noise);
impl Dice {
    fn share(&mut self) -> f32 { 0.5 + 0.5 * self.0.next() }
    fn below(&mut self, n: usize) -> usize { ((self.share() * n as f32) as usize).min(n - 1) }
}

/// Keys one by one into a chord, the wheels and some knobs while they sound, a pause long enough to rest, and a chord again.
fn score(sr: f32, k: usize, knobs: usize) -> (Vec<(usize, Do)>, usize) {
    let mut dice = Dice(Noise::new(0x5bd1_e995 + k as u32));
    for _ in 0..8 { dice.share(); }
    let mut all: Vec<(f32, Do)> = vec![
        (0.011, Do::On(48, 0.8)), (0.0531, Do::On(36, 0.6)), (0.0977, Do::On(55, 0.9)), (0.0977, Do::On(64, 0.4)), (0.171, Do::Bend(0.37)), (0.203, Do::Wheel(0.6)),
        (0.2603, Do::Press(0.5)), (0.313, Do::Pedal(true)), (0.331, Do::Off(55)), (0.3719, Do::Bend(0.0)), (0.402, Do::On(42, 0.7)),
        (0.62, Do::Off(36)), (0.62, Do::Off(42)), (0.6551, Do::Wheel(0.0)), (0.66, Do::Press(0.0)), (0.683, Do::Pedal(false)), (0.6913, Do::Off(64)), (0.7, Do::Off(48)),
        (1.807, Do::On(60, 0.7)), (1.8071, Do::On(67, 0.5)), (1.913, Do::On(38, 0.9)), (2.1, Do::Off(60)),
    ];
    for t in [0.1291, 0.2317, 0.4411, 0.5003, 0.5501, 1.2007, 2.007] { all.push((t, Do::Set(dice.below(knobs), dice.share()))) }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    (all.into_iter().map(|(t, e)| ((t * sr) as usize, e)).collect(), (2.3 * sr) as usize)
}

impl<I: Instrument> Synth<I> {
    /// As the wrapper does it: stretches of `BLOCK` at most, from the start of the host's block or the last event. Main and parts, one after the other.
    fn in_blocks(&mut self, sr: f32, size: usize, (events, end): &(Vec<(usize, Do)>, usize), song: bool) -> Vec<Vec<f32>> {
        let (mut dice, mut heard) = (Dice(Noise::new(77)), Dice(Noise::new(5)));
        let mut out = vec![Vec::new(); 2 + I::OUTPUTS.len()];
        let mut events = events.iter().peekable();
        let per_sample = TEMPO / 60.0 / sr as f64;
        let mut start = 0;
        let mut patch = self.patch();
        while start < *end {
            let n = if size == 0 { 1 + dice.below(1500) } else { size }.min(end - start);
            let beat = start as f64 * per_sample;
            self.connect(&Transport { tempo: TEMPO, beat: song.then_some(beat) });
            let mut at = 0;
            while at < n {
                self.engine.transport(&Transport { tempo: TEMPO, beat: song.then_some(beat + at as f64 * per_sample) });
                while let Some((_, e)) = events.next_if(|e| e.0 <= start + at) {
                    match *e {
                        Do::On(key, v) => self.engine.note_on(key, v, &patch),
                        Do::Off(key) => self.engine.note_off(key, &patch),
                        Do::Pedal(on) => self.engine.pedal(on, &patch),
                        Do::Bend(v) => self.engine.bend(v),
                        Do::Wheel(v) => self.engine.wheel(v),
                        Do::Press(v) => self.engine.express(Expression::Pressure, v),
                        Do::Set(i, v) => {
                            self.turn(i, v);
                            patch = self.patch();
                        }
                    }
                }
                let mut to = (at + BLOCK).min(n);
                if let Some(e) = events.peek() { to = to.min(e.0 - start) }
                let n = to - at;
                if I::INPUTS != Inputs::None {
                    let mut x = [0.0; BLOCK];
                    x[..n].iter_mut().enumerate().for_each(|(i, x)| { let w = heard.0.next(); *x = if (start + at + i) % 9000 < 6000 { 0.3 * w } else { 0.0 } });
                    self.engine.hear(&x[..n], &x[..n]);
                }
                let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
                self.engine.render(&patch, &mut l[..n], &mut r[..n]);
                out[0].extend(&l[..n]);
                out[1].extend(&r[..n]);
                for i in 0..I::OUTPUTS.len() { out[2 + i].extend(&self.engine.part(i)[..n]) }
                at = to;
            }
            start += n;
        }
        out
    }
    /// Its own sound, without the effects, in blocks of these sizes against blocks of `USUAL`: with the patch it opens with, another, and the knobs at
    /// random; or with `every` patch and more of chance.
    pub fn check_blocks(every: bool) {
        let mut s = Self::ready();
        let library = s.library.clone();
        let patches = library.all();
        // the patch, or the knobs at random by this number
        let cases: Vec<Result<usize, u32>> = if every { (0..patches.len()).map(Ok).chain((0..24).map(Err)).collect() } else { vec![Ok(0), Ok(patches.len() / 2), Err(1)] };
        let (mut wrong, mut worst) = (Vec::new(), 0.0f32);
        for (j, case) in cases.into_iter().enumerate() {
            // the rate, whether the song runs, its own pattern and a bounce don't go in step
            let (sr, song, run, ahead) = (RATES[j % if every { 3 } else { 2 }], j % 2 == 1, j % 3 != 0, j % 5 == 4);
            let score = score(sr, j, I::IDS.len());
            let mut play = |size| {
                // or the last one's recording, if RECORD was down, would play in this one
                s.shared.score.clear();
                if let Some(t) = &s.shared.tape { t.load(&[]) }
                s.put(&patches[case.unwrap_or(0)]);
                if let Err(k) = case {
                    let mut dice = Dice(Noise::new(1000 + k));
                    for i in (0..I::IDS.len()).filter(|i| I::IDS[*i] != "volume") { s.turn(i, dice.share()) }
                }
                if run && let Some(run) = I::RUN { s.turn(run, 1.0) }
                s.engine = I::Engine::new(sr);
                s.engine.ahead(ahead);
                s.in_blocks(sr, size, &score, song)
            };
            let usual = play(USUAL);
            for &size in if every { &SIZES[..] } else { &[37, 0] } {
                let other = play(size);
                let off = usual.iter().zip(&other).flat_map(|(a, b)| a.iter().zip(b)).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
                worst = worst.max(off);
                if off > SAME {
                    let name = case.map_or("at random", |k| patches[k].name.as_str());
                    wrong.push(format!("{name} at {sr} Hz in blocks of {size} (0: of any size): {:.0} dB", 20.0 * off.log10()));
                }
            }
        }
        if DIFFERENT.contains(&I::NAME) {
            assert!(!every || worst > SAME, "{} sounds the same in all blocks now: take it off DIFFERENT", I::NAME);
        } else {
            assert!(wrong.is_empty(), "{} sounds otherwise than in blocks of {USUAL}:\n{}", I::NAME, wrong.join("\n"));
        }
    }
    fn turn(&self, i: usize, to: f32) {
        // Safety: see `Send` for `Synth`
        self.shared.drive(i, to, unsafe { self.ptrs[i].unmodulated_normalized_value() });
    }
}
