//! An effect as a plug-in of its own, for any track: an `Effect` names one from `synth_dsp::fx` and describes its parameters
//! and panel; `Outboard<E>` is the plug-in. It takes mono or stereo, and has no presets or control socket, and no MIDI but
//! a foot pedal's, if it has a `PEDAL`. What needs more than that, such as the song's position, is a `Unit`.

use nih_plug::params::persist::PersistentField;
use nih_plug::prelude::*;
use nih_plug_egui::{EguiState, egui};
use crate::{Wrapper, clap_plugin};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::collections::BTreeMap;
use synth_dsp::door;
use synth_dsp::fx::{Info, MAX_KNOBS, Slot};
use synth_dsp::tape::Song;
use synth_panel::{Circuit, Editor as PanelEditor, Library, Panel, Wiring};
use synth_surface::{Shared, Surface};

pub trait Effect: 'static {
    const NAME: &'static str;
    const CLAP_ID: &'static str;
    const DESCRIPTION: &'static str;
    /// The parameters' ids in the order `Params` declares them; `settings!` makes both this and the numbering.
    const IDS: &'static [&'static str];
    /// The ids of the parameters that came after a release, in the order they came: an Audio Unit lists them last.
    const ADDED: &'static [&'static str] = &[];
    const INFO: &'static Info;
    /// How long it goes on after its input ends; the host is told, for bounces and freezing. An effect whose `tail_s` depends on its knobs says so itself, and the
    /// host is told each time that changes.
    const TAIL_S: f32;
    /// The parameter that a foot pedal moves over MIDI: controller 4 (foot) or 11 (expression), on any channel.
    const PEDAL: Option<usize> = None;
    /// Its circuit, if the player may change it.
    const WIRING: Option<&'static Wiring> = None;
    type Params: Params + Default;
    fn panel() -> Panel;
    /// Whether it is on, from `read(parameter number)`, which gives plain values; fills in the values of `INFO`'s knobs.
    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool;
}

/// Anything that changes a sound. Every `Effect` is one.
pub trait Unit: 'static {
    const NAME: &'static str;
    const CLAP_ID: &'static str;
    const DESCRIPTION: &'static str;
    const IDS: &'static [&'static str];
    const ADDED: &'static [&'static str] = &[];
    /// Keep the sound's memory when the host starts it again at the same sample rate, and only `clear` it.
    const KEEPS: bool = false;
    /// As an `Effect`'s.
    const PEDAL: Option<usize> = None;
    /// As an `Effect`'s.
    const WIRING: Option<&'static Wiring> = None;
    type Params: Params + Default;
    type Sound: Send + 'static;
    fn panel() -> Panel;
    fn make(sample_rate: f32) -> Self::Sound;
    /// The same with a circuit that may change, for one that has a `WIRING`. `read` as for `run`.
    fn wired(_: &Circuit, sample_rate: f32, _read: &dyn Fn(usize) -> f32) -> Self::Sound {
        Self::make(sample_rate)
    }
    /// As the `WIRING`'s `turns`.
    fn turns(_read: &dyn Fn(usize) -> f32) -> Vec<f64> {
        vec![]
    }
    /// For a new start. On the audio thread.
    fn clear(sound: &mut Self::Sound);
    /// `read` gives a parameter's plain value; `song` is where the host's song is at the first sample.
    fn run(sound: &mut Self::Sound, read: &dyn Fn(usize) -> f32, song: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]);
    /// How many seconds it goes on after its input ends, as far as it knows now; none if that has no end.
    fn tail_s(sound: &Self::Sound) -> Option<f32>;
    /// For tests, with the parameters' defaults.
    fn check(_read: &dyn Fn(usize) -> f32) {}
}

impl<E: Effect> Unit for E {
    const NAME: &'static str = <E as Effect>::NAME;
    const CLAP_ID: &'static str = <E as Effect>::CLAP_ID;
    const DESCRIPTION: &'static str = <E as Effect>::DESCRIPTION;
    const IDS: &'static [&'static str] = <E as Effect>::IDS;
    const ADDED: &'static [&'static str] = <E as Effect>::ADDED;
    const PEDAL: Option<usize> = <E as Effect>::PEDAL;
    const WIRING: Option<&'static Wiring> = <E as Effect>::WIRING;
    type Params = <E as Effect>::Params;
    type Sound = Slot;
    fn panel() -> Panel {
        <E as Effect>::panel()
    }
    fn make(sample_rate: f32) -> Slot {
        Slot::new(E::INFO, sample_rate)
    }
    fn wired(c: &Circuit, sample_rate: f32, read: &dyn Fn(usize) -> f32) -> Slot {
        let mut knobs = vec![0.0; E::INFO.knobs.len()];
        E::settings(read, &mut knobs);
        Slot::with(E::INFO, (c.wiring.live)(&c.bench, sample_rate, &knobs), sample_rate)
    }
    fn turns(read: &dyn Fn(usize) -> f32) -> Vec<f64> {
        let mut knobs = vec![0.0; E::INFO.knobs.len()];
        E::settings(read, &mut knobs);
        <E as Effect>::WIRING.map_or(vec![], |w| (w.turns)(&knobs))
    }
    fn clear(slot: &mut Slot) {
        slot.clear();
    }
    fn run(slot: &mut Slot, read: &dyn Fn(usize) -> f32, _: &Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
        let mut knobs = [0.0; MAX_KNOBS];
        let knobs = &mut knobs[..E::INFO.knobs.len()];
        let on = E::settings(read, knobs);
        slot.process(on, knobs, left, right);
    }
    fn tail_s(slot: &Slot) -> Option<f32> {
        Some(slot.tail_s().unwrap_or(E::TAIL_S))
    }
    fn check(read: &dyn Fn(usize) -> f32) {
        let mut knobs = vec![f32::NAN; E::INFO.knobs.len()];
        E::settings(read, &mut knobs);
        for (v, k) in knobs.iter().zip(E::INFO.knobs) { assert!((k.min..=k.max).contains(v), "{}: {v}", k.name) }
    }
}

/// An effect for a program that hosts it and draws its panel itself, in whatever it draws with, as a pedalboard does.
#[derive(Clone, Copy)]
pub struct Fitted {
    pub linked: crate::Linked,
    /// Its panel. Main thread, after its `init` and before it plays; drop it before the plug-in is destroyed.
    ///
    /// # Safety
    /// The plug-in is one that `linked` made.
    pub face: unsafe fn(plugin: *const clap_plugin) -> Box<dyn Drawn>,
    /// The pedal or the unit itself, and the size of the whole panel, at its usual scale.
    pub shape: fn() -> (egui::Rect, egui::Vec2),
}

impl Fitted {
    pub const fn new<U: Unit>() -> Self {
        unsafe fn face<U: Unit>(plugin: *const clap_plugin) -> Box<dyn Drawn> {
            // Safety: `create` made it from such an `Arc`, and points to it
            let wrapper = unsafe {
                let it = (*plugin).plugin_data as *const Wrapper<Outboard<U>>;
                Arc::increment_strong_count(it);
                Arc::from_raw(it)
            };
            let (editor, params) = wrapper.with_plugin(|p| (p.panel_editor(), p.params.clone()));
            Box::new(Face::<U> { canvas: synth_panel::Canvas::new(editor), params, host: wrapper.gui_context() })
        }
        fn shape<U: Unit>() -> (egui::Rect, egui::Vec2) {
            let p = U::panel();
            (p.body(), egui::vec2(p.size.0 as f32, p.size.1 as f32))
        }
        Self { linked: crate::Linked::effect::<U>(), face: face::<U>, shape: shape::<U> }
    }
}

/// An effect's panel without a window of its own.
pub trait Drawn {
    /// Once, before the first `show`, on a context that nothing else is drawn with.
    fn dress(&self, ctx: &egui::Context);
    /// Inside a pass of egui's. `Canvas::show` says when it draws nothing.
    fn show(&self, ctx: &egui::Context);
    /// The mouse has hold of a control.
    fn held(&self, ctx: &egui::Context) -> bool;
    /// A parameter's plain value, by its id; none if it hasn't got that one.
    fn get(&self, id: &str) -> Option<f32>;
    /// As if a control had been moved there: it takes effect when the plug-in next plays, or is asked to flush.
    fn set(&self, id: &str, plain: f32);
}

struct Face<U: Unit> {
    canvas: synth_panel::Canvas<Saved<U::Params>>,
    params: Arc<Saved<U::Params>>,
    host: Arc<dyn GuiContext>,
}

impl<U: Unit> Face<U> {
    fn find(&self, id: &str) -> Option<ParamPtr> {
        self.params.param_map().into_iter().find(|p| p.0 == id).map(|p| p.1)
    }
}

impl<U: Unit> Drawn for Face<U> {
    fn dress(&self, ctx: &egui::Context) {
        synth_panel::Canvas::<Saved<U::Params>>::dress(ctx);
    }
    fn show(&self, ctx: &egui::Context) {
        self.canvas.show(ctx, &ParamSetter::new(&*self.host));
    }
    fn held(&self, ctx: &egui::Context) -> bool {
        self.canvas.held(ctx)
    }
    fn get(&self, id: &str) -> Option<f32> {
        // Safety: it points into `params`
        self.find(id).map(|p| unsafe { p.unmodulated_plain_value() })
    }
    fn set(&self, id: &str, plain: f32) {
        let Some(p) = self.find(id) else { return };
        // Safety: as above
        unsafe {
            self.host.raw_begin_set_parameter(p);
            self.host.raw_set_parameter_normalized(p, p.preview_normalized(plain));
            self.host.raw_end_set_parameter(p);
        }
    }
}

/// Exports an effect as a plug-in, if the crate's `plugin` feature is on.
#[macro_export]
macro_rules! export_effect {
    ($effect:ident) => {
        pub const EFFECT: $crate::outboard::Fitted = $crate::outboard::Fitted::new::<$effect>();
        #[cfg(feature = "plugin")]
        use $crate::outboard::Outboard;
        #[cfg(feature = "plugin")]
        ::nih_plug::nih_export_clap!(Outboard<$effect>);
        #[cfg(feature = "plugin")]
        clap_wrapper::export_auv2!();
        #[cfg(feature = "plugin")]
        clap_wrapper::export_vst3!();
    };
}

/// What a project keeps of a circuit that was changed: the changes as text. Nothing for the original, so a project without any is as it was before circuits could be changed.
struct Kept(Option<Arc<Circuit>>);
/// A window may hold the circuit for longer than the parameters are there. They go after this: `Saved` has them last.
impl Drop for Kept {
    fn drop(&mut self) {
        if let Some(c) = &self.0 { c.bench.follow(None) }
    }
}
/// Where the circuit's thread asks for the knobs.
struct Knobs(Vec<ParamPtr>);
// Safety: a parameter can be read from any thread, and `Kept` sees to it that they are there
unsafe impl Send for Knobs {}
impl Knobs {
    fn read(&self, i: usize) -> f32 {
        unsafe { self.0[i].preview_plain(self.0[i].modulated_normalized_value()) }
    }
}
const KEPT: &str = "circuit";
// Safety: it has no parameters
unsafe impl Params for Kept {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        vec![]
    }
    fn serialize_fields(&self) -> BTreeMap<String, String> {
        let text = self.0.iter().map(|c| c.bench.text()).filter(|t| !t.is_empty());
        text.filter_map(|t| Some((KEPT.into(), serde_json::to_string(&t).ok()?))).collect()
    }
    fn deserialize_fields(&self, all: &BTreeMap<String, String>) {
        // a project that says nothing has the original. A damaged one is read as it is: what can't be made out of it is told
        let text = all.get(KEPT).map(|t| serde_json::from_str(t).unwrap_or_else(|_| t.clone())).unwrap_or_default();
        if let Some(c) = &self.0 { c.bench.read(&text) }
    }
}

/// The window's size. A project keeps the panel's, also while the circuit is shown, whose window is larger.
struct Window(Arc<EguiState>, Option<Arc<Circuit>>);
impl PersistentField<'_, EguiState> for Window {
    fn set(&self, new: EguiState) {
        if !self.1.as_ref().is_some_and(|c| c.waits(new.size())) { self.0.set(new) }
    }
    fn map<F, R>(&self, f: F) -> R
    where
        F: Fn(&EguiState) -> R,
    {
        let (w, h) = self.1.as_ref().map_or(self.0.size(), |c| c.panel_size(&self.0));
        f(&EguiState::from_size(w, h))
    }
}

#[derive(Params)]
struct Saved<P: Params> {
    #[persist = "window"]
    size: Window,
    /// Where a pedal over MIDI is, if no window was open to tell the host.
    #[persist = "moves"]
    moves: crate::Moves,
    #[nested]
    circuit: Kept,
    #[nested]
    inner: P,
}
impl<P: Params + Default> Saved<P> {
    fn new((w, h): (u32, u32), shared: Arc<Shared>, circuit: Option<Arc<Circuit>>) -> Self {
        Self { size: Window(EguiState::from_size(w, h), circuit.clone()), moves: crate::Moves::new(shared), circuit: Kept(circuit), inner: P::default() }
    }
}

pub struct Outboard<U: Unit> {
    params: Arc<Saved<U::Params>>,
    ptrs: Vec<ParamPtr>,
    /// There once the host has said the sample rate.
    sound: Option<U::Sound>,
    shared: Arc<Shared>,
    /// Where the host and a pedal over MIDI last had the `PEDAL`.
    surface: Surface,
    /// One channel comes in and two go out.
    widen: bool,
    sample_rate: f32,
    /// Where the song was at the start of the last block, if it played.
    song: Option<f64>,
}

// Safety: the `ParamPtr`s point into `params`, which this struct keeps alive.
unsafe impl<U: Unit> Send for Outboard<U> {}

impl<U: Unit> Default for Outboard<U> {
    fn default() -> Self {
        let shared = Arc::<Shared>::default();
        let params = Arc::new(Saved::new(U::panel().size, shared.clone(), U::WIRING.map(Circuit::new)));
        let map = params.param_map();
        assert!(map.iter().map(|m| m.0.as_str()).eq(U::IDS.iter().copied()), "IDS and Params differ in order");
        let (ids, ptrs): (Vec<_>, Vec<_>) = map.into_iter().map(|m| (m.0, m.1)).unzip();
        let _ = params.moves.all.set((ids.into(), ptrs.clone()));
        if let (Some(c), knobs) = (&params.circuit.0, Knobs(ptrs.clone())) {
            c.bench.follow(Some(Box::new(move || U::turns(&|i| knobs.read(i)))));
        }
        Self { ptrs, params, sound: None, shared, surface: Surface::default(), widen: false, sample_rate: 0.0, song: None }
    }
}

impl<U: Unit> Outboard<U> {
    fn run(&mut self, song: &Song, left: &mut [f32], right: &mut [f32]) {
        let Self { sound: Some(sound), ptrs, shared, surface, .. } = self else { return };
        // Safety: see `Send` above
        let foot = U::PEDAL.map(|i| (i, unsafe { ptrs[i].preview_plain(surface.value(shared, i, ptrs[i].modulated_normalized_value())) }));
        let read = |i: usize| match foot {
            Some((p, v)) if p == i => v,
            _ => unsafe { ptrs[i].preview_plain(ptrs[i].modulated_normalized_value()) },
        };
        for x in [&mut *left, &mut *right] { door::let_in(x) }
        U::run(sound, &read, song, shared, left, right);
        if !door::is_sound(left, right) {
            U::clear(sound);
            for x in [left, right] { x.fill(0.0) }
        }
    }

    /// A foot pedal has hold of its parameter at once, from wherever it is: unlike a knob it can't be seen, and nobody would look for the place first.
    fn event(&mut self, e: NoteEvent<()>) {
        if let (Some(i), NoteEvent::MidiCC { cc: 4 | 11, value, .. }) = (U::PEDAL, e) {
            if value.is_finite() { self.shared.drive(i, value.clamp(0.0, 1.0), unsafe { self.ptrs[i].modulated_normalized_value() }) }
        }
    }

    /// A host may say it plays without moving: then the song stands still, as for a synth (`Synth::song`).
    fn moving(&mut self, mut song: Song) -> Song {
        let at = song.playing.then_some(song.beat);
        song.playing &= at != self.song;
        self.song = at;
        song
    }

    fn later(&self, song: &mut Song, samples: usize) {
        song.beat += samples as f64 / self.sample_rate as f64 * song.tempo / 60.0;
    }

    /// The circuit that a player may change, as its window has it.
    pub fn circuit(&self) -> Option<Arc<Circuit>> {
        self.params.circuit.0.clone()
    }

    fn panel_editor(&self) -> PanelEditor<Saved<U::Params>> {
        PanelEditor {
            panel: U::panel(),
            pedals: Vec::new(),
            library: Arc::new(Library::new(Vec::new(), None, Arc::default())),
            params: self.params.clone(),
            size: self.params.size.0.clone(),
            bindings: Arc::default(),
            preset: Arc::default(),
            surface: self.shared.clone(),
            cables: Arc::new(synth_surface::cables::Board::new(&[])),
            undrawn: Default::default(),
            circuit: self.circuit(),
        }
    }

    /// For each effect's tests: the panel shows every parameter once, and the defaults are in the knobs' ranges.
    pub fn check_panel() {
        let s = Self::default();
        synth_panel::check::panel(&s.panel_editor());
        if U::WIRING.is_some() { synth_panel::check::circuit(&s.panel_editor()) }
        if std::env::var_os("LIST_PARAMETERS").is_some() { crate::list_parameters(U::NAME, &*s.params) }
        crate::released::check(U::CLAP_ID, &*s.params);
        let mut on_panel: Vec<usize> = U::panel().rows.iter().flatten().flat_map(|s| &s.controls).map(|c| c.index).collect();
        on_panel.sort();
        assert_eq!(on_panel, (0..U::IDS.len()).collect::<Vec<_>>(), "every parameter is on the panel once");
        U::check(&|i| unsafe { s.ptrs[i].preview_plain(s.ptrs[i].default_normalized_value()) });
        Self::check_stack();
        Self::check_door();
        Self::check_reset();
        Self::check_rates();
        if U::WIRING.is_some() { Self::check_circuit() }
    }

    /// A host that opens a project in this plug-in, whether it has run or not, and plays it from a new start on: what comes out of `x`, and how long it is said to go on.
    pub fn play(&mut self, project: &BTreeMap<String, String>, offline: bool, x: &[f32]) -> (Vec<f32>, Option<u32>) {
        let mut host = Quiet { transport: Transport::new(48000.0), offline };
        let config = BufferConfig { sample_rate: 48000.0, min_buffer_size: None, max_buffer_size: 256, process_mode: if offline { ProcessMode::Offline } else { ProcessMode::Realtime } };
        self.params.deserialize_fields(project);
        assert!(self.initialize(&layout(2, 2), &config, &mut host));
        Plugin::reset(self);
        let (mut l, mut r) = (x.to_vec(), x.to_vec());
        for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            let mut buffer = Buffer::default();
            // Safety: both are equally long and outlive the buffer
            unsafe { buffer.set_slices(l.len(), |s| *s = vec![l, r]) }
            self.process(&mut buffer, &mut AuxiliaryBuffers { inputs: &mut [], outputs: &mut [] }, &mut host);
        }
        (l, self.tail())
    }
    /// Made, set to one rate and another, and played live and ahead of time.
    fn check_stack() {
        crate::check::on_a_small_stack(U::NAME, || {
            let mut s = Box::new(Self::default());
            s.sound = Some(U::make(96_000.0));
            for offline in [false, true] { s.play(&BTreeMap::new(), offline, &[0.1; 300]); }
        });
    }
    /// What a project and its host have to do with a circuit that may change.
    fn check_circuit() {
        let wiring = U::WIRING.unwrap();
        let x: Vec<f32> = (0..9600).map(|i| 0.3 * (i as f32 * 0.05).sin()).collect();
        let off = |a: &[f32], b: &[f32]| a.iter().zip(b).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        let project = |text: &str| BTreeMap::from([(KEPT.to_string(), serde_json::to_string(text).unwrap())]);
        let stock = Self::default().play(&BTreeMap::new(), false, &x).0;
        for r in wiring.ready {
            let mut plug = Self::default();
            let now = plug.play(&project(r.text), false, &x).0;
            assert!(off(&now, &stock) > 1e-3, "{}: {} of a project isn't heard", U::NAME, r.name);
            let (then, c) = (plug.play(&BTreeMap::new(), true, &x).0, plug.circuit().unwrap());
            assert!(off(&then, &stock) < 1e-6, "{}: {} is still heard in the next project", U::NAME, r.name);
            assert!(c.bench.is_offline(), "{}: its circuit isn't told of a bounce", U::NAME);
            // into one that runs
            assert!(off(&plug.play(&project(r.text), false, &x).0, &now) < 1e-6 && !c.bench.is_offline(), "{}: {} in a plug-in that runs", U::NAME, r.name);
        }

        // the window is larger while it shows the circuit, and the project keeps the panel's size
        let s = Self::default();
        let kept = || s.params.serialize_fields().get("window").cloned().unwrap();
        let (panel, window) = (kept(), &s.params.size.0);
        s.circuit().unwrap().show(window, U::panel().size);
        PersistentField::<EguiState>::set(window, Arc::into_inner(EguiState::from_size(1120, 740)).unwrap());
        assert_eq!(kept(), panel, "{}: the project keeps the size of the circuit's window", U::NAME);
    }

    /// After a host's reset it is as a new one, whatever was played and however the knobs were.
    fn check_reset() {
        let s = Self::default();
        let shared = Shared::default();
        let play = |sound: &mut U::Sound, moved: bool, n: usize| {
            let read = |i: usize| unsafe {
                let (p, at) = (&s.ptrs[i], s.ptrs[i].default_normalized_value());
                // a switch might turn all of it off
                p.preview_plain(if !moved || p.step_count() == Some(1) { at } else if at < 0.5 { at + 0.5 } else { at - 0.5 })
            };
            let mut x: Vec<f32> = (0..n).map(|i| 0.3 * (i as f32 * 0.05).sin()).collect();
            let mut y = x.clone();
            for (l, r) in x.chunks_mut(100).zip(y.chunks_mut(100)) { U::run(sound, &read, &Song { playing: false, beat: 0.0, tempo: 120.0, beats_in_bar: 4.0 }, &shared, l, r) }
            [x, y].concat()
        };
        let first = play(&mut U::make(48000.0), false, 9600);
        // one whose circuit may change is the same as long as nobody does it
        let circuit = U::WIRING.map(Circuit::new);
        let wired = circuit.as_ref().map(|c| U::wired(c, 48000.0, &|i| unsafe { s.ptrs[i].preview_plain(s.ptrs[i].default_normalized_value()) }));
        for mut sound in [U::make(48000.0)].into_iter().chain(wired) {
            play(&mut sound, true, 7000);
            play(&mut sound, false, 1000);
            U::clear(&mut sound);
            let off = play(&mut sound, false, 9600).iter().zip(&first).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            assert!(off < 1e-6, "{}: after a reset it is {off:e} off a new one", U::NAME);
        }
    }

    /// Whatever another plug-in or the host sends, it goes on as if that had been silence.
    fn check_door() {
        let play = |odd: [f32; 4]| {
            let mut s = Self { sound: Some(U::make(48000.0)), sample_rate: 48000.0, ..Self::default() };
            let mut x: Vec<f32> = (0..9600).map(|i| 0.3 * (i as f32 * 0.05).sin()).collect();
            // one sample of each, and then nothing else for 40 ms
            for (i, odd) in odd.into_iter().enumerate() { x[500 + 700 * i] = odd }
            for (x, odd) in x[4000..6000].iter_mut().zip(odd.into_iter().cycle()) { *x = odd }
            let mut y = x.clone();
            for (l, r) in x.chunks_mut(100).zip(y.chunks_mut(100)) { s.run(&Song { playing: false, beat: 0.0, tempo: 120.0, beats_in_bar: 4.0 }, l, r) }
            [x, y]
        };
        assert!(play([f32::NAN, f32::INFINITY, -1e30, f32::NEG_INFINITY]) == play([0.0; 4]), "{}: a bad sample stays in it", U::NAME);
    }
}

/// A host for tests, which sends nothing.
struct Quiet {
    transport: Transport,
    offline: bool,
}
impl<U: Unit> InitContext<Outboard<U>> for Quiet {
    fn plugin_api(&self) -> PluginApi { PluginApi::Clap }
    fn execute(&self, _: ()) {}
    fn set_latency_samples(&self, _: u32) {}
    fn set_current_voice_capacity(&self, _: u32) {}
}
impl<U: Unit> ProcessContext<Outboard<U>> for Quiet {
    fn plugin_api(&self) -> PluginApi { PluginApi::Clap }
    fn execute_background(&self, _: ()) {}
    fn execute_gui(&self, _: ()) {}
    fn transport(&self) -> &Transport { &self.transport }
    fn process_mode(&self) -> ProcessMode { if self.offline { ProcessMode::Offline } else { ProcessMode::Realtime } }
    fn next_event(&mut self) -> Option<NoteEvent<()>> { None }
    fn send_event(&mut self, _: NoteEvent<()>) {}
    fn set_latency_samples(&self, _: u32) {}
    fn set_current_voice_capacity(&self, _: u32) {}
}

fn song(t: &Transport) -> Song {
    let (tempo, beat) = (t.tempo.filter(|b| b.is_finite()).unwrap_or(0.0), t.pos_beats().filter(|b| b.is_finite()));
    let bar = t.time_sig_numerator.zip(t.time_sig_denominator).filter(|(n, d)| *n > 0 && *d > 0);
    Song { playing: t.playing && beat.is_some() && tempo > 0.0, beat: beat.unwrap_or(0.0), tempo, beats_in_bar: bar.map_or(4.0, |(n, d)| 4.0 * n as f64 / d as f64) }
}

const fn layout(inputs: u32, outputs: u32) -> AudioIOLayout {
    AudioIOLayout { main_input_channels: NonZeroU32::new(inputs), main_output_channels: NonZeroU32::new(outputs), ..AudioIOLayout::const_default() }
}

impl<U: Unit> Plugin for Outboard<U> {
    const NAME: &'static str = U::NAME;
    const VENDOR: &'static str = "Dpvy";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[layout(2, 2), layout(1, 2), layout(1, 1)];
    const MIDI_INPUT: MidiConfig = if U::PEDAL.is_some() { MidiConfig::MidiCCs } else { MidiConfig::None };
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        synth_panel::create(self.panel_editor())
    }

    fn initialize(&mut self, io: &AudioIOLayout, config: &BufferConfig, _: &mut impl InitContext<Self>) -> bool {
        if !crate::RATES.contains(&config.sample_rate) { return false }
        match &mut self.sound {
            // but for a circuit that may change: a project's is heard from a new start on
            Some(sound) if U::KEEPS && U::WIRING.is_none() && self.sample_rate == config.sample_rate => U::clear(sound),
            sound => *sound = Some(match &self.params.circuit.0 {
                Some(c) => U::wired(c, config.sample_rate, &|i| unsafe { self.ptrs[i].preview_plain(self.ptrs[i].modulated_normalized_value()) }),
                None => U::make(config.sample_rate),
            }),
        }
        self.sample_rate = config.sample_rate;
        self.widen = io.main_input_channels != io.main_output_channels;
        // a little silence, so that it knows from its knobs how long it goes on before the first block
        let song = Song { playing: false, beat: 0.0, tempo: 120.0, beats_in_bar: 4.0 };
        let (mut l, mut r) = ([0.0; 64], [0.0; 64]);
        self.run(&song, &mut l, &mut r);
        if let Some(sound) = &mut self.sound { U::clear(sound) }
        true
    }

    fn filter_state(state: &mut PluginState) {
        let size = U::panel().size;
        let all = Saved::<U::Params>::new(size, Arc::default(), None);
        crate::Moves::settle(state, &all);
        crate::tidy(state, &all, &[size]);
    }

    fn reset(&mut self) {
        if let Some(sound) = &mut self.sound { U::clear(sound) }
        self.song = None;
    }

    fn process(&mut self, buffer: &mut Buffer, _: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let n = buffer.samples();
        if let Some(c) = &self.params.circuit.0 { c.bench.offline(context.process_mode() == ProcessMode::Offline) }
        let mut song = song(context.transport());
        // an empty block doesn't move it either
        if n > 0 { song = self.moving(song) }
        let mut next = context.next_event();
        let mut at = 0;
        let sides = buffer.as_slice();
        while at < n {
            while let Some(e) = next.filter(|e| e.timing() as usize <= at) {
                self.event(e);
                next = context.next_event();
            }
            let end = next.map_or(n, |e| (e.timing() as usize).min(n));
            match sides {
                [l, r, ..] => {
                    let (l, r) = (&mut l[at..end], &mut r[at..end]);
                    if self.widen { r.copy_from_slice(l) }
                    self.run(&song, l, r);
                    self.later(&mut song, end - at);
                }
                [m] => for m in m[at..end].chunks_mut(crate::BLOCK) {
                    let mut r = [0.0; crate::BLOCK];
                    let r = &mut r[..m.len()];
                    r.copy_from_slice(m);
                    self.run(&song, m, r);
                    self.later(&mut song, m.len());
                    m.iter_mut().zip(r).for_each(|(l, r)| *l = 0.5 * (*l + *r));
                },
                [] => {}
            }
            at = end;
        }
        match self.tail() {
            Some(u32::MAX) => ProcessStatus::KeepAlive,
            Some(samples) => ProcessStatus::Tail(samples),
            None => ProcessStatus::Normal,
        }
    }
}

impl<U: Unit> ClapPlugin for Outboard<U> {
    const CLAP_ID: &'static str = U::CLAP_ID;
    const CLAP_DESCRIPTION: Option<&'static str> = Some(U::DESCRIPTION);
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono];
    const ADDED_PARAMETERS: &'static [&'static str] = U::ADDED;

    fn tail(&self) -> Option<u32> {
        // a circuit that goes on by itself has no end
        if self.params.circuit.0.as_ref().is_some_and(|c| c.bench.sings()) { return Some(u32::MAX) }
        self.sound.as_ref().map(|s| U::tail_s(s).map_or(u32::MAX, |s| (s * self.sample_rate).ceil() as u32))
    }
}
