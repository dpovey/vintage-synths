//! Sample-F83, an eight-voice sampler plug-in based on the Fairlight CMI Series IIx: the glue between host, panel and engine. notes/samplef83.md has the design.

mod face;
mod page_r;
mod settings;
mod voice;

#[cfg(feature = "plugin")]
use nih_plug::prelude::*;
use settings::{GLOBALS, Global, IDS, OF, Of, SETS, Settings, all, of};
use synth_panel::Panel;
use synth_plugin::{Instrument, Sequencer};
use voice::{Patch, Voices};

struct SampleF83;

impl Instrument for SampleF83 {
    const NAME: &'static str = "Sample-F83";
    const CLAP_ID: &'static str = "dev.dpvy.sample83";
    const DESCRIPTION: &'static str = "Eight-voice 8-bit sampler, based on the Fairlight CMI";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        of(0, Of::level), of(1, Of::level), of(2, Of::level), of(3, Of::level), of(4, Of::level), of(5, Of::level), of(6, Of::level), of(7, Of::level), all(Global::volume),
    ];
    const RUN: Option<usize> = Some(all(Global::run));
    const KNOBS: &'static [usize] = &[
        all(Global::filter), of(0, Of::filter), of(0, Of::attack), of(0, Of::damping), of(0, Of::loop_start), of(0, Of::loop_length), of(0, Of::start), all(Global::speed),
    ];
    const SEQUENCER: Sequencer = Sequencer::Composer;
    const SOUNDS: &'static [&'static str] = &["VOICE AH", "BOWED", "ORCH STAB", "PAN PIPE", "SLAP BASS", "KICK", "GATED SNARE", "HAT"];
    /// The pitch of the whole belongs to the place it is used in.
    const KEPT: &'static [usize] = &[all(Global::tune)];
    type Params = Settings;
    type Engine = Voices;
    fn panel() -> Panel { face::panel() }
    fn looped(slot: usize, looped: Option<(usize, usize)>) -> Vec<(usize, f32)> {
        let (at, len) = looped.unwrap_or((0, synth_samples::SEGMENTS));
        [(Of::looped, looped.is_some() as u8 as f32), (Of::loop_start, at as f32 + 1.0), (Of::loop_length, len as f32), (Of::start, 1.0)].map(|(i, v)| (of(slot, i), v)).to_vec()
    }
    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut p = Patch { of: [[0.0; OF]; SETS], all: [0.0; GLOBALS] };
        for (i, v) in p.of.iter_mut().flatten().chain(&mut p.all).enumerate() { *v = read(i) }
        p
    }
}

synth_plugin::export!(SampleF83);

#[cfg(test)]
mod tests;
