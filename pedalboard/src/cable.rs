//! Measures what a device really takes, with a cable from an output to an input in place of the guitar: how long a click is on its way, and whether a tone comes
//! back whole. What a device says of itself can be wrong by milliseconds, and a gap of a hundredth of a second is easily missed by ear.

use crate::io::{Call, Delay, System};
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LEVEL: f32 = 0.25;
const HZ: f32 = 997.0;
/// Seconds of silence, of silence with a click every quarter of a second, and then the tone to the end.
const PARTS: [f64; 2] = [1.5, 4.5];
const EVERY: f64 = 0.25;

/// What came back on the first input, sample by sample, and what the device said.
pub struct Measured {
    pub rate: f64,
    pub frames: u32,
    pub says: Delay,
    pub late: u32,
    /// Samples from each click that was sent until it came back.
    pub clicks: Vec<u32>,
    /// When the tone broke off or jumped, in seconds from the start.
    pub breaks: Vec<f32>,
    /// Whether it came back at all, and how loud, as a share of what was sent.
    pub level: f32,
}

/// Sends the signal to the first two outputs for so many seconds. Room for what comes back is made first, so the audio thread allocates nothing.
pub fn measure(system: &dyn System, input: &str, output: &str, frames: u32, seconds: f64) -> Result<Measured, String> {
    let heard = Arc::new(Mutex::new(Vec::<f32>::with_capacity((400_000.0 * (seconds + 1.0)) as usize)));
    let rate = Arc::new(std::sync::atomic::AtomicU32::new(48000));
    let (h, r) = (heard.clone(), rate.clone());
    let mut at = 0_u64;
    let call: Call = Box::new(move |ins, outs, n| {
        let rate = r.load(std::sync::atomic::Ordering::Relaxed) as f64;
        for o in outs.iter_mut() { o.samples.fill(0.0) }
        for k in 0..n {
            let x = signal(at + k as u64, rate);
            if let Some(o) = outs.first_mut() { for c in 0..o.channels.min(2) { o.samples[k * o.channels + c] = x } }
        }
        at += n as u64;
        // nobody else has it while this runs
        let Ok(mut h) = h.try_lock() else { return };
        for k in 0..n {
            if h.len() == h.capacity() { break }
            h.push(ins.first().and_then(|s| s.samples.get(k * s.channels)).copied().unwrap_or(0.0));
        }
    });
    let mut s = system.open(input, output, frames, call)?;
    rate.store(s.rate() as u32, std::sync::atomic::Ordering::Relaxed);
    s.start()?;
    let since = Instant::now();
    while since.elapsed() < Duration::from_secs_f64(seconds) {
        if s.lost() { return Err("the device went away".into()) }
        std::thread::sleep(Duration::from_millis(20));
    }
    let (rate, frames, says, late) = (s.rate(), s.frames(), s.delay(), s.late());
    drop(s);
    let heard = heard.lock().unwrap();
    let (clicks, breaks, level) = read(&heard, rate);
    Ok(Measured { rate, frames, says, late, clicks, breaks, level })
}

fn signal(at: u64, rate: f64) -> f32 {
    let t = at as f64 / rate;
    if t < PARTS[0] { 0.0 }
    else if t < PARTS[1] { if at % (EVERY * rate) as u64 == 0 { 2.0 * LEVEL } else { 0.0 } }
    else { LEVEL * ((at as f64 * HZ as f64 / rate).fract() as f32 * TAU).sin() }
}

fn read(heard: &[f32], rate: f64) -> (Vec<u32>, Vec<f32>, f32) {
    let every = (EVERY * rate) as usize;
    let first = (PARTS[0] * rate).ceil() as usize;
    let first = first.next_multiple_of(every);
    let tone = (PARTS[1] * rate) as usize;
    let clicks = (first..tone.min(heard.len()).saturating_sub(every)).step_by(every).filter_map(|from| {
        let piece = &heard[from..from + every];
        let (at, top) = piece.iter().enumerate().fold((0, 0.0_f32), |(i, m), (k, x)| if x.abs() > m { (k, x.abs()) } else { (i, m) });
        (top > 0.02).then_some(at as u32)
    }).collect();
    // a sine's next sample follows from the two before; where it doesn't, it was broken. The first second may still settle
    let from = tone + rate as usize;
    let x = heard.get(from..).unwrap_or(&[]);
    let level = x.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
    let turn = 2.0 * (TAU * HZ / rate as f32).cos();
    let (mut breaks, mut quiet) = (Vec::new(), 0);
    for (k, w) in x.windows(3).enumerate() {
        let wrong = (w[2] - turn * w[1] + w[0]).abs() > 0.02 * level.max(0.02);
        // one break is many samples
        if wrong && quiet == 0 { breaks.push(((from + k) as f64 / rate) as f32) }
        quiet = if wrong { rate as usize / 100 } else { usize::saturating_sub(quiet, 1) };
    }
    (clicks, breaks, level / LEVEL)
}

impl std::fmt::Display for Measured {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let ms = |n: u32| n as f64 / self.rate * 1000.0;
        write!(f, "{} Hz, blocks of {}; the device says {:.1} ms; ", self.rate, self.frames, ms(self.says.input + self.says.blocks + self.says.output))?;
        match (self.clicks.iter().min(), self.clicks.iter().max()) {
            (Some(a), Some(b)) => write!(f, "{} clicks took {:.1} to {:.1} ms; ", self.clicks.len(), ms(*a), ms(*b))?,
            _ => write!(f, "no click came back; ")?,
        }
        write!(f, "the tone came back at {:.0} % with {} breaks; {} blocks late", self.level * 100.0, self.breaks.len(), self.late)?;
        if !self.breaks.is_empty() { write!(f, "; breaks at")? }
        for t in self.breaks.iter().take(10) { write!(f, " {t:.2}")? }
        f.write_str(match self.breaks.len() { 0 => "", 1..=10 => " s", _ => " s and later" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_the_delay_and_sees_a_gap() {
        let rate = 48000.0;
        let sent: Vec<f32> = (0..8 * 48000).map(|k| signal(k, rate)).collect();
        let late = |by: usize| -> Vec<f32> { (0..sent.len()).map(|k| if k < by { 0.0 } else { 0.5 * sent[k - by] }).collect() };
        let (clicks, breaks, level) = read(&late(700), rate);
        assert!(clicks.len() > 8 && clicks.iter().all(|c| *c == 700), "{clicks:?}");
        assert!(breaks.is_empty() && (level - 0.5).abs() < 0.01, "{breaks:?}, {level}");
        let mut gap = late(700);
        gap[330_000..330_100].fill(0.0);
        let (_, breaks, _) = read(&gap, rate);
        assert!(breaks.len() == 1 && (breaks[0] - 6.875).abs() < 0.01, "{breaks:?}");
        let (none, _, level) = read(&vec![0.0; sent.len()], rate);
        assert!(none.is_empty() && level == 0.0);
    }
}
