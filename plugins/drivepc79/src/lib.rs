//! Drive-Pc79: a distortion pedal, based on the ProCo Rat. The sound is `synth_dsp::fx::rat`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, rat};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section, Wiring};
use synth_plugin::{settings::*, outboard::Effect};

mod circuit;

synth_plugin::settings! {
    struct Controls {
        distortion: f32 = percent("Distortion", rat::INFO.knobs[0].default),
        filter: f32 = percent("Filter", rat::INFO.knobs[1].default),
        volume: f32 = percent("Volume", rat::INFO.knobs[2].default),
        on: bool = button("On", true),
    }
}

struct DrivePc79;

impl Effect for DrivePc79 {
    const NAME: &'static str = "Drive-Pc79";
    const CLAP_ID: &'static str = "dev.dpvy.drivepc79";
    const DESCRIPTION: &'static str = "Distortion pedal, based on the ProCo Rat";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &rat::INFO;
    const TAIL_S: f32 = rat::TAIL_S;
    const WIRING: Option<&'static Wiring> = Some(&circuit::WIRING);
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Drive-Pc79",
            tagline: "Distortion",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x1c, 0x1c, 0x1e), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(168.0, 100.0, c(Ix::distortion, "DISTORTION", Kind::Knob))
                    .place(280.0, 100.0, c(Ix::filter, "FILTER", Kind::Knob))
                    .place(392.0, 100.0, c(Ix::volume, "VOLUME", Kind::Knob))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.distortion, c.filter, c.volume]);
        c.on
    }
}

synth_plugin::export_effect!(DrivePc79);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<DrivePc79>::check_panel();
}

/// The circuit's thread asks the parameters where the knobs are. A window that is open for longer than they are there keeps the circuit, and then nobody asks.
#[cfg(test)]
#[test]
fn the_circuit_can_outlive_its_plug_in() {
    use synth_dsp::breadboard::Change;
    let plug = synth_plugin::outboard::Outboard::<DrivePc79>::default();
    let window = plug.circuit().unwrap();
    let _player = window.bench.start::<2>(&rat::turns(&[0.5; 3]), 192e3, Some(rat::WRITTEN));
    window.bench.change("D1", Change::Out, true);
    // the thread asks seven times a second
    let wait = || std::thread::sleep(std::time::Duration::from_millis(500));
    wait();
    assert!(window.bench.follows());
    drop(plug);
    assert!(!window.bench.follows());
    wait();
}

#[cfg(test)]
#[test]
fn a_project_keeps_the_circuit_and_an_old_one_has_the_original() {
    use std::collections::BTreeMap;
    type Plug = synth_plugin::outboard::Outboard<DrivePc79>;
    let params = Plug::default().params();
    let kept = || params.serialize_fields().get("circuit").cloned();
    assert_eq!(kept(), None, "the original says nothing, so a project is as it was before circuits could be changed");
    let text = "\"breadboard 1\\nR5 out\\nD1 = red-LED\\nX1 + capacitor 47n clipped ground\\n\"".to_string();
    let mut state = PluginState { version: String::new(), params: BTreeMap::new(), fields: [("circuit".to_string(), text.clone())].into() };
    <Plug as Plugin>::filter_state(&mut state);
    params.deserialize_fields(&state.fields);
    assert_eq!(kept(), Some(text));
    params.deserialize_fields(&BTreeMap::from([("circuit".to_string(), "no text".to_string())]));
    assert_eq!(kept(), None, "a damaged one");
    params.deserialize_fields(&state.fields);
    params.deserialize_fields(&BTreeMap::new());
    assert_eq!(kept(), None, "one from before");
}
