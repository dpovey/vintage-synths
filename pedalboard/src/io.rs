//! What stands between the player and a sound system: the devices there are, one stream with input and output together, and the call that fills it. Core Audio is
//! behind it on a Mac (`mac.rs`), WASAPI on Windows (`windows.rs`) or an interface's ASIO driver (`asio.rs`), and a made-up system in the tests (`made_up.rs`).

use crate::chain::{Chain, INPUTS, Link};
use atomic_refcell::AtomicRefCell;
use std::sync::Arc;
use std::sync::atomic::Ordering::*;
use std::time::Instant;
use synth_host::clap::MAX_FRAMES;

/// Something to plug into, or out of, or both.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    /// Stays the same over restarts.
    pub id: String,
    pub name: String,
    /// The thing with a plug that it belongs to. On Windows an interface's input and its output are two devices of one unit; on a Mac each device is its own.
    pub unit: String,
    /// A name for each channel, empty where the device gives none.
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    /// The computer's own microphone or loudspeakers.
    pub built_in: bool,
    /// It goes with no other device: its driver gives both ways at once (ASIO).
    pub whole: bool,
    /// Its channels are a guess until it has been opened.
    pub unread: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Allowed {
    Yes,
    No,
    /// Nobody has been asked.
    Unasked,
}

/// Samples from the string to the speaker, by what adds them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Delay {
    /// What the device or its driver says of itself.
    pub input: u32,
    pub output: u32,
    /// Both blocks.
    pub blocks: u32,
}

/// Channels of one stream, one sample of each in turn.
pub struct Strip<'a> {
    pub samples: &'a [f32],
    pub channels: usize,
}
pub struct StripMut<'a> {
    pub samples: &'a mut [f32],
    pub channels: usize,
}

/// The audio thread's call: the inputs, the outputs to fill, and how many samples each has.
pub type Call = Box<dyn FnMut(&[Strip], &mut [StripMut], usize) + Send>;

/// A stream. Dropping it ends it; its call is not running any more after that.
pub trait Stream {
    fn rate(&self) -> f64;
    fn frames(&self) -> u32;
    fn delay(&self) -> Delay;
    /// Blocks that came too late, since the start.
    fn late(&self) -> u32;
    fn start(&mut self) -> Result<(), String>;
    /// It has ended by itself, or no longer is what it was: unplugged, or at another rate.
    fn lost(&self) -> bool;
    /// Whether the driver has a window with settings of its own.
    fn has_panel(&self) -> bool {
        false
    }
    fn show_panel(&self) {}
}

pub trait System {
    fn devices(&self) -> Vec<Device>;
    /// Whether a device may have come or gone since this was last asked.
    fn changed(&self) -> bool;
    fn allowed(&self) -> Allowed;
    /// Shows the system's question, if it was never answered.
    fn ask(&self);
    /// Opens the page of the system's settings where a refusal is taken back.
    fn show_setting(&self) {}
    /// These two may be one device. The block is as near to `frames` as they allow.
    fn open(&self, input: &str, output: &str, frames: u32, call: Call) -> Result<Box<dyn Stream>, String>;
}

/// What a call needs: the chain, and room for the guitar and for what comes out.
pub struct Player {
    pub chain: Chain,
    guitar: [f32; MAX_FRAMES],
    out: [[f32; MAX_FRAMES]; 2],
}

impl Default for Player {
    fn default() -> Self {
        Self { chain: Chain::default(), guitar: [0.0; MAX_FRAMES], out: [[0.0; MAX_FRAMES]; 2] }
    }
}

/// The call for this player.
pub fn call(player: Arc<AtomicRefCell<Player>>, link: Arc<Link>) -> Call {
    Box::new(move |ins, outs, frames| {
        let since = Instant::now();
        link.calls.fetch_add(1, Relaxed);
        for o in outs.iter_mut() { o.samples.fill(0.0) }
        // main has it for a moment as a stream opens or closes
        let Ok(mut p) = player.try_borrow_mut() else { return };
        turn(&mut p, &link, ins, outs, frames);
        link.load.raise(since.elapsed().as_secs_f32() * p.chain.rate() as f32 / frames.max(1) as f32);
    })
}

/// The channel with this number over all strips, as (strip, place in it).
fn find(channels: impl Iterator<Item = usize>, number: u32) -> Option<(usize, usize)> {
    let mut left = number as usize;
    for (i, c) in channels.enumerate() {
        if left < c { return Some((i, left)) }
        left -= c;
    }
    None
}

fn turn(p: &mut Player, link: &Link, ins: &[Strip], outs: &mut [StripMut], frames: usize) {
    let mut first = 0;
    for s in ins {
        for c in 0..s.channels {
            let Some(level) = link.inputs.get(first + c) else { break };
            level.raise(s.samples.iter().skip(c).step_by(s.channels).fold(0.0, |m, x| if x.abs() > m { x.abs() } else { m }));
        }
        first = (first + s.channels).min(INPUTS);
    }
    for at in (0..frames).step_by(MAX_FRAMES) {
        let n = (frames - at).min(MAX_FRAMES);
        let [input, left, right] = p.chain.route(link);
        let guitar = find(ins.iter().map(|s| s.channels), input);
        let to = [left, right].map(|c| find(outs.iter().map(|s| s.channels), c));
        let half = if to[0] == to[1] { 0.5 } else { 1.0 }; // both on one channel
        match guitar {
            Some((i, c)) => {
                let s = &ins[i];
                for (k, g) in p.guitar[..n].iter_mut().enumerate() { *g = s.samples.get((at + k) * s.channels + c).copied().unwrap_or(0.0) }
            }
            None => p.guitar[..n].fill(0.0),
        }
        let [l, r] = &mut p.out;
        p.chain.render(link, &p.guitar[..n], [&mut l[..n], &mut r[..n]]);
        for (side, to) in p.out.iter().zip(to) {
            let Some((i, c)) = to else { continue };
            let s = &mut outs[i];
            for (k, x) in side[..n].iter().enumerate() { if let Some(o) = s.samples.get_mut((at + k) * s.channels + c) { *o += half * x } }
        }
    }
}
