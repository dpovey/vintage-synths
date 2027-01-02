//! What stands between the chain and a stream of `synth_io`: the call that fills a block.

use crate::chain::{Chain, INPUTS, Link};
use atomic_refcell::AtomicRefCell;
use std::sync::Arc;
use std::sync::atomic::Ordering::*;
use std::time::Instant;
use synth_host::clap::MAX_FRAMES;
pub use synth_io::*;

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
