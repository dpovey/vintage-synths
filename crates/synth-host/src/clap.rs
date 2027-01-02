//! Runs one linked synth through its CLAP interface, as a DAW would: the smallest host that gives it audio, MIDI, a
//! panel and saved settings, or an effect, which also gets sound to change. CLAP is the only public way to set nih-plug's parameters, so nothing here reaches past it.

use crate::embed::Panel;
use clap_sys::audio_buffer::clap_audio_buffer;
use clap_sys::events::*;
use clap_sys::ext::{audio_ports::*, gui::*, latency::*, params::*, state::*, thread_check::*};
use clap_sys::host::clap_host;
use clap_sys::plugin::clap_plugin;
use clap_sys::process::clap_process;
use clap_sys::stream::{clap_istream, clap_ostream};
use clap_sys::version::CLAP_VERSION;
use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::*};
use synth_plugin::Linked;

/// The longest run asked of a synth at once, and the most MIDI messages it gets for one.
pub const MAX_FRAMES: usize = 1024;
pub const MAX_EVENTS: usize = 256;

thread_local! {
    /// Set where synths are made, which is the thread CLAP calls the main one.
    static MAIN: Cell<bool> = const { Cell::new(false) };
}

/// What the synth's callbacks reach through `host_data`.
struct Host {
    raw: clap_host,
    /// The synth asked for `on_main_thread`.
    call: AtomicBool,
    /// Main thread only: where the panel is, while it is open.
    panel: RefCell<Option<Panel>>,
}

pub struct Synth {
    pub(crate) plugin: *const clap_plugin,
    /// Ours to free; the plug-in and `Face` point to it too.
    host: *mut Host,
    rate: Option<f64>,
    events: Box<Events>,
    /// It has an input: an effect.
    hears: bool,
    /// For `flush`, which may not look for it.
    params: *const clap_plugin_params,
}

// Safety: the callbacks made on the audio thread touch only atomics. The app moves a synth between threads, never shares it;
// the main thread meanwhile holds a `Face`, whose calls CLAP allows while the audio thread processes.
unsafe impl Send for Synth {}
// Safety: everything that acts on a synth needs it to itself (`&mut`).
unsafe impl Sync for Synth {}

/// The part of a synth that stays on the main thread while the audio thread plays it.
pub struct Face {
    plugin: *const clap_plugin,
    host: *const Host,
}

struct Events {
    list: [clap_event_midi; MAX_EVENTS],
    len: usize,
}

macro_rules! call {
    ($p:expr, $f:ident $(, $a:expr)*) => { unsafe { ((*$p).$f.expect("CLAP requires it"))($p $(, $a)*) } };
}
#[cfg(feature = "trials")]
pub(crate) use call;

impl Synth {
    /// Main thread.
    pub fn new(linked: &Linked) -> Self {
        MAIN.set(true);
        let host = Box::into_raw(Box::new(Host {
            raw: clap_host {
                clap_version: CLAP_VERSION, host_data: null_mut(), name: c"Vintage Synths".as_ptr(), vendor: c"Dpvy".as_ptr(),
                url: c"".as_ptr(), version: c"1".as_ptr(), get_extension: Some(get_extension),
                request_restart: Some(ignore), request_process: Some(ignore), request_callback: Some(request_callback),
            },
            call: AtomicBool::new(false),
            panel: RefCell::new(None),
        }));
        // Safety: `host` is freed after the plug-in, see `drop`
        let plugin = unsafe {
            (*host).raw.host_data = host as *mut c_void;
            (linked.create)(&raw const (*host).raw)
        };
        assert!(call!(plugin, init), "{} did not start", linked.name);
        let empty = clap_event_midi {
            header: clap_event_header {
                size: size_of::<clap_event_midi>() as u32, time: 0, space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_MIDI, flags: CLAP_EVENT_IS_LIVE,
            },
            port_index: 0,
            data: [0; 3],
        };
        let mut s = Self { plugin, host, rate: None, events: Box::new(Events { list: [empty; MAX_EVENTS], len: 0 }), hears: false, params: null() };
        let face = s.face();
        // Safety: the plug-in is there
        s.hears = unsafe { face.extension::<clap_plugin_audio_ports>(CLAP_EXT_AUDIO_PORTS).count.expect("CLAP requires it")(plugin, true) > 0 };
        s.params = face.extension::<clap_plugin_params>(CLAP_EXT_PARAMS);
        s
    }

    /// For a program that draws the panel itself: `synth_plugin::outboard::Fitted`.
    pub fn plugin(&self) -> *const clap_plugin {
        self.plugin
    }

    /// Use only while this `Synth` exists, wherever it is.
    pub fn face(&self) -> Face {
        Face { plugin: self.plugin, host: self.host }
    }

    /// Main thread, while no other thread has the synth: ready to play at this rate.
    pub fn activate(&mut self, rate: f64) {
        if self.rate == Some(rate) { return }
        self.deactivate();
        assert!(call!(self.plugin, activate, rate, 1, MAX_FRAMES as u32), "the synth refused {rate} Hz");
        self.rate = Some(rate);
        // nih-plug sets up a lock the first time it runs, which takes memory: here rather than on the audio thread
        self.start();
        self.process(&[], &mut [0.0; 32], &mut [0.0; 32]);
        self.stop();
    }

    /// Whether it has an input: an effect, or a vocoder.
    pub fn hears(&self) -> bool {
        self.hears
    }

    /// What `activate` was last given.
    pub fn rate(&self) -> Option<f64> {
        self.rate
    }

    /// Main thread, after `stop`.
    pub fn deactivate(&mut self) {
        if self.rate.take().is_some() { call!(self.plugin, deactivate) }
    }

    /// Audio thread, as are the next two, or whichever has the synth to itself.
    pub fn start(&mut self) {
        call!(self.plugin, start_processing);
    }

    pub fn stop(&mut self) {
        call!(self.plugin, stop_processing);
    }

    /// Gives it what was set at its panel while it doesn't play. `process` does so too.
    pub fn flush(&mut self) {
        let output = clap_output_events { ctx: null_mut(), try_push: Some(events_ignore) };
        // Safety: `params` is the plug-in's, which lives as long as this
        unsafe { (*self.params).flush.expect("CLAP requires it")(self.plugin, null(), &output) };
    }

    /// Plays these MIDI messages and fills both channels, which are of one length. An effect changes the sound that is in them.
    pub fn process(&mut self, midi: &[[u8; 3]], left: &mut [f32], right: &mut [f32]) {
        debug_assert!(left.len() == right.len() && left.len() <= MAX_FRAMES && midi.len() <= MAX_EVENTS);
        self.events.len = midi.len();
        self.events.list.iter_mut().zip(midi).for_each(|(e, m)| e.data = *m);
        let input = clap_input_events { ctx: &raw mut *self.events as *mut c_void, size: Some(events_len), get: Some(events_get) };
        let output = clap_output_events { ctx: null_mut(), try_push: Some(events_ignore) };
        let mut channels = [left.as_mut_ptr(), right.as_mut_ptr()];
        let mut buffer = || clap_audio_buffer { data32: channels.as_mut_ptr(), data64: null_mut(), channel_count: 2, latency: 0, constant_mask: 0 };
        let (into, mut out) = (buffer(), buffer());
        call!(self.plugin, process, &clap_process {
            steady_time: -1, frames_count: left.len() as u32, transport: null(), audio_inputs: if self.hears { &into } else { null() }, audio_outputs: &mut out,
            audio_inputs_count: self.hears as u32, audio_outputs_count: 1, in_events: &input, out_events: &output,
        });
    }
}

impl Drop for Synth {
    /// Main thread.
    fn drop(&mut self) {
        self.face().close();
        self.deactivate();
        call!(self.plugin, destroy);
        drop(unsafe { Box::from_raw(self.host) });
    }
}

/// Main thread, all of it.
impl Face {
    fn host(&self) -> &Host {
        unsafe { &*self.host }
    }

    pub(crate) fn extension<T>(&self, id: &CStr) -> &T {
        let p = call!(self.plugin, get_extension, id.as_ptr()) as *const T;
        unsafe { p.as_ref() }.expect("every synth here has it")
    }

    /// What the synth has asked to be done on this thread.
    pub fn tick(&self) {
        if self.host().call.swap(false, AcqRel) { call!(self.plugin, on_main_thread) }
    }

    /// Everything the synth wants kept: settings, bindings, preset, window size.
    pub fn save(&self) -> Vec<u8> {
        let mut all: Vec<u8> = Vec::new();
        let stream = clap_ostream { ctx: &raw mut all as *mut c_void, write: Some(write) };
        let ok = unsafe { self.extension::<clap_plugin_state>(CLAP_EXT_STATE).save.expect("CLAP requires it")(self.plugin, &stream) };
        if ok { all } else { Vec::new() }
    }

    /// False if the synth can't read it; it then stays as it is.
    pub fn load(&self, saved: &[u8]) -> bool {
        let mut rest = saved;
        let stream = clap_istream { ctx: &raw mut rest as *mut c_void, read: Some(read) };
        unsafe { self.extension::<clap_plugin_state>(CLAP_EXT_STATE).load.expect("CLAP requires it")(self.plugin, &stream) }
    }

    pub fn latency(&self) -> u32 {
        unsafe { self.extension::<clap_plugin_latency>(CLAP_EXT_LATENCY).get.expect("CLAP requires it")(self.plugin) }
    }

    /// The size its panel has or wants: in points, but in pixels on Windows once a panel has been open.
    pub fn size(&self) -> (u32, u32) {
        let (mut w, mut h) = (0, 0);
        unsafe { self.extension::<clap_plugin_gui>(CLAP_EXT_GUI).get_size.expect("CLAP requires it")(self.plugin, &mut w, &mut h) };
        (w, h)
    }

    /// Shows the synth's own panel in this place.
    pub fn open(&self, panel: Panel) -> bool {
        let gui = self.extension::<clap_plugin_gui>(CLAP_EXT_GUI);
        if Panel::IN_PIXELS {
            let scale = |k| unsafe { gui.set_scale.expect("CLAP requires it")(self.plugin, k) };
            scale(1.0);
            scale(panel.scale(self.size()));
        }
        let (w, h) = self.size();
        panel.resize(w, h);
        let window = clap_window { api: Panel::API.as_ptr(), specific: clap_window_handle { ptr: panel.view() } };
        let ok = unsafe {
            gui.create.expect("CLAP requires it")(self.plugin, window.api, false) && gui.set_parent.expect("CLAP requires it")(self.plugin, &window)
        };
        if ok { *self.host().panel.borrow_mut() = Some(panel) }
        ok
    }

    pub fn with_panel<T>(&self, f: impl FnOnce(&Panel) -> T) -> Option<T> {
        self.host().panel.borrow().as_ref().map(f)
    }

    pub fn close(&self) {
        if self.host().panel.borrow().is_some() {
            unsafe { self.extension::<clap_plugin_gui>(CLAP_EXT_GUI).destroy.expect("CLAP requires it")(self.plugin) };
            self.host().panel.borrow_mut().take();
        }
    }
}

// --- what the synth calls

unsafe fn host_of<'a>(h: *const clap_host) -> &'a Host {
    unsafe { &*((*h).host_data as *const Host) }
}
unsafe extern "C" fn ignore(_: *const clap_host) {}
unsafe extern "C" fn request_callback(h: *const clap_host) {
    unsafe { host_of(h) }.call.store(true, Release);
}
unsafe extern "C" fn is_main(_: *const clap_host) -> bool {
    MAIN.get()
}
unsafe extern "C" fn is_audio(_: *const clap_host) -> bool {
    !MAIN.get()
}
unsafe extern "C" fn rescan(_: *const clap_host, _flags: clap_param_rescan_flags) {
    #[cfg(feature = "trials")]
    crate::trials::RESCANS.with_borrow_mut(|r| r.push(_flags));
}
unsafe extern "C" fn clear(_: *const clap_host, _: u32, _: clap_param_clear_flags) {}
unsafe extern "C" fn request_resize(h: *const clap_host, w: u32, height: u32) -> bool {
    unsafe { host_of(h) }.panel.borrow().as_ref().is_some_and(|p| p.resize(w, height))
}
unsafe extern "C" fn yes(_: *const clap_host) -> bool {
    true
}
unsafe extern "C" fn closed(_: *const clap_host, _: bool) {}

unsafe extern "C" fn get_extension(_: *const clap_host, id: *const c_char) -> *const c_void {
    static GUI: clap_host_gui = clap_host_gui {
        resize_hints_changed: Some(ignore), request_resize: Some(request_resize), request_show: Some(yes), request_hide: Some(yes), closed: Some(closed),
    };
    static LATENCY: clap_host_latency = clap_host_latency { changed: Some(ignore) };
    // a flush needs no answer: the audio thread, or its silent stand-in, always runs
    static PARAMS: clap_host_params = clap_host_params { rescan: Some(rescan), clear: Some(clear), request_flush: Some(ignore) };
    static THREADS: clap_host_thread_check = clap_host_thread_check { is_main_thread: Some(is_main), is_audio_thread: Some(is_audio) };
    let id = unsafe { CStr::from_ptr(id) };
    if id == CLAP_EXT_GUI { return &raw const GUI as *const c_void }
    if id == CLAP_EXT_LATENCY { return &raw const LATENCY as *const c_void }
    if id == CLAP_EXT_PARAMS { return &raw const PARAMS as *const c_void }
    if id == CLAP_EXT_THREAD_CHECK { return &raw const THREADS as *const c_void }
    null()
}

unsafe extern "C" fn events_len(l: *const clap_input_events) -> u32 {
    unsafe { (*((*l).ctx as *const Events)).len as u32 }
}
unsafe extern "C" fn events_get(l: *const clap_input_events, i: u32) -> *const clap_event_header {
    unsafe { &raw const (*((*l).ctx as *const Events)).list[i as usize] as *const clap_event_header }
}
pub(crate) unsafe extern "C" fn events_ignore(_: *const clap_output_events, _: *const clap_event_header) -> bool {
    true
}
unsafe extern "C" fn write(s: *const clap_ostream, data: *const c_void, n: u64) -> i64 {
    unsafe { (*((*s).ctx as *mut Vec<u8>)).extend_from_slice(std::slice::from_raw_parts(data as *const u8, n as usize)) };
    n as i64
}
unsafe extern "C" fn read(s: *const clap_istream, to: *mut c_void, n: u64) -> i64 {
    unsafe {
        let rest = &mut *((*s).ctx as *mut &[u8]);
        let n = rest.len().min(n as usize);
        std::ptr::copy_nonoverlapping(rest.as_ptr(), to as *mut u8, n);
        *rest = &rest[n..];
        n as i64
    }
}
