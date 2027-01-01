//! Ensemble-A74: the ensemble of String-A74 for any track, based on the one in the ARP Solina, with a knob for the mix, which the
//! original doesn't have.

use synth_dsp::{ensemble::Ensemble, fx::{Info, ensemble}};
use synth_panel::{Color32, Control, Kind, OUTBOARD, Panel, Section};
use synth_plugin::{settings::*, outboard::Effect};

synth_plugin::settings! {
    struct Controls {
        modulation: bool = button("Modulation", true),
        mix: f32 = percent("Mix", ensemble::INFO.knobs[0].default),
    }
}


struct EnsembleA74;

impl Effect for EnsembleA74 {
    const NAME: &'static str = "Ensemble-A74";
    const CLAP_ID: &'static str = "dev.dpvy.ensemble74";
    const DESCRIPTION: &'static str = "Three-line ensemble based on the one in the ARP Solina";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &ensemble::INFO;
    const TAIL_S: f32 = Ensemble::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let (red, pale) = (Color32::from_rgb(0xb4, 0x12, 0x20), Color32::from_rgb(0xc6, 0xc1, 0xa8));
        let c = |i: Ix, kind| Control { index: i as usize, label: "", kind };
        Panel {
            name: "Ensemble-A74",
            tagline: "String ensemble",
            size: (400, 208),
            style: OUTBOARD,
            rows: vec![vec![
                Section::new("MODULATION", red, vec![]).at(16.0, 46.0, 230.0, 150.0).place(131.0, 148.0, c(Ix::modulation, Kind::Set(&["OFF", "ON"]))),
                Section::new("MIX", pale, vec![]).at(247.0, 46.0, 137.0, 150.0).place(315.5, 123.0, c(Ix::mix, Kind::Knob)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs[0] = c.mix;
        c.modulation
    }
}

synth_plugin::export_effect!(EnsembleA74);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<EnsembleA74>::check_panel();
}

#[cfg(test)]
#[test]
fn it_sounds_at_every_rate() {
    for sr in synth_plugin::rates::RATES {
        let (mut e, mut noise) = ((ensemble::INFO.make)(sr), synth_dsp::Noise::new(1));
        for at in 0..(0.5 * sr) as usize / 32 + 20 {
            let mut x = [[0.0f32; 32]; 2];
            x.iter_mut().flatten().for_each(|x| *x = if at % 9 < 6 { noise.next() } else { 0.0 });
            let [l, r] = &mut x;
            e.run(&[1.0], l, r);
            assert!(x.iter().flatten().all(|x| x.abs() < 20.0), "{sr} Hz, block {at}: {x:?}");
        }
    }
}
