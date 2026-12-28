//! An effect as a plug-in of its own, for any track: an `Effect` names one from `synth_dsp::fx` and describes its parameters
//! and panel; `Outboard<E>` is the plug-in. It takes mono or stereo, and has no MIDI, presets or control socket.

use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::num::NonZeroU32;
use std::sync::Arc;
use synth_dsp::fx::{Info, MAX_KNOBS, Slot};
use synth_panel::{Editor as PanelEditor, Library, Panel};

pub trait Effect: 'static {
    const NAME: &'static str;
    const CLAP_ID: &'static str;
    const DESCRIPTION: &'static str;
    /// The parameters' ids in the order `Params` declares them; `params!` makes both this and the numbering.
    const IDS: &'static [&'static str];
    const INFO: &'static Info;
    /// How long it goes on after its input ends; the host is told, for bounces and freezing.
    const TAIL_S: f32;
    type Params: Params + Default;
    fn panel() -> Panel;
    /// Whether it is on, from `read(parameter number)`, which gives plain values; fills in the values of `INFO`'s knobs.
    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool;
}

/// Exports an effect as a plug-in, if the crate's `plugin` feature is on.
#[macro_export]
macro_rules! export_effect {
    ($effect:ident) => {
        #[cfg(feature = "plugin")]
        use $crate::outboard::Outboard;
        #[cfg(feature = "plugin")]
        nih_export_clap!(Outboard<$effect>);
        #[cfg(feature = "plugin")]
        clap_wrapper::export_auv2!();
    };
}

#[derive(Params)]
struct Saved<P: Params> {
    #[persist = "window"]
    size: Arc<EguiState>,
    #[nested]
    inner: P,
}
impl<P: Params + Default> Saved<P> {
    fn new((w, h): (u32, u32)) -> Self {
        Self { size: EguiState::from_size(w, h), inner: P::default() }
    }
}

pub struct Outboard<E: Effect> {
    params: Arc<Saved<E::Params>>,
    ptrs: Vec<ParamPtr>,
    slot: Slot,
    /// One channel comes in and two go out.
    widen: bool,
    tail: u32,
}

// Safety: the `ParamPtr`s point into `params`, which this struct keeps alive.
unsafe impl<E: Effect> Send for Outboard<E> {}

impl<E: Effect> Default for Outboard<E> {
    fn default() -> Self {
        let params = Arc::new(Saved::new(E::panel().size));
        let map = params.param_map();
        assert!(map.iter().map(|m| m.0.as_str()).eq(E::IDS.iter().copied()), "IDS and Params differ in order");
        Self { ptrs: map.into_iter().map(|m| m.1).collect(), params, slot: Slot::new(E::INFO, 48000.0), widen: false, tail: 0 }
    }
}

impl<E: Effect> Outboard<E> {
    fn run(&mut self, left: &mut [f32], right: &mut [f32]) {
        let mut knobs = [0.0; MAX_KNOBS];
        let knobs = &mut knobs[..E::INFO.knobs.len()];
        // Safety: see `Send` above
        let on = E::settings(&|i| unsafe { self.ptrs[i].preview_plain(self.ptrs[i].modulated_normalized_value()) }, knobs);
        self.slot.process(on, knobs, left, right);
    }

    /// For each effect's tests: the panel shows every parameter once, and the defaults are in the knobs' ranges.
    pub fn check_panel() {
        let s = Self::default();
        let mut on_panel: Vec<usize> = E::panel().rows.iter().flatten().flat_map(|s| &s.controls).map(|c| c.index).collect();
        on_panel.sort();
        assert_eq!(on_panel, (0..E::IDS.len()).collect::<Vec<_>>(), "every parameter is on the panel once");
        let mut knobs = vec![f32::NAN; E::INFO.knobs.len()];
        E::settings(&|i| unsafe { s.ptrs[i].preview_plain(s.ptrs[i].default_normalized_value()) }, &mut knobs);
        for (v, k) in knobs.iter().zip(E::INFO.knobs) { assert!((k.min..=k.max).contains(v), "{}: {v}", k.name) }
    }
}

const fn layout(inputs: u32, outputs: u32) -> AudioIOLayout {
    AudioIOLayout { main_input_channels: NonZeroU32::new(inputs), main_output_channels: NonZeroU32::new(outputs), ..AudioIOLayout::const_default() }
}

impl<E: Effect> Plugin for Outboard<E> {
    const NAME: &'static str = E::NAME;
    const VENDOR: &'static str = "Dpvy";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[layout(2, 2), layout(1, 2), layout(1, 1)];
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        synth_panel::create(PanelEditor {
            panel: E::panel(),
            pedals: Vec::new(),
            library: Arc::new(Library::new(Vec::new(), None, Arc::default())),
            params: self.params.clone(),
            size: self.params.size.clone(),
            bindings: Arc::default(),
            preset: Arc::default(),
            surface: Arc::default(),
        })
    }

    fn initialize(&mut self, io: &AudioIOLayout, config: &BufferConfig, _: &mut impl InitContext<Self>) -> bool {
        self.slot = Slot::new(E::INFO, config.sample_rate);
        self.tail = (E::TAIL_S * config.sample_rate).ceil() as u32;
        self.widen = io.main_input_channels != io.main_output_channels;
        true
    }

    fn filter_state(state: &mut PluginState) {
        let size = E::panel().size;
        crate::tidy(state, &Saved::<E::Params>::new(size), &[size]);
    }

    fn reset(&mut self) {
        self.slot.clear();
    }

    fn process(&mut self, buffer: &mut Buffer, _: &mut AuxiliaryBuffers, _: &mut impl ProcessContext<Self>) -> ProcessStatus {
        match buffer.as_slice() {
            [l, r, ..] => {
                if self.widen { r.copy_from_slice(l) }
                self.run(l, r);
            }
            [m] => for m in m.chunks_mut(crate::BLOCK) {
                let mut r = [0.0; crate::BLOCK];
                let r = &mut r[..m.len()];
                r.copy_from_slice(m);
                self.run(m, r);
                m.iter_mut().zip(r).for_each(|(l, r)| *l = 0.5 * (*l + *r));
            },
            [] => {}
        }
        ProcessStatus::Tail(self.tail)
    }
}

impl<E: Effect> ClapPlugin for Outboard<E> {
    const CLAP_ID: &'static str = E::CLAP_ID;
    const CLAP_DESCRIPTION: Option<&'static str> = Some(E::DESCRIPTION);
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono];
}
