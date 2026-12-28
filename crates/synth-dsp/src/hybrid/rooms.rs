//! Thirty-two rooms, repeats and gates: two channels in, and only the room out.
use super::Line;
use crate::Noise;

/// What each is called, and what it is made of.
pub const ROOMS: [(&str, Room); 32] = [
    ("Small Hall", Room::hall(0.72, 1.5, 6500.0, 0.012)),
    ("Medium Hall", Room::hall(0.9, 2.2, 6000.0, 0.020)),
    ("Large Hall", Room::hall(1.12, 3.2, 5500.0, 0.030)),
    ("Chapel", Room::hall(1.0, 4.0, 4200.0, 0.024)),
    ("Box", Room::hall(0.2, 0.35, 5000.0, 0.001)),
    ("Small Metal Room", Room::hall(0.26, 1.1, 12000.0, 0.002)),
    ("Small Room", Room::hall(0.34, 0.55, 6500.0, 0.004)),
    ("Medium Room", Room::hall(0.45, 0.8, 6500.0, 0.007)),
    ("Medium Large Room", Room::hall(0.56, 1.05, 6000.0, 0.010)),
    ("Large Room", Room::hall(0.68, 1.35, 6000.0, 0.014)),
    ("Single Delay 102", Room::Repeats { s: [0.102, 0.102], back: 0.0, cross: false }),
    ("Cross Delay 180", Room::Repeats { s: [0.180, 0.180], back: 0.5, cross: true }),
    ("Cross Delay 224", Room::Repeats { s: [0.224, 0.224], back: 0.5, cross: true }),
    ("Cross Delay 148-296", Room::Repeats { s: [0.148, 0.296], back: 0.5, cross: true }),
    ("Short Gate 200", Room::Gate { s: 0.200, rises: false }),
    ("Long Gate 480", Room::Gate { s: 0.480, rises: false }),
    ("Bright Hall", Room::hall(0.95, 2.6, 13000.0, 0.018)),
    ("Large Cave", Room::hall(1.25, 6.0, 3200.0, 0.045)),
    ("Steel Pan", Room::hall(0.16, 1.6, 14000.0, 0.001)),
    ("Delay 248", Room::Repeats { s: [0.248, 0.248], back: 0.35, cross: false }),
    ("Delay 338", Room::Repeats { s: [0.338, 0.338], back: 0.35, cross: false }),
    ("Cross Delay 157", Room::Repeats { s: [0.157, 0.157], back: 0.5, cross: true }),
    ("Cross Delay 252", Room::Repeats { s: [0.252, 0.252], back: 0.5, cross: true }),
    ("Cross Delay 274-137", Room::Repeats { s: [0.274, 0.137], back: 0.5, cross: true }),
    ("Gate Reverb", Room::Gate { s: 0.300, rises: false }),
    ("Reverse Gate 360", Room::Gate { s: 0.360, rises: true }),
    ("Reverse Gate 480", Room::Gate { s: 0.480, rises: true }),
    ("Slap Back 1", Room::Repeats { s: [0.062, 0.078], back: 0.0, cross: false }),
    ("Slap Back 2", Room::Repeats { s: [0.094, 0.118], back: 0.15, cross: false }),
    ("Slap Back 3", Room::Repeats { s: [0.132, 0.132], back: 0.25, cross: true }),
    ("Twisted Space", Room::hall(0.42, 5.0, 9000.0, 0.060)),
    ("Space", Room::hall(1.3, 9.0, 7000.0, 0.040)),
];

#[derive(Clone, Copy, Debug)]
pub enum Room {
    /// How large, how long until the sound has fallen by 60 dB, the corner of its walls, and the time before the first echo.
    Hall { size: f32, decay_s: f32, walls_hz: f32, before_s: f32 },
    Repeats { s: [f32; 2], back: f32, cross: bool },
    /// Many echoes that stop all at once, and may get louder until then.
    Gate { s: f32, rises: bool },
}
impl Room {
    const fn hall(size: f32, decay_s: f32, walls_hz: f32, before_s: f32) -> Self {
        Self::Hall { size, decay_s, walls_hz, before_s }
    }
}

const N: usize = 8;
const LINES_S: [f32; N] = [0.0397, 0.0451, 0.0523, 0.0587, 0.0661, 0.0739, 0.0821, 0.0907];
const LARGEST: f32 = 1.3;
const BLURS_S: [[f32; 3]; 2] = [[0.0043, 0.0071, 0.0113], [0.0049, 0.0067, 0.0127]];
const BLUR: f32 = 0.6;
const TAPS: usize = 40;

pub struct Rooms {
    kind: usize,
    before: [Line; 2],
    blurs: [[Line; 3]; 2],
    blur_lens: [[usize; 3]; 2],
    lines: [Line; N],
    lens: [usize; N],
    left: [f32; N],
    dull: f32,
    low: [f32; N],
    level: f32,
    delays: [usize; 2],
    taps: [[(usize, f32); TAPS]; 2],
    repeats: [f32; 2],
    /// The sound of the last room goes out before the next one comes: its level, and samples left of the wait.
    fade: f32,
    next: usize,
    sr: f32,
}
impl Rooms {
    /// The longest delay any of them has.
    const LONGEST_S: f32 = 0.5;

    pub fn new(sr: f32) -> Self {
        let line = |s: f32| Line::new((s * sr) as usize + 2);
        let mut r = Self {
            kind: 0, next: 0, before: [0, 1].map(|_| line(Self::LONGEST_S)), blurs: BLURS_S.map(|b| b.map(line)),
            blur_lens: BLURS_S.map(|b| b.map(|s| (s * sr) as usize)), lines: LINES_S.map(|s| line(s * LARGEST)), lens: [1; N], left: [0.0; N],
            dull: 0.0, low: [0.0; N], level: 0.0, delays: [1; 2], taps: [[(1, 0.0); TAPS]; 2], repeats: [0.0; 2], fade: 1.0, sr,
        };
        r.enter(0);
        r
    }
    /// The one to hear from now on.
    pub fn choose(&mut self, kind: usize) {
        self.next = kind.min(ROOMS.len() - 1);
    }
    pub fn clear(&mut self) {
        self.before.iter_mut().chain(self.blurs.iter_mut().flatten()).chain(&mut self.lines).for_each(Line::clear);
        (self.low, self.repeats, self.fade) = ([0.0; N], [0.0; 2], 1.0);
        if self.kind != self.next { self.enter(self.next) }
    }
    fn enter(&mut self, kind: usize) {
        self.kind = kind;
        let sr = self.sr;
        let samples = |s: f32| ((s * sr) as usize).max(1);
        match ROOMS[kind].1 {
            Room::Hall { size, decay_s, walls_hz, before_s } => {
                self.lens = LINES_S.map(|s| samples(s * size));
                self.left = self.lens.map(|n| 10f32.powf(-3.0 * n as f32 / (sr * decay_s)));
                self.dull = (-std::f32::consts::TAU * walls_hz / sr).exp();
                self.delays = [samples(before_s); 2];
                let kept = self.left.iter().map(|g| g * g).sum::<f32>() / N as f32;
                self.level = 0.9 * ((1.0 - kept) / kept).sqrt().min(1.3);
            }
            Room::Repeats { s, .. } => self.delays = s.map(samples),
            Room::Gate { s, rises } => {
                let mut noise = Noise::new(0x1987 + kind as u32);
                for side in &mut self.taps {
                    let mut sum = 0.0;
                    for (i, t) in side.iter_mut().enumerate() {
                        let at = (i as f32 + 0.5 + 0.45 * noise.next()) / TAPS as f32;
                        let loud = if rises { 0.05 + at * at } else { 1.0 - 0.35 * at };
                        *t = (samples(at * s), if noise.next() > 0.0 { loud } else { -loud });
                        sum += loud * loud;
                    }
                    let level = 1.1 / sum.sqrt();
                    side.iter_mut().for_each(|t| t.1 *= level);
                }
            }
        }
    }

    #[inline]
    pub fn next(&mut self, x: [f32; 2]) -> [f32; 2] {
        // the old room leaves in 10 ms, and the new one starts empty
        let x = if self.kind != self.next {
            self.fade -= 1.0 / (0.01 * self.sr);
            if self.fade <= 0.0 { self.clear() }
            [0.0; 2]
        } else { x };
        let y = match ROOMS[self.kind].1 {
            Room::Hall { .. } => {
                let mut y = [0.0; 2];
                for i in 0..2 {
                    self.before[i].push(x[i]);
                    y[i] = self.before[i].read(self.delays[i]);
                    for (line, len) in self.blurs[i].iter_mut().zip(self.blur_lens[i]) {
                        let was = line.read(len);
                        let into = y[i] - BLUR * was;
                        line.push(into);
                        y[i] = was + BLUR * into;
                    }
                }
                let mut out = [0.0; N];
                for i in 0..N {
                    self.low[i] += (self.lines[i].read(self.lens[i]) - self.low[i]) * (1.0 - self.dull);
                    out[i] = self.low[i] * self.left[i];
                }
                let mean = out.iter().sum::<f32>() * (2.0 / N as f32);
                for i in 0..N { self.lines[i].push(y[i % 2] + out[i] - mean) }
                let side = |s: usize| (out[s] - out[2 + s] + out[4 + s] - out[6 + s] + 0.5 * (out[1 - s] + out[3 - s])) * self.level + 0.18 * y[s];
                [side(0), side(1)]
            }
            Room::Repeats { back, cross, .. } => {
                let out = [0, 1].map(|i| self.before[i].read(self.delays[i]));
                for (i, x) in x.into_iter().enumerate() {
                    // a little duller each time
                    self.repeats[i] += (out[if cross { 1 - i } else { i }] - self.repeats[i]) * 0.6;
                    // a cross delay starts on the left
                    let into = if cross { if i == 0 { x } else { 0.0 } } else { x };
                    self.before[i].push(into + self.repeats[i] * back);
                }
                out
            }
            Room::Gate { .. } => {
                let mut y = [0.0; 2];
                for i in 0..2 {
                    self.before[i].push(x[i]);
                    y[i] = self.taps[i].iter().map(|(at, g)| g * self.before[i].read(*at)).sum();
                    for (line, len) in self.blurs[i].iter_mut().zip(self.blur_lens[i]).take(2) {
                        let was = line.read(len);
                        let into = y[i] - BLUR * was;
                        line.push(into);
                        y[i] = was + BLUR * into;
                    }
                }
                y
            }
        };
        y.map(|y| y * self.fade)
    }
    /// How long the present one can ring on, in seconds, until it is 90 dB down.
    pub fn tail_s(&self) -> f32 {
        match ROOMS[self.next].1 {
            Room::Hall { decay_s, before_s, .. } => 1.5 * decay_s + before_s,
            Room::Repeats { s, back, .. } => 0.01 + s[0].max(s[1]) * if back > 0.0 { 1.0 + 15.0 / -back.log2() } else { 1.0 },
            Room::Gate { s, .. } => s + 0.2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 32000.0;
    fn answer(kind: usize, seconds: f32) -> Vec<[f32; 2]> {
        let mut r = Rooms::new(SR);
        r.choose(kind);
        r.clear();
        // a click with as much power as a sample of 1
        (0..(seconds * SR) as usize).map(|i| r.next(if i == 0 { [1.0; 2] } else { [0.0; 2] })).collect()
    }
    fn power(y: &[[f32; 2]]) -> f32 {
        y.iter().flatten().map(|x| x * x).sum::<f32>()
    }

    #[test]
    fn every_room_answers_and_dies_away_within_its_tail() {
        for (kind, (name, _)) in ROOMS.iter().enumerate() {
            let mut r = Rooms::new(SR);
            r.choose(kind);
            let tail = r.tail_s();
            let y = answer(kind, tail + 0.1);
            let whole = power(&y);
            assert!((0.05..6.0).contains(&whole), "{name}: {whole}");
            assert!(power(&y[(tail * SR) as usize..]) < 1e-7 * whole, "{name} rings longer than {tail} s: {}", power(&y[(tail * SR) as usize..]) / whole);
        }
    }

    #[test]
    fn halls_ring_as_long_as_they_say() {
        for kind in [0, 2, 9] {
            let Room::Hall { decay_s, .. } = ROOMS[kind].1 else { unreachable!() };
            let y = answer(kind, decay_s * 1.2);
            let at = |t: f32| 10.0 * power(&y[(t * SR) as usize..((t + 0.1) * SR) as usize]).log10();
            let fall = (at(0.2 * decay_s) - at(0.8 * decay_s)) / 0.6;
            // the walls take the treble sooner
            assert!((58.0..100.0).contains(&fall), "{}: {fall} dB in its decay time", ROOMS[kind].0);
        }
    }

    #[test]
    fn repeats_come_when_they_should_and_a_cross_delay_changes_sides() {
        let first = |y: &[[f32; 2]], side: usize| y.iter().position(|s| s[side].abs() > 0.05).unwrap() as f32 / SR;
        let y = answer(10, 0.5);
        assert!((first(&y, 0) - 0.102).abs() < 1e-3 && (first(&y, 1) - 0.102).abs() < 1e-3);
        let y = answer(13, 1.0);
        assert!((first(&y, 0) - 0.148).abs() < 1e-3 && (first(&y, 1) - 0.444).abs() < 2e-3, "{} {}", first(&y, 0), first(&y, 1));
    }

    #[test]
    fn a_gate_shuts_and_a_reversed_one_swells() {
        let y = answer(25, 0.8);
        let part = |a: f32, b: f32| power(&y[(a * SR) as usize..(b * SR) as usize]);
        assert!(part(0.24, 0.36) > 5.0 * part(0.0, 0.12));
        assert!(part(0.5, 0.8) < 1e-3 * part(0.0, 0.5));
    }

    #[test]
    fn changing_rooms_makes_no_jump() {
        let mut r = Rooms::new(SR);
        let mut last = 0.0;
        let mut worst = 0.0f32;
        for i in 0..64000 {
            if i % 4000 == 0 { r.choose(i / 4000 * 2) }
            let y = r.next([super::super::turn((200.0 * i as f32 / SR).fract()); 2])[0];
            worst = worst.max((y - last).abs());
            last = y;
        }
        assert!(worst < 0.5, "{worst}");
    }
}
