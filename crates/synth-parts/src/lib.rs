//! The parts of the synths here, by kind: any filter can take the place of any other, and so on. The blocks themselves are in
//! `synth-dsp` and know no synth; this crate knows which synth each came from and how that synth sets it.
//!
//! A part's number is its place in its list (`lists.rs`). Patches save the number, so lists only ever grow at the end.
//! Making a part allocates; running, clearing and changing it doesn't.

pub mod filter;
mod lists;
mod modulation;
mod osc;
mod out;
mod ring;
mod slot;

pub use filter::{Filter, HighHalf, HighPassPart, Side};
pub use lists::{AMPS, CHORUSES, ENVELOPES, FILTERS, HIGH_PASSES, LFOS, OSCILLATORS, RING_MODS, SAMPLERS};
pub use modulation::{Envelope, EnvelopeSet, Lfo, LfoHas, LfoWave, Sample, Sampler, SamplerHas, Source};
pub use osc::{Clock, Key, Note, Oscillator, OscillatorHas, Sound, Wave};
pub use out::{Amplifier, Chorus};
pub use ring::{RingMod, RingSet};
pub use slot::{Blend, EnvelopeSlot, Slot};

/// One line of a list.
pub struct Info<T: ?Sized, Has = ()> {
    /// Never changes.
    pub id: &'static str,
    /// The synth it is from; empty for a slot that is off.
    pub from: &'static str,
    /// What a panel has to know: which of the slot's controls it has.
    pub has: Has,
    pub make: fn(&Make) -> Box<T>,
}

/// What a part may need to know when it is made.
pub struct Make {
    /// Of the host. What says "run it oversampled" runs at twice this.
    pub sample_rate: f32,
    /// The number of the voice it is for, 0 up; 0 for a part that all voices share.
    pub voice: usize,
}

pub trait Part: Send {
    /// Forgets all sound, before it takes over.
    fn clear(&mut self) {}
    /// As a new one that was made for the same place, without taking memory.
    fn renew(&mut self, _: &Make) {
        self.clear();
    }
}

/// `wanted` if the part has it, or the nearest it has. `others`: from the nearest on.
fn nearest<W: Copy + PartialEq>(has: &[W], wanted: W, others: &[W]) -> W {
    if has.contains(&wanted) { wanted } else { others.iter().copied().find(|w| has.contains(w)).unwrap_or(has[0]) }
}

#[cfg(test)]
mod tests;
