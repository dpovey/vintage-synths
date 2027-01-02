//! A synth plays the same whatever blocks the host asks for, tested in each plug-in by what `export!` adds. A block may end anywhere, so what an engine
//! does only now and then goes by a count of its own (`synth_dsp::around::Pace`), and never by how long a run is or how many there have been.

use super::*;
use synth_dsp::Noise;

/// What hosts use and what they don't; 0: another at each.
const SIZES: [usize; 9] = [1, 7, 32, 33, 37, 64, 480, 4096, 0];
const USUAL: usize = 512;
const RATES: [f32; 3] = [48_000.0, 44_100.0, 96_000.0];
const TEMPO: f64 = 127.0;
/// -100 dB: a host's position in the song is rounded at each block.
const SAME: f32 = 1e-5;

/// What happens at a sample, wherever that is in a block.
#[derive(Clone, Copy, Debug)]
enum Do {
    On(u8, f32), Off(u8), Pedal(bool), Bend(f32), Wheel(f32), Press(f32), Set(usize, f32), AllOff,
    // the rest happens between two blocks, so it ends one. `Load`: a saved state, which makes a new engine
    Patch(usize), Tempo(f64), Jump(f64), Play(bool), Reset, Load,
}
impl Do {
    fn between(&self) -> bool { matches!(self, Do::Patch(_) | Do::Tempo(_) | Do::Jump(_) | Do::Play(_) | Do::Reset | Do::Load) }
}
type Events = Vec<(usize, Do)>;

/// How it is played.
#[derive(Clone, Copy)]
struct Host { sr: f32, size: usize, song: bool, ahead: bool }

struct Dice(Noise);
impl Dice {
    fn share(&mut self) -> f32 { 0.5 + 0.5 * self.0.next() }
    fn below(&mut self, n: usize) -> usize { ((self.share() * n as f32) as usize).min(n - 1) }
}

/// Keys one by one into a chord, the wheels and some knobs while they sound, a pause long enough to rest, and a chord again. With `patches`, one of them
/// comes too, and so does all else that a host may do.
fn score(sr: f32, k: usize, knobs: usize, patches: Option<usize>) -> (Events, usize) {
    let mut dice = Dice(Noise::new(0x5bd1_e995 + k as u32));
    for _ in 0..8 { dice.share(); }
    let mut all: Vec<(f32, Do)> = vec![
        (0.011, Do::On(48, 0.8)), (0.0531, Do::On(36, 0.6)), (0.0977, Do::On(55, 0.9)), (0.0977, Do::On(64, 0.4)), (0.171, Do::Bend(0.37)), (0.203, Do::Wheel(0.6)),
        (0.2603, Do::Press(0.5)), (0.313, Do::Pedal(true)), (0.331, Do::Off(55)), (0.3719, Do::Bend(0.0)), (0.402, Do::On(42, 0.7)),
        (0.62, Do::Off(36)), (0.62, Do::Off(42)), (0.6551, Do::Wheel(0.0)), (0.66, Do::Press(0.0)), (0.683, Do::Pedal(false)), (0.6913, Do::Off(64)), (0.7, Do::Off(48)),
        (1.807, Do::On(60, 0.7)), (1.8071, Do::On(67, 0.5)), (1.913, Do::On(38, 0.9)), (2.1, Do::Off(60)),
    ];
    for t in [0.1291, 0.2317, 0.4411, 0.5003, 0.5501, 1.2007, 2.007] { all.push((t, Do::Set(dice.below(knobs), dice.share()))) }
    if let Some(n) = patches {
        all.extend([
            (0.2441, Do::AllOff), (0.2719, Do::On(50, 0.8)), (0.3523, Do::Tempo(93.0)), (0.4517, Do::Play(k.is_multiple_of(2))), (0.5209, Do::Play(true)), (0.5701, Do::Jump(6.9)), (0.8011, Do::Off(50)),
            (0.8503, Do::On(45, 0.7)), (0.9007, Do::Patch(dice.below(n))), (0.9311, Do::On(57, 0.6)), (1.0103, Do::AllOff), (1.0501, Do::Tempo(141.0)), (1.9501, Do::Load), (1.9803, Do::On(52, 0.8)),
            (2.0511, Do::Reset), (2.0809, Do::On(47, 0.8)), (2.1607, Do::AllOff), (2.1901, Do::On(59, 0.5)),
        ]);
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    (all.into_iter().map(|(t, e)| ((t * sr) as usize, e)).collect(), (2.3 * sr) as usize)
}

impl<I: Instrument> Synth<I> {
    /// As the wrapper does it: stretches of `BLOCK` at most, from the start of the host's block or the last event. Main and parts, one after the other.
    fn in_blocks(&mut self, host: Host, (events, end): &(Events, usize)) -> Vec<Vec<f32>> {
        let Host { sr, size, song: mut plays, ahead } = host;
        let library = self.library.clone();
        let (mut dice, mut heard) = (Dice(Noise::new(77)), Dice(Noise::new(5)));
        let mut out = vec![Vec::new(); 2 + I::OUTPUTS.len()];
        let mut events = events.iter().peekable();
        // the song was at this beat at that sample
        let (mut tempo, mut origin) = (TEMPO, (0.0, 0));
        let mut start = 0;
        while start < *end {
            while let Some((_, e)) = events.next_if(|e| e.0 <= start && e.1.between()) {
                let beat = origin.0 + if plays { (start - origin.1) as f64 * tempo / 60.0 / sr as f64 } else { 0.0 };
                origin = (beat, start);
                match *e {
                    Do::Patch(i) => self.put(&library.all()[i]),
                    Do::Tempo(t) => tempo = t,
                    Do::Jump(to) => origin.0 = to,
                    Do::Play(on) => plays = on,
                    Do::Reset => self.renew(),
                    _ => {
                        self.engine = I::Engine::new(sr);
                        self.engine.ahead(ahead);
                    }
                }
            }
            let n = if size == 0 { 1 + dice.below(1500) } else { size }.min(end - start);
            let n = events.clone().find(|e| e.1.between()).map_or(n, |e| n.min((e.0 - start).max(1)));
            let per_sample = tempo / 60.0 / sr as f64;
            let beat = origin.0 + if plays { (start - origin.1) as f64 * per_sample } else { 0.0 };
            let transport = |at: usize| Transport { tempo, beat: plays.then_some(beat + at as f64 * per_sample) };
            let mut patch = self.patch();
            self.connect(&transport(0));
            let mut at = 0;
            while at < n {
                self.engine.transport(&transport(at));
                while let Some((_, e)) = events.next_if(|e| e.0 <= start + at && !e.1.between()) {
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
                        Do::AllOff => self.engine.all_off(),
                        _ => {}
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
        let mut wrong = Vec::new();
        for (j, case) in cases.into_iter().enumerate() {
            // the rate, whether the song runs, its own pattern, a bounce and what else happens don't go in step
            let (sr, song, run, ahead) = (RATES[j % if every { 3 } else { 2 }], j % 2 == 1, j / 3 % 3 != 1, j % 5 == 4);
            let score = score(sr, j, I::IDS.len(), (j % 4 != 0).then_some(patches.len()));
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
                s.in_blocks(Host { sr, size, song, ahead }, &score)
            };
            let usual = play(USUAL);
            // half of the sizes for each
            let some: Vec<usize> = if every { SIZES.into_iter().skip(j / 2 % 2).step_by(2).collect() } else { vec![[37, 33, 7][j % 3], 0] };
            for size in some {
                let other = play(size);
                let off = usual.iter().zip(&other).flat_map(|(a, b)| a.iter().zip(b)).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
                if off > SAME {
                    let name = case.map_or("at random", |k| patches[k].name.as_str());
                    wrong.push(format!("{name} at {sr} Hz in blocks of {size} (0: of any size): {:.0} dB", 20.0 * off.log10()));
                }
            }
        }
        assert!(wrong.is_empty(), "{} sounds otherwise than in blocks of {USUAL}:\n{}", I::NAME, wrong.join("\n"));
    }
    fn turn(&self, i: usize, to: f32) {
        // Safety: see `Send` for `Synth`
        self.shared.drive(i, to, unsafe { self.ptrs[i].unmodulated_normalized_value() });
    }
}
