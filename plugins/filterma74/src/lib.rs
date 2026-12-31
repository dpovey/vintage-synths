//! Filter-Ma74: a filter that moves by itself, with how hard you play or by chance at each beat of a clock, based on the Maestro FSH-1. The sound is
//! `synth_dsp::fx::hold`; here its clock can also follow the song.

use nih_plug::prelude::*;
use synth_dsp::fx::{MAX_KNOBS, Slot, hold};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, FRAMED, Kind, Panel, Section};
use synth_plugin::{settings::*, outboard::Unit};
use synth_surface::Shared;

const LEVEL: &synth_dsp::fx::Knob = &hold::INFO.knobs[5];
/// What the clock may follow, and how many beats of the song that is; the first is its own speed.
const NAMES: &[&str] = &["Off", "1/1", "1/2", "1/4", "1/4T", "1/8", "1/8T", "1/16"];
const BEATS: [f64; NAMES.len()] = [0.0, 4.0, 2.0, 1.0, 2.0 / 3.0, 0.5, 1.0 / 3.0, 0.25];
const MODES: &[&str] = &["Filter", "Sample/Hold"];

synth_plugin::settings! {
    struct Controls {
        range: f32 = percent("Filter Range", hold::INFO.knobs[0].default),
        speed: f32 = percent("S/H Speed", hold::INFO.knobs[1].default),
        mode: usize = pick("Mode", 0, MODES),
        on: bool = button("On", true),
        sync: usize = pick("Song Sync", 0, NAMES),
        noise: f32 = percent("S/H Spread", hold::INFO.knobs[3].default),
        offset: f32 = percent("S/H Middle", hold::INFO.knobs[4].default),
        level: f32 = FloatParam::new("Level", LEVEL.default, FloatRange::Linear { min: LEVEL.min, max: LEVEL.max })
            .with_unit(" dB").with_value_to_string(formatters::v2s_f32_rounded(1)).into(),
    }
}

struct FilterMa74;

impl Unit for FilterMa74 {
    const NAME: &'static str = "Filter-Ma74";
    const CLAP_ID: &'static str = "dev.dpvy.filterma74";
    const DESCRIPTION: &'static str = "Filter that moves with the playing or by chance, based on the Maestro FSH-1";
    const IDS: &'static [&'static str] = IDS;
    type Params = SynthParams;
    type Sound = Sound;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Filter-Ma74",
            tagline: "Filter  Sample/Hold",
            size: (680, 590),
            style: FRAMED,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0xd9, 0x8a, 0x1f), vec![]).at(80.0, 24.0, 520.0, 420.0)
                    .place(487.0, 112.0, c(Ix::range, "FILTER RANGE", Kind::Knob))
                    .place(487.0, 222.0, c(Ix::mode, "MODE", Kind::Slide(&[("FILTER", 0), ("S/H", 1)])))
                    .place(487.0, 318.0, c(Ix::speed, "S/H SPEED", Kind::Knob))
                    .place(253.0, 258.0, c(Ix::on, "ON", Kind::Button)),
                Section::new("OURS, AND THE TWO TRIMMERS INSIDE", Color32::GRAY, vec![]).at(80.0, 468.0, 520.0, 110.0)
                    .place(145.0, 520.0, c(Ix::sync, "SONG SYNC", Kind::Rotary(NAMES)))
                    .place(275.0, 520.0, c(Ix::noise, "S/H SPREAD", Kind::Tuning))
                    .place(405.0, 520.0, c(Ix::offset, "S/H MIDDLE", Kind::Tuning))
                    .place(535.0, 520.0, c(Ix::level, "LEVEL", Kind::Tuning)),
            ]],
        }
    }

    fn make(sample_rate: f32) -> Sound {
        Sound { slot: Slot::new(&hold::INFO, sample_rate), sample_rate, free: 0.0 }
    }
    fn clear(s: &mut Sound) {
        s.slot.clear();
        s.free = 0.0;
    }
    fn run(s: &mut Sound, read: &dyn Fn(usize) -> f32, song: &Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        let beats = BEATS[c.sync];
        let (mut beat_s, mut place) = (0.0, 0.0);
        if beats > 0.0 && song.tempo > 0.0 {
            // while the song stands still, its tempo goes on by itself
            let at = if song.playing { song.beat } else { s.free };
            (beat_s, place) = (beats * 60.0 / song.tempo, (at / beats).rem_euclid(1.0));
            s.free = at + left.len() as f64 / s.sample_rate as f64 * song.tempo / 60.0;
        }
        let mut knobs = [0.0; MAX_KNOBS];
        knobs[..hold::INFO.knobs.len()].copy_from_slice(&[c.range, c.speed, c.mode as f32, c.noise, c.offset, c.level, beat_s as f32, place as f32]);
        s.slot.process(c.on, &knobs, left, right);
    }
    fn tail_s(_: &Sound) -> Option<f32> {
        Some(hold::TAIL_S)
    }
}

struct Sound {
    slot: Slot,
    sample_rate: f32,
    /// Where the beat has got to that the clock follows, for when the song stops.
    free: f64,
}

synth_plugin::export_effect!(FilterMa74);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FilterMa74>::check_panel();
}
