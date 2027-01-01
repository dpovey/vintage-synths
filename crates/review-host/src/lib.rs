//! For tests: plays a plug-in through CLAP as a host does, with sound at its input and at its side, MIDI and automation at any sample, and a song.
//! `Rig` is the host, `Take` what it plays. The checks that every plug-in gets are in `checks`.

pub mod checks;

use clap_sys::audio_buffer::clap_audio_buffer;
use clap_sys::events::*;
use clap_sys::ext::{audio_ports_config::*, params::*, state::*};
use clap_sys::fixedpoint::CLAP_BEATTIME_FACTOR;
use clap_sys::host::clap_host;
use clap_sys::plugin::clap_plugin;
use clap_sys::process::clap_process;
use clap_sys::stream::{clap_istream, clap_ostream};
use clap_sys::version::CLAP_VERSION;
use nih_plug::prelude::ClapPlugin;
use nih_plug::wrapper::clap::Wrapper;
use std::cell::Cell;
use std::ffi::{CStr, CString, c_char, c_void};
use std::ptr::{null, null_mut};
use std::sync::Arc;

thread_local!(static TAKEN: Cell<usize> = const { Cell::new(0) });
/// Counts what each thread allocates and frees; for a crate's tests to make their `#[global_allocator]`.
pub struct Counting;
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        let _ = TAKEN.try_with(|c| c.set(c.get() + 1));
        unsafe { std::alloc::System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        let _ = TAKEN.try_with(|c| c.set(c.get() + 1));
        unsafe { std::alloc::System.dealloc(p, l) }
    }
}
pub fn taken() -> usize { TAKEN.get() }

#[derive(Clone, Copy, Debug)]
pub enum What {
    Midi([u8; 3]),
    /// A parameter by its number, in the host's units.
    Set(usize, f64),
}

/// Where the song is at a sample: whether it plays, the beat, and the tempo.
pub type Song = fn(usize, f64) -> (bool, f64, f64);

#[derive(Clone)]
pub struct Take {
    /// None: the host gives no buffer.
    pub main: Option<[Vec<f32>; 2]>,
    pub side: Option<[Vec<f32>; 2]>,
    pub frames: usize,
    pub events: Vec<(usize, What)>,
    /// Lengths of the blocks, over and over.
    pub blocks: Vec<usize>,
    pub song: Option<Song>,
    /// What the host's output buffer holds before.
    pub dirt: f32,
    /// The output goes into the same memory as this input, if there is that input.
    pub same: Option<Place>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place { Main, Side }
impl Take {
    pub fn new(x: &[f32]) -> Self {
        Self { main: Some([x.to_vec(), x.to_vec()]), side: None, frames: x.len(), events: vec![], blocks: vec![256], song: None, dirt: 0.0, same: None }
    }
    pub fn silence(frames: usize) -> Self { Self::new(&vec![0.0; frames]) }
    pub fn side(mut self, x: &[f32]) -> Self { self.side = Some([x.to_vec(), x.to_vec()]); self }
    pub fn blocks(mut self, b: &[usize]) -> Self { self.blocks = b.to_vec(); self }
    pub fn midi(mut self, m: &[(usize, [u8; 3])]) -> Self { self.events.extend(m.iter().map(|(t, m)| (*t, What::Midi(*m)))); self.events.sort_by_key(|e| e.0); self }
    pub fn song(mut self, s: Song) -> Self { self.song = Some(s); self }
}

#[repr(C)]
#[derive(Clone, Copy)]
union Event { header: clap_event_header, midi: clap_event_midi, param: clap_event_param_value }

#[derive(Clone, Debug)]
pub struct Param { pub id: u32, pub name: String, pub min: f64, pub max: f64, pub default: f64, pub stepped: bool }

pub struct Rig {
    plugin: *const clap_plugin,
    host: *mut clap_host,
    pub params: Vec<Param>,
    pub rate: f64,
    active: bool,
    /// Channels in and out.
    channels: [u32; 2],
    counter: fn() -> usize,
    /// What was allocated or freed inside `process` and `reset`.
    pub took: usize,
    pub status: i32,
}

macro_rules! call { ($p:expr, $f:ident $(, $a:expr)*) => { unsafe { ((*$p).$f.expect("CLAP requires it"))($p $(, $a)*) } }; }
pub const LONGEST: usize = 4096;

impl Rig {
    pub fn new<P: ClapPlugin>(counter: fn() -> usize) -> Self {
        let host = Box::into_raw(Box::new(clap_host {
            clap_version: CLAP_VERSION, host_data: null_mut(), name: c"review".as_ptr(), vendor: c"".as_ptr(), url: c"".as_ptr(), version: c"1".as_ptr(),
            get_extension: Some(no_extension), request_restart: Some(ignore), request_process: Some(ignore), request_callback: Some(ignore),
        }));
        let plugin = unsafe { (*Arc::into_raw(Wrapper::<P>::new(host))).clap_plugin.as_ptr() } as *const clap_plugin;
        assert!(call!(plugin, init));
        let mut s = Self { plugin, host, params: vec![], rate: 0.0, active: false, channels: [2, 2], counter, took: 0, status: 0 };
        let e = s.extension::<clap_plugin_params>(CLAP_EXT_PARAMS);
        let n = unsafe { e.count.unwrap()(plugin) };
        s.params = (0..n).map(|i| unsafe {
            let mut p: clap_param_info = std::mem::zeroed();
            assert!(e.get_info.unwrap()(plugin, i, &mut p));
            Param {
                id: p.id, name: CStr::from_ptr(p.name.as_ptr()).to_str().unwrap().into(), min: p.min_value, max: p.max_value, default: p.default_value,
                stepped: p.flags & CLAP_PARAM_IS_STEPPED != 0,
            }
        }).collect();
        s
    }
    fn extension<T>(&self, id: &CStr) -> &'static T { let p = call!(self.plugin, get_extension, id.as_ptr()) as *const T; unsafe { p.as_ref() }.expect("it has this extension") }

    /// 0 stereo, 1 mono to stereo, 2 mono. Before `activate`.
    pub fn layout(&mut self, i: usize) {
        self.channels = [[2, 2], [1, 2], [1, 1]][i];
        let e = self.extension::<clap_plugin_audio_ports_config>(CLAP_EXT_AUDIO_PORTS_CONFIG);
        unsafe {
            let mut c: clap_audio_ports_config = std::mem::zeroed();
            assert!(e.get.unwrap()(self.plugin, i as u32, &mut c) && e.select.unwrap()(self.plugin, c.id));
        }
    }
    pub fn activate(&mut self, rate: f64) {
        self.deactivate();
        assert!(call!(self.plugin, activate, rate, 1, LONGEST as u32));
        (self.rate, self.active) = (rate, true);
        self.start();
        // nih-plug sets up a lock at its first call
        let was = self.took;
        self.play(&Take::silence(32));
        self.start();
        self.took = was;
    }
    pub fn deactivate(&mut self) {
        if std::mem::take(&mut self.active) { call!(self.plugin, stop_processing); call!(self.plugin, deactivate) }
    }
    pub fn start(&mut self) {
        let was = (self.counter)();
        call!(self.plugin, stop_processing);
        call!(self.plugin, start_processing);
        self.took += (self.counter)() - was;
    }
    /// The host's own reset, in the middle of playing.
    pub fn reset(&mut self) {
        let was = (self.counter)();
        call!(self.plugin, reset);
        self.took += (self.counter)() - was;
    }

    pub fn number(&self, name: &str) -> usize { self.params.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no {name}: {:?}", self.params.iter().map(|p| &p.name).collect::<Vec<_>>())) }
    /// The host's number for what a person would type.
    pub fn value(&self, name: &str, text: &str) -> What {
        let (i, e, t, mut v) = (self.number(name), self.extension::<clap_plugin_params>(CLAP_EXT_PARAMS), CString::new(text).unwrap(), 0.0);
        assert!(unsafe { e.text_to_value.unwrap()(self.plugin, self.params[i].id, t.as_ptr(), &mut v) }, "{name} doesn't take {text}");
        What::Set(i, v)
    }
    pub fn get(&self, i: usize) -> f64 {
        let mut v = 0.0;
        assert!(unsafe { self.extension::<clap_plugin_params>(CLAP_EXT_PARAMS).get_value.unwrap()(self.plugin, self.params[i].id, &mut v) });
        v
    }
    /// Sets these at once, through a flush, as a host does while nothing plays.
    pub fn set(&mut self, all: &[(&str, &str)]) {
        let list: Vec<_> = all.iter().map(|(n, t)| self.event(0, self.value(n, t))).collect();
        self.flush(&list);
    }
    pub fn set_all(&mut self, all: &[(usize, f64)]) {
        let list: Vec<_> = all.iter().map(|(i, v)| self.event(0, What::Set(*i, *v))).collect();
        self.flush(&list);
    }
    fn flush(&self, list: &[Event]) {
        let input = clap_input_events { ctx: &raw const list as *mut c_void, size: Some(size), get: Some(get) };
        let output = clap_output_events { ctx: null_mut(), try_push: Some(push) };
        unsafe { self.extension::<clap_plugin_params>(CLAP_EXT_PARAMS).flush.unwrap()(self.plugin, &input, &output) }
    }
    fn event(&self, time: u32, w: What) -> Event {
        let header = |size: usize, type_| clap_event_header { size: size as u32, time, space_id: CLAP_CORE_EVENT_SPACE_ID, type_, flags: 0 };
        match w {
            What::Midi(data) => Event { midi: clap_event_midi { header: header(size_of::<clap_event_midi>(), CLAP_EVENT_MIDI), port_index: 0, data } },
            What::Set(i, value) => Event { param: clap_event_param_value {
                header: header(size_of::<clap_event_param_value>(), CLAP_EVENT_PARAM_VALUE), param_id: self.params[i].id, cookie: null_mut(), note_id: -1, port_index: -1, channel: -1, key: -1, value,
            } },
        }
    }

    pub fn play(&mut self, t: &Take) -> [Vec<f32>; 2] {
        let mut out = [vec![t.dirt; t.frames], vec![t.dirt; t.frames]];
        // a copy, as the plug-in gets pointers it could write to
        let (mut main, mut side) = (t.main.clone(), t.side.clone());
        let same = t.same.filter(|p| match p { Place::Main => main.is_some(), Place::Side => side.is_some() });
        if let Some(x) = same.and_then(|p| match p { Place::Main => main.clone(), Place::Side => side.clone() }) { out = x }
        let events: Vec<Event> = Vec::with_capacity(t.events.len());
        let mut events = events;
        let (mut at, mut next) = (0, 0);
        for b in t.blocks.iter().cycle() {
            if at >= t.frames { break }
            let n = (*b).min(t.frames - at).min(LONGEST);
            events.clear();
            while let Some((when, w)) = t.events.get(next).filter(|e| e.0 < at + n) {
                events.push(self.event((when - at) as u32, *w));
                next += 1;
            }
            let list = &events[..];
            let input = clap_input_events { ctx: &raw const list as *mut c_void, size: Some(size), get: Some(get) };
            let output = clap_output_events { ctx: null_mut(), try_push: Some(push) };
            let mut o = out.each_mut().map(|c| unsafe { c.as_mut_ptr().add(at) });
            let mut pointers = [&mut main, &mut side].map(|x| x.as_mut().map(|x| x.each_mut().map(|c| unsafe { c.as_mut_ptr().add(at) })));
            if let Some(p) = same { pointers[p as usize] = Some(o) }
            let buffer = |p: *mut *mut f32, n: u32| clap_audio_buffer { data32: p, data64: null_mut(), channel_count: n, latency: 0, constant_mask: 0 };
            let [m, s] = pointers.each_mut().map(|p| p.as_mut().map(|p| p.as_mut_ptr()));
            let [m, s] = [m.map(|p| buffer(p, self.channels[0])), s.map(|p| buffer(p, 2))];
            let inputs = [m.unwrap_or(buffer(null_mut(), 0)), s.unwrap_or(buffer(null_mut(), 0))];
            let count = if s.is_some() { 2 } else if m.is_some() { 1 } else { 0 };
            let mut to = buffer(o.as_mut_ptr(), self.channels[1]);
            let song = t.song.map(|f| {
                let (playing, beat, tempo) = f(at, self.rate);
                let mut e: clap_event_transport = unsafe { std::mem::zeroed() };
                e.header = clap_event_header { size: size_of::<clap_event_transport>() as u32, time: 0, space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_TRANSPORT, flags: 0 };
                e.flags = CLAP_TRANSPORT_HAS_TEMPO | CLAP_TRANSPORT_HAS_BEATS_TIMELINE | CLAP_TRANSPORT_HAS_TIME_SIGNATURE | if playing { CLAP_TRANSPORT_IS_PLAYING } else { 0 };
                (e.song_pos_beats, e.tempo, e.tsig_num, e.tsig_denom) = ((beat * CLAP_BEATTIME_FACTOR as f64).round() as i64, tempo, 4, 4);
                e
            });
            let process = clap_process {
                steady_time: -1, frames_count: n as u32, transport: song.as_ref().map_or(null(), |s| s), audio_inputs: if count > 0 { inputs.as_ptr() } else { null() }, audio_outputs: &mut to,
                audio_inputs_count: count, audio_outputs_count: 1, in_events: &input, out_events: &output,
            };
            let was = (self.counter)();
            self.status = call!(self.plugin, process, &process);
            self.took += (self.counter)() - was;
            at += n;
        }
        out
    }

    pub fn save(&self) -> Vec<u8> {
        let mut all: Vec<u8> = vec![];
        let stream = clap_ostream { ctx: &raw mut all as *mut c_void, write: Some(write) };
        assert!(unsafe { self.extension::<clap_plugin_state>(CLAP_EXT_STATE).save.unwrap()(self.plugin, &stream) });
        all
    }
    pub fn load(&mut self, saved: &[u8]) -> bool {
        let mut rest = saved;
        let stream = clap_istream { ctx: &raw mut rest as *mut c_void, read: Some(read) };
        unsafe { self.extension::<clap_plugin_state>(CLAP_EXT_STATE).load.unwrap()(self.plugin, &stream) }
    }
    /// The state as JSON, changed.
    pub fn edit(&mut self, f: impl FnOnce(&mut serde_json::Value)) {
        let mut v: serde_json::Value = serde_json::from_slice(&self.save()[8..]).unwrap();
        f(&mut v);
        let t = serde_json::to_vec(&v).unwrap();
        let mut all = (t.len() as u64).to_le_bytes().to_vec();
        all.extend(t);
        assert!(self.load(&all));
    }
    /// A patch file of the library.
    pub fn patch(&mut self, file: &std::path::Path) {
        let p: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        self.edit(|v| {
            for (id, x) in p["values"].as_object().unwrap() {
                if let Some(o) = v["params"][id].as_object_mut() {
                    let kind = o.keys().next().unwrap().clone();
                    o.insert(kind.clone(), if kind == "f32" { x.clone() } else if kind == "bool" { (x.as_f64() != Some(0.0)).into() } else { (x.as_f64().unwrap().round() as i64).into() });
                }
            }
            if let Some(c) = p["cables"].as_array() {
                v["fields"]["cables"] = serde_json::to_string(&c.iter().map(|c| c.as_str().unwrap()).collect::<Vec<_>>().join(", ")).unwrap().into();
            }
        });
    }
    pub fn cables(&mut self, text: &str) { self.edit(|v| v["fields"]["cables"] = serde_json::to_string(text).unwrap().into()) }
}
impl Drop for Rig {
    fn drop(&mut self) {
        self.deactivate();
        call!(self.plugin, destroy);
        drop(unsafe { Box::from_raw(self.host) });
    }
}

unsafe extern "C" fn no_extension(_: *const clap_host, _: *const c_char) -> *const c_void { null() }
unsafe extern "C" fn ignore(_: *const clap_host) {}
unsafe extern "C" fn size(l: *const clap_input_events) -> u32 { let list = unsafe { *((*l).ctx as *const &[Event]) }; list.len() as u32 }
unsafe extern "C" fn get(l: *const clap_input_events, i: u32) -> *const clap_event_header { let list = unsafe { *((*l).ctx as *const &[Event]) }; &raw const list[i as usize] as *const clap_event_header }
unsafe extern "C" fn push(_: *const clap_output_events, _: *const clap_event_header) -> bool { true }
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
