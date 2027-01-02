//! WASAPI behind `io::System`. Windows gives an interface's input and output as two devices with a stream each, so one thread serves both: it takes what the input
//! has, and when the output wants a block it calls the board with as much of the input, kept in step by `follow.rs`. Nothing waits for another thread.
//!
//! Windows mixes the sound of all programs in blocks of its own, 10 ms with most drivers. A player who asks for shorter ones gets the device alone ("exclusive"),
//! if the driver allows that; with longer ones, or a driver that mixes in short blocks, other programs play on.

use crate::follow::{Follower, Mixer};
use crate::io::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::*};
use std::sync::{Arc, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Devices::FunctionDiscovery::{PKEY_Device_ContainerId, PKEY_Device_FriendlyName};
use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, HANDLE, PROPERTYKEY, WAIT_FAILED, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::KernelStreaming::{KSDATAFORMAT_SUBTYPE_PCM, WAVE_FORMAT_EXTENSIBLE};
use windows::Win32::Media::Multimedia::{KSDATAFORMAT_SUBTYPE_IEEE_FLOAT, WAVE_FORMAT_IEEE_FLOAT};
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantToStringAlloc};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, STGM_READ};
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateEventW, CreateWaitableTimerExW, SetEvent, SetWaitableTimer, TIMER_ALL_ACCESS,
    WaitForMultipleObjects,
};
use windows::Win32::System::Variant::{VT_BLOB, VT_CLSID, VT_UI4};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::core::{GUID, HSTRING, Interface, PCWSTR, PWSTR, implement, w};

type Result<T> = windows::core::Result<T>;

/// What is built into the computer belongs to this unit (Microsoft's "Container IDs").
const COMPUTER: GUID = GUID::from_u128(0x00000000_0000_0000_FFFF_FFFFFFFFFFFF);
/// Windows counts time in steps of 100 ns.
const SECOND: f64 = 1e7;
/// The shortest block for a device alone, in seconds. A driver that said it could do 2 ms played some of them twice.
const SHORTEST: f64 = 0.003;
/// About as long as `Follower` stays silent at the start, in seconds.
const QUIET: f64 = 1.1;

/// COM for this thread, as long as this lives. Objects made under it must be gone before.
struct Com(bool);
impl Com {
    /// The window's library wants its thread to be an apartment, and fails if it finds something else.
    fn new(kind: COINIT) -> Self {
        // Safety: every call that succeeds is undone once
        Self(unsafe { CoInitializeEx(None, kind) }.is_ok())
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        if self.0 { unsafe { CoUninitialize() } }
    }
}

struct Event(HANDLE);
// Safety: a handle that any thread may signal
unsafe impl Send for Event {}
unsafe impl Sync for Event {}
impl Event {
    fn new() -> Result<Self> {
        unsafe { CreateEventW(None, false, false, None) }.map(Self)
    }
    fn set(&self) {
        let _ = unsafe { SetEvent(self.0) };
    }
}
impl Drop for Event {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// A timer that goes off once, half a millisecond after it was set. Windows before 10 1803 has none as fine.
struct Soon(Event);
impl Soon {
    fn new() -> Option<Self> {
        unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0) }.ok().map(|h| Self(Event(h)))
    }
    fn set(&self) {
        let _ = unsafe { SetWaitableTimer(self.0.0, &-5000, 0, None, None, false) };
    }
}

/// What the system has allocated for us to free.
struct Given<T>(*mut T);
impl<T> Drop for Given<T> {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0 as *const c_void)) }
    }
}

fn text(p: Result<PWSTR>) -> Option<String> {
    let p = Given(p.ok()?.0);
    if p.0.is_null() { return None }
    // Safety: the system gave a string that ends in 0
    unsafe { PWSTR(p.0).to_string() }.ok()
}

// --- what there is

/// Devices came or went.
#[implement(IMMNotificationClient)]
struct Watch(Arc<AtomicBool>);

impl IMMNotificationClient_Impl for Watch_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.0.store(true, Release);
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.0.store(true, Release);
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.0.store(true, Release);
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, key: &PROPERTYKEY) -> Result<()> {
        // another name, or other channels
        if *key == PKEY_Device_FriendlyName || *key == PKEY_AudioEngine_DeviceFormat { self.0.store(true, Release) }
        Ok(())
    }
}

pub struct Windows {
    all: Option<IMMDeviceEnumerator>,
    watch: Option<IMMNotificationClient>,
    changed: Arc<AtomicBool>,
    // last, for the others need it to go
    _com: Com,
}

impl Windows {
    pub fn new() -> Self {
        let com = Com::new(COINIT_APARTMENTTHREADED);
        let changed = Arc::new(AtomicBool::new(false));
        let all = enumerator().ok();
        let watch: IMMNotificationClient = Watch(changed.clone()).into();
        // Safety: it is taken out again before it goes
        let watch = all.as_ref().and_then(|a| unsafe { a.RegisterEndpointNotificationCallback(&watch) }.ok()).map(|_| watch);
        Self { all, watch, changed, _com: com }
    }
}

impl Default for Windows {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        if let (Some(a), Some(w)) = (&self.all, &self.watch) { let _ = unsafe { a.UnregisterEndpointNotificationCallback(w) }; }
        (self.watch, self.all) = (None, None);
    }
}

fn enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn value(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<PROPVARIANT> {
    unsafe { store.GetValue(key) }.ok()
}

/// A device's format as its driver has it now, whatever program is asking. Its channels are those that every stream has.
fn driver_format(store: &IPropertyStore) -> Option<Format> {
    let v = value(store, &PKEY_AudioEngine_DeviceFormat)?;
    // Safety: the field that its type names, and as many bytes as it says
    unsafe {
        let v = &v.Anonymous.Anonymous;
        if v.vt != VT_BLOB { return None }
        let b = v.Anonymous.blob;
        Format::read(b.pBlobData as *const WAVEFORMATEX, b.cbSize as usize)
    }
}

fn describe(d: &IMMDevice, flow: EDataFlow) -> Option<Device> {
    let id = text(unsafe { d.GetId() })?;
    let store = unsafe { d.OpenPropertyStore(STGM_READ) }.ok()?;
    let name = value(&store, &PKEY_Device_FriendlyName).and_then(|v| text(unsafe { PropVariantToStringAlloc(&v) })).unwrap_or_else(|| id.clone());
    let unit = value(&store, &PKEY_Device_ContainerId).and_then(|v| unsafe {
        let v = &v.Anonymous.Anonymous;
        (v.vt == VT_CLSID && !v.Anonymous.puuid.is_null()).then(|| *v.Anonymous.puuid)
    });
    let form = value(&store, &PKEY_AudioEndpoint_FormFactor).and_then(|v| unsafe {
        let v = &v.Anonymous.Anonymous;
        (v.vt == VT_UI4).then(|| EndpointFormFactor(v.Anonymous.ulVal as i32))
    });
    let channels = vec![String::new(); driver_format(&store).map_or(2, |f| f.channels)];
    let (inputs, outputs) = if flow == eCapture { (channels, Vec::new()) } else { (Vec::new(), channels) };
    // a line input in the back of a computer hears no loudspeaker
    let built_in = unit == Some(COMPUTER) && form != Some(LineLevel) && form != Some(SPDIF);
    Some(Device { unit: unit.map_or_else(|| id.clone(), |u| format!("{u:?}")), id, name, inputs, outputs, built_in })
}

/// Whether Windows' settings keep every program of this kind from the microphone: for all users, for this one, or for programs that aren't from its shop.
fn refused() -> bool {
    let place = "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\microphone";
    let says = |root: HKEY, key: &str| {
        let (mut t, mut n) = ([0_u16; 16], 32_u32);
        // Safety: room for so many bytes, and its size says so
        let e = unsafe { RegGetValueW(root, &HSTRING::from(key), w!("Value"), RRF_RT_REG_SZ, None, Some(t.as_mut_ptr().cast()), Some(&mut n)) };
        e.is_ok() && String::from_utf16_lossy(&t).trim_end_matches('\0') == "Deny"
    };
    says(HKEY_LOCAL_MACHINE, place) || says(HKEY_CURRENT_USER, place) || says(HKEY_CURRENT_USER, &format!("{place}\\NonPackaged"))
}

impl System for Windows {
    fn devices(&self) -> Vec<Device> {
        let Some(all) = &self.all else { return Vec::new() };
        let of = |flow| -> Result<Vec<Device>> {
            unsafe {
                let list = all.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
                Ok((0..list.GetCount()?).filter_map(|i| describe(&list.Item(i).ok()?, flow)).collect())
            }
        };
        [eCapture, eRender].into_iter().flat_map(|f| of(f).unwrap_or_default()).collect()
    }

    fn changed(&self) -> bool {
        self.changed.swap(false, AcqRel)
    }

    fn allowed(&self) -> Allowed {
        if refused() { Allowed::No } else { Allowed::Yes }
    }

    /// Windows has no such question for a program of this kind.
    fn ask(&self) {}

    fn show_setting(&self) {
        let _ = std::process::Command::new("explorer.exe").arg("ms-settings:privacy-microphone").spawn();
    }

    fn open(&self, input: &str, output: &str, frames: u32, call: Call) -> std::result::Result<Box<dyn Stream>, String> {
        let shared = Arc::new(Shared { stop: Event::new().map_err(say)?, lost: AtomicBool::new(false), over: AtomicBool::new(false), late: AtomicU32::new(0), blocks: AtomicU32::new(0) });
        let (tell, told) = mpsc::channel();
        let (go, gone) = mpsc::channel();
        let (i, o, s) = (input.to_string(), output.to_string(), shared.clone());
        let thread = std::thread::Builder::new().name("board".into()).spawn(move || {
            let _com = Com::new(COINIT_MULTITHREADED);
            let mut d = match Duplex::new(&i, &o, frames, call, s) {
                Ok(d) => d,
                Err(e) => { let _ = tell.send(Err(e)); return }
            };
            let _ = tell.send(Ok(d.about()));
            // no answer: it was dropped before it began
            let Ok(answer) = gone.recv() else { return };
            let answer: mpsc::Sender<std::result::Result<(), String>> = answer;
            let begun = d.begin();
            let good = begun.is_ok();
            let _ = answer.send(begun.map_err(say));
            if good { d.run() }
        }).map_err(|e| e.to_string())?;
        // a driver may think for a while, but not for ever
        let about = told.recv_timeout(Duration::from_secs(3)).map_err(|_| "the device doesn't answer".to_string())??;
        Ok(Box::new(Running { about, shared, go: Some(go), thread: Some(thread) }))
    }
}

fn say(e: windows::core::Error) -> String {
    match e.code() {
        AUDCLNT_E_DEVICE_IN_USE => "another program has the device to itself".into(),
        AUDCLNT_E_DEVICE_INVALIDATED => "the device has gone".into(),
        AUDCLNT_E_SERVICE_NOT_RUNNING => "Windows' sound service isn't running".into(),
        E_ACCESSDENIED => "Windows keeps this program from the device; look in its settings under Privacy, Microphone".into(),
        c => format!("Windows' error {:08X}", c.0),
    }
}

// --- formats

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { F32, I32, I24, I16 }

impl Kind {
    fn bytes(self) -> usize {
        match self { Kind::F32 | Kind::I32 => 4, Kind::I24 => 3, Kind::I16 => 2 }
    }
    /// Safety: `p` is where such a number is.
    unsafe fn get(self, p: *const u8) -> f32 {
        unsafe {
            match self {
                Kind::F32 => p.cast::<f32>().read_unaligned(),
                Kind::I32 => p.cast::<i32>().read_unaligned() as f32 / 2_147_483_648.0,
                Kind::I24 => (i32::from_le_bytes([0, *p, *p.add(1), *p.add(2)]) >> 8) as f32 / 8_388_608.0,
                Kind::I16 => p.cast::<i16>().read_unaligned() as f32 / 32768.0,
            }
        }
    }
    /// Safety: `p` is where such a number has room. A number too large becomes the largest.
    unsafe fn put(self, p: *mut u8, x: f32) {
        let whole = |full: f64| (x as f64 * full).round().clamp(-full, full - 1.0) as i32;
        unsafe {
            match self {
                Kind::F32 => p.cast::<f32>().write_unaligned(x),
                Kind::I32 => p.cast::<i32>().write_unaligned(whole(2_147_483_648.0)),
                Kind::I24 => p.copy_from_nonoverlapping(whole(8_388_608.0).to_le_bytes().as_ptr(), 3),
                Kind::I16 => p.cast::<i16>().write_unaligned(whole(32768.0) as i16),
            }
        }
    }
}

/// `valid`: how many bits of each number count.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Format { kind: Kind, valid: u16, channels: usize, rate: u32, mask: u32 }

impl Format {
    /// Safety: `p` is a format of at most so many bytes, or null.
    unsafe fn read(p: *const WAVEFORMATEX, bytes: usize) -> Option<Self> {
        if p.is_null() || bytes < size_of::<WAVEFORMATEX>() { return None }
        let f = unsafe { p.read_unaligned() };
        let (mut tag, mut valid, mut mask) = (f.wFormatTag as u32, f.wBitsPerSample, 0);
        if tag == WAVE_FORMAT_EXTENSIBLE {
            if bytes < size_of::<WAVEFORMATEXTENSIBLE>() || (f.cbSize as usize) < size_of::<WAVEFORMATEXTENSIBLE>() - size_of::<WAVEFORMATEX>() { return None }
            let e = unsafe { p.cast::<WAVEFORMATEXTENSIBLE>().read_unaligned() };
            let sub = e.SubFormat;
            tag = if sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT { WAVE_FORMAT_IEEE_FLOAT } else if sub == KSDATAFORMAT_SUBTYPE_PCM { WAVE_FORMAT_PCM } else { return None };
            (valid, mask) = (unsafe { e.Samples.wValidBitsPerSample }, e.dwChannelMask);
        }
        let kind = match (tag, f.wBitsPerSample) {
            (WAVE_FORMAT_IEEE_FLOAT, 32) => Kind::F32,
            (WAVE_FORMAT_PCM, 32) => Kind::I32,
            (WAVE_FORMAT_PCM, 24) => Kind::I24,
            (WAVE_FORMAT_PCM, 16) => Kind::I16,
            _ => return None,
        };
        let channels = f.nChannels as usize;
        (channels > 0 && f.nBlockAlign as usize == channels * kind.bytes() && f.nSamplesPerSec > 0).then_some(Self { kind, valid, channels, rate: f.nSamplesPerSec, mask })
    }

    fn write(&self) -> WAVEFORMATEXTENSIBLE {
        let bytes = self.kind.bytes();
        WAVEFORMATEXTENSIBLE {
            Format: WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_EXTENSIBLE as u16, nChannels: self.channels as u16, nSamplesPerSec: self.rate, nAvgBytesPerSec: self.rate * (self.channels * bytes) as u32,
                nBlockAlign: (self.channels * bytes) as u16, wBitsPerSample: 8 * bytes as u16, cbSize: (size_of::<WAVEFORMATEXTENSIBLE>() - size_of::<WAVEFORMATEX>()) as u16,
            },
            Samples: WAVEFORMATEXTENSIBLE_0 { wValidBitsPerSample: self.valid }, dwChannelMask: self.mask,
            SubFormat: if self.kind == Kind::F32 { KSDATAFORMAT_SUBTYPE_IEEE_FLOAT } else { KSDATAFORMAT_SUBTYPE_PCM },
        }
    }
}

/// The shortest block that the system's mixer can do that isn't shorter than `want`, all in samples: a multiple of `step` from `least` to `most`.
fn nearest(want: u32, step: u32, least: u32, most: u32) -> u32 {
    want.div_ceil(step.max(1)).saturating_mul(step.max(1)).clamp(least, most.max(least))
}

// --- one stream

/// A device's stream in one direction, not yet started.
struct Side {
    client: IAudioClient,
    event: Event,
    format: Format,
    /// Samples between two of its signals, and how many its buffer holds.
    period: u32,
    buffer: u32,
    alone: bool,
    /// What the system says that it adds, in samples.
    latency: u32,
}

impl Side {
    fn new(all: &IMMDeviceEnumerator, id: &str, frames: u32) -> Result<Self> {
        let device = unsafe { all.GetDevice(&HSTRING::from(id))? };
        let rate = Self::activate::<IAudioClient>(&device).and_then(|c| Self::mix(&c))?.rate as f64;
        // alone, two blocks are on their way, so a block of this length through the mixer is as quick as the shortest alone
        let short = Self::mixed(&device, frames, Some(frames.max((SHORTEST * rate).round() as u32)));
        if let Ok(s) = short { return Ok(s) }
        // others play on if the system's own block isn't longer than what was asked for; otherwise the device alone is quicker
        let usual = { let mut n = 0; unsafe { Self::activate::<IAudioClient>(&device)?.GetDevicePeriod(Some(&mut n), None)?; } n as f64 / SECOND };
        if usual * rate <= frames as f64 + 0.5 { return Self::mixed(&device, frames, None).or_else(|_| Self::plain(&device)) }
        Self::alone(&device, frames).or_else(|_| Self::mixed(&device, frames, None)).or_else(|_| Self::plain(&device))
    }

    fn activate<T: Interface>(d: &IMMDevice) -> Result<T> {
        unsafe { d.Activate(CLSCTX_ALL, None) }
    }

    fn mix(c: &IAudioClient) -> Result<Format> {
        let p = Given(unsafe { c.GetMixFormat()? });
        // Safety: the system's own, as long as it says
        unsafe { Format::read(p.0, size_of::<WAVEFORMATEX>() + p.0.read_unaligned().cbSize as usize) }.ok_or(AUDCLNT_E_UNSUPPORTED_FORMAT.into())
    }

    /// Through the system's mixer in blocks as short as it has, without what the driver or the system would do to the sound. Fails if they are all longer than `limit`.
    fn mixed(d: &IMMDevice, frames: u32, limit: Option<u32>) -> Result<Self> {
        let go = |raw: bool| -> Result<Self> {
            let c: IAudioClient3 = Self::activate(d)?;
            // its own class of sound, so that the system doesn't take it for a call and clean it
            let options = if raw { AUDCLNT_STREAMOPTIONS_RAW } else { AUDCLNT_STREAMOPTIONS_NONE };
            let about = AudioClientProperties { cbSize: size_of::<AudioClientProperties>() as u32, bIsOffload: false.into(), eCategory: AudioCategory_Other, Options: options };
            unsafe { c.SetClientProperties(&about)? };
            let format = Self::mix(&c)?;
            let f = format.write();
            let (mut usual, mut step, mut least, mut most) = (0, 0, 0, 0);
            unsafe { c.GetSharedModeEnginePeriod(&f.Format, &mut usual, &mut step, &mut least, &mut most)? };
            if limit.is_some_and(|l| least > l) { return Err(AUDCLNT_E_INVALID_DEVICE_PERIOD.into()) }
            let period = nearest(frames, step, least, most);
            unsafe { c.InitializeSharedAudioStream(AUDCLNT_STREAMFLAGS_EVENTCALLBACK, period, &f.Format, None)? };
            Self::ready(c.cast()?, format, period, false)
        };
        go(true).or_else(|_| go(false))
    }

    /// As every Windows can.
    fn plain(d: &IMMDevice) -> Result<Self> {
        let c: IAudioClient = Self::activate(d)?;
        let format = Self::mix(&c)?;
        let mut usual = 0;
        unsafe {
            c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, 0, 0, &format.write().Format, None)?;
            c.GetDevicePeriod(Some(&mut usual), None)?;
        }
        Self::ready(c, format, (usual as f64 / SECOND * format.rate as f64).round() as u32, false)
    }

    /// The device without the system's mixer, for this program only.
    fn alone(d: &IMMDevice, frames: u32) -> Result<Self> {
        let c: IAudioClient = Self::activate(d)?;
        let mix = Self::mix(&c)?;
        let own = unsafe { d.OpenPropertyStore(STGM_READ) }.ok().and_then(|s| driver_format(&s)).filter(|f| f.channels == mix.channels);
        let like = |kind, valid| Format { kind, valid, ..mix };
        let all = own.into_iter().chain([like(Kind::I32, 32), like(Kind::I32, 24), like(Kind::I24, 24), like(Kind::F32, 32), like(Kind::I16, 16)]);
        let format = all.into_iter().find(|f| unsafe { c.IsFormatSupported(AUDCLNT_SHAREMODE_EXCLUSIVE, &f.write().Format, None) }.0 == 0).ok_or(AUDCLNT_E_UNSUPPORTED_FORMAT)?;
        let (rate, mut least) = (format.rate as f64, 0);
        unsafe { c.GetDevicePeriod(None, Some(&mut least))? };
        let mut period = least.max((SHORTEST.max(frames as f64 / rate) * SECOND).round() as i64);
        let start = |c: &IAudioClient, period| unsafe { c.Initialize(AUDCLNT_SHAREMODE_EXCLUSIVE, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, period, period, &format.write().Format, None) };
        let c = match start(&c, period) {
            // it names a length that it can do, and a new client has to ask for that
            Err(e) if e.code() == AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED => {
                period = (unsafe { c.GetBufferSize()? } as f64 / rate * SECOND).round() as i64;
                drop(c);
                let c: IAudioClient = Self::activate(d)?;
                start(&c, period)?;
                c
            }
            r => { r?; c }
        };
        let n = unsafe { c.GetBufferSize()? };
        Self::ready(c, format, n, true)
    }

    fn ready(client: IAudioClient, format: Format, period: u32, alone: bool) -> Result<Self> {
        let event = Event::new()?;
        let (buffer, latency) = unsafe {
            client.SetEventHandle(event.0)?;
            (client.GetBufferSize()?, client.GetStreamLatency().unwrap_or(0))
        };
        let latency = (latency.max(0) as f64 / SECOND * format.rate as f64).round() as u32;
        // alone, that has its own block in it, which `Duplex` counts
        let latency = if alone { latency.saturating_sub(period) } else { latency };
        Ok(Self { client, event, format, period: period.clamp(1, buffer.max(1)), buffer, alone, latency })
    }
}

// --- both together

struct Shared {
    stop: Event,
    lost: AtomicBool,
    /// Nobody waits for the thread any more: it is not to call again.
    over: AtomicBool,
    late: AtomicU32,
    /// Samples between the input's time and the output's, as `Delay::blocks`.
    blocks: AtomicU32,
}

#[derive(Clone, Copy)]
struct About { rate: f64, frames: u32, input: u32, output: u32 }

/// Made, used and dropped on the audio thread.
struct Duplex {
    call: Call,
    shared: Arc<Shared>,
    input: Side,
    output: Side,
    from: IAudioCaptureClient,
    to: IAudioRenderClient,
    follower: Follower,
    /// What the board hears and what it gives, as the call wants them.
    ins: Vec<f32>,
    outs: Vec<f32>,
    /// What is kept in the mixer's buffer after each signal. One block, or two long ones, until that has been too little.
    keep: u32,
    since: Instant,
    /// How often to look again after a signal: for a whole block.
    looks: u32,
    /// When the output last signalled, and how often it has come late.
    last: Option<f64>,
    late: u32,
    mixer: Mixer,
    /// Times that it missed some while it played.
    misses: u32,
}

impl Duplex {
    fn new(input: &str, output: &str, frames: u32, call: Call, shared: Arc<Shared>) -> std::result::Result<Self, String> {
        let all = enumerator().map_err(say)?;
        let side = |id: &str, what: &str| Side::new(&all, id, frames).map_err(|e| format!("{what}: {}", say(e)));
        let (input, output) = (side(input, "the guitar's input")?, side(output, "the output")?);
        let (from, to) = unsafe { (input.client.GetService().map_err(say)?, output.client.GetService().map_err(say)?) };
        let follower = Follower::new(input.format.channels, input.format.rate as f64, output.format.rate as f64, input.period as usize);
        let room = output.buffer as usize;
        // blocks of 10 ms are for those who want no crackle more than they want it quick: two from the start
        let long = !output.alone && output.period * 100 >= output.format.rate;
        let keep = if long { (2 * output.period).min(output.buffer) } else { output.period };
        let d = Self {
            call, shared, from, to, follower, ins: vec![0.0; room * input.format.channels], outs: vec![0.0; room * output.format.channels], keep, since: Instant::now(),
            looks: 2 * (1000 * output.period / output.format.rate + 1), last: None, late: 0, mixer: Mixer::new(output.period, output.format.rate), misses: 0, input, output,
        };
        d.tell();
        // nothing that the buffer happens to hold is to be heard
        let n = if d.output.alone { d.output.buffer } else { d.keep };
        unsafe { d.to.GetBuffer(n).and_then(|_| d.to.ReleaseBuffer(n, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)) }.map_err(say)?;
        Ok(d)
    }

    fn about(&self) -> About {
        let (i, o) = (self.input.format.rate as f64, self.output.format.rate as f64);
        About { rate: o, frames: self.output.period, input: (self.input.latency as f64 * o / i).round() as u32, output: self.output.latency }
    }

    /// The block that is calculated, what the follower keeps in hand, and the blocks that are to be played before this one.
    fn tell(&self) {
        let (i, o) = (self.input.format.rate as f64, self.output.format.rate as f64);
        let before = if self.output.alone { self.output.period } else { self.keep - self.output.period };
        self.shared.blocks.store(self.output.period + before + (self.follower.distance() * o / i).round() as u32, Relaxed);
    }

    fn begin(&mut self) -> Result<()> {
        unsafe {
            self.input.client.Start()?;
            self.output.client.Start()?;
        }
        self.since = Instant::now();
        Ok(())
    }

    fn run(&mut self) {
        let mut n = 0;
        // Safety: a name that the system knows; it is undone below
        let quick = unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut n) };
        // the output before the input: if both have signalled, it can't wait
        let mut all = vec![self.shared.stop.0, self.output.event.0, self.input.event.0];
        let soon = Soon::new();
        all.extend(soon.as_ref().map(|s| s.0.0));
        // how often to look again for the room that the output has signalled, and for what the input has
        let mut again = [0; 2];
        loop {
            // the mixer signals before it has moved its buffers as often as after. Left to the next signal, that block would be missing
            if let Some(s) = &soon && again != [0; 2] { s.set() }
            let which = unsafe { WaitForMultipleObjects(&all, false, 500) };
            if which == WAIT_OBJECT_0 || self.shared.over.load(Acquire) { break }
            if which == WAIT_FAILED || self.turn([1, 2].map(|k| which.0 == WAIT_OBJECT_0.0 + k), &mut again).is_err() {
                self.shared.lost.store(true, Release);
                break;
            }
        }
        unsafe {
            let _ = self.output.client.Stop();
            let _ = self.input.client.Stop();
            if let Ok(q) = quick { let _ = AvRevertMmThreadCharacteristics(q); }
        }
    }

    /// `signals`: whether the output's has come, and the input's.
    fn turn(&mut self, signals: [bool; 2], again: &mut [u32; 2]) -> Result<()> {
        for (a, s) in again.iter_mut().zip(signals) { *a = if s { self.looks } else { a.saturating_sub(1) } }
        // a device alone is asked only when something has signalled: it gives each block once for each signal
        if (!self.input.alone || signals != [false; 2]) && self.take()? { again[1] = 0 }
        if signals[0] && self.output.alone { self.signalled() }
        if again[0] > 0 {
            if self.give()? { again[0] = 0 }
        } else {
            // nothing for a while: asking may tell that it has gone. If it only sleeps, `Rig` notices
            unsafe { self.output.client.GetCurrentPadding()? };
        }
        Ok(())
    }

    /// Takes in what the input has, and says whether that was anything.
    fn take(&mut self) -> Result<bool> {
        let (f, mut some) = (self.input.format, false);
        loop {
            let (mut p, mut n, mut flags) = (std::ptr::null_mut::<u8>(), 0, 0);
            match unsafe { self.from.GetBuffer(&mut p, &mut n, &mut flags, None, None) } {
                Err(e) if e.code() == AUDCLNT_E_BUFFER_ERROR => return Ok(some),
                r => r?,
            }
            // that is a success too: there is nothing
            if n == 0 { return Ok(some) }
            some = true;
            let now = self.since.elapsed().as_secs_f64();
            // the first block always says so
            if flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY.0 as u32 != 0 { self.follower.broke() }
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null();
            // Safety: the system gave so many samples of this format, ours until they are given back
            self.follower.push(n as usize, now, |k, c| if silent { 0.0 } else { unsafe { f.kind.get(p.add((k * f.channels + c) * f.kind.bytes())) } });
            unsafe { self.from.ReleaseBuffer(n)? };
        }
    }

    /// Counts the signals of a device alone that come late.
    fn signalled(&mut self) {
        let now = self.since.elapsed().as_secs_f64();
        let period = self.output.period as f64 / self.output.format.rate as f64;
        if self.last.replace(now).is_some_and(|l| now - l > 1.9 * period) { self.late += 1 }
    }

    /// Looks whether the mixer went without some before it asked for these.
    fn missed(&mut self, n: u32, now: f64) {
        let missed = self.mixer.took(n, now);
        if missed == 0 { return }
        let (quiet, keep) = (now < QUIET, self.keep);
        if !quiet {
            self.late += missed;
            self.misses += 1;
        }
        // its buffer has room for another. Once it plays, one miss may have been an accident
        if quiet || self.misses.is_multiple_of(3) { self.keep = (keep + self.output.period).min(self.output.buffer).min(3 * self.output.period).max(keep) }
        // one block more in the buffer makes up for one that is missing
        if self.keep - keep < missed * self.output.period { self.follower.jump() }
    }

    /// Fills what the output has room for, and says whether it had any.
    fn give(&mut self) -> Result<bool> {
        let now = self.since.elapsed().as_secs_f64();
        let n = if self.output.alone { self.output.buffer } else { self.keep.saturating_sub(unsafe { self.output.client.GetCurrentPadding()? }) };
        if n == 0 { return Ok(false) }
        let p = match unsafe { self.to.GetBuffer(n) } {
            // not now; it is asked again
            Err(e) if matches!(e.code(), AUDCLNT_E_BUFFER_ERROR | AUDCLNT_E_BUFFER_TOO_LARGE) => return Ok(false),
            r => r?,
        };
        if !self.output.alone { self.missed(n, now) }
        let (ic, of) = (self.input.format.channels, self.output.format);
        let (ins, outs) = (&mut self.ins[..n as usize * ic], &mut self.outs[..n as usize * of.channels]);
        self.follower.pull(ins, now);
        (self.call)(&[Strip { samples: ins, channels: ic }], &mut [StripMut { samples: outs, channels: of.channels }], n as usize);
        // Safety: the system gives room for so many samples of this format, ours until they are given back
        unsafe {
            for (k, x) in outs.iter().enumerate() { of.kind.put(p.add(k * of.kind.bytes()), *x) }
            self.to.ReleaseBuffer(n, 0)?;
        }
        self.shared.late.store(self.late + self.follower.lost(), Relaxed);
        self.tell();
        Ok(true)
    }
}

/// What the main thread has of it.
struct Running {
    about: About,
    shared: Arc<Shared>,
    /// Where the thread waits to be told to begin, and how it answers.
    go: Option<mpsc::Sender<mpsc::Sender<std::result::Result<(), String>>>>,
    thread: Option<JoinHandle<()>>,
}

impl Stream for Running {
    fn rate(&self) -> f64 {
        self.about.rate
    }
    fn frames(&self) -> u32 {
        self.about.frames
    }
    fn delay(&self) -> Delay {
        Delay { input: self.about.input, output: self.about.output, blocks: self.shared.blocks.load(Relaxed) }
    }
    fn late(&self) -> u32 {
        self.shared.late.load(Relaxed)
    }
    fn start(&mut self) -> std::result::Result<(), String> {
        let Some(go) = self.go.take() else { return Ok(()) };
        let (tell, told) = mpsc::channel();
        let gone = "the device doesn't answer".to_string();
        go.send(tell).map_err(|_| gone.clone())?;
        told.recv_timeout(Duration::from_secs(3)).map_err(|_| gone)?
    }
    fn lost(&self) -> bool {
        self.shared.lost.load(Acquire)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.go = None;
        self.shared.over.store(true, Release);
        self.shared.stop.set();
        // a driver that hangs keeps its thread; the window goes on
        let Some(t) = self.thread.take() else { return };
        let since = Instant::now();
        while !t.is_finished() && since.elapsed() < Duration::from_secs(2) { std::thread::sleep(Duration::from_millis(1)) }
        if t.is_finished() { let _ = t.join(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_keeps_a_number() {
        for (kind, near) in [(Kind::F32, 0.0), (Kind::I32, 1e-7), (Kind::I24, 2e-7), (Kind::I16, 2e-5)] {
            for x in [0.0, 0.5, -0.5, -1.0, 0.1234] {
                let mut b = [0xAA_u8; 5];
                // Safety: room for any of them
                let y = unsafe { kind.put(b.as_mut_ptr(), x); kind.get(b.as_ptr()) };
                assert!((x - y).abs() <= near, "{kind:?}: {x} is {y}");
                assert!(b[kind.bytes()..].iter().all(|b| *b == 0xAA), "{kind:?} writes no more than its bytes");
            }
            if kind != Kind::F32 {
                let mut b = [0_u8; 4];
                let y = unsafe { kind.put(b.as_mut_ptr(), 1.5); kind.get(b.as_ptr()) };
                assert!(y > 0.999, "{kind:?}: too much is the most, not {y}");
            }
        }
    }

    #[test]
    fn a_format_comes_back_as_it_was() {
        for f in [Format { kind: Kind::I32, valid: 24, channels: 2, rate: 48000, mask: 3 }, Format { kind: Kind::F32, valid: 32, channels: 14, rate: 96000, mask: 0 }] {
            let w = f.write();
            assert_eq!(unsafe { Format::read(&raw const w as *const WAVEFORMATEX, size_of_val(&w)) }, Some(f));
            assert_eq!(unsafe { Format::read(&raw const w as *const WAVEFORMATEX, 18) }, None, "cut short");
        }
    }

    #[test]
    fn the_mixers_block_is_one_that_it_has() {
        for ((want, step, least, most), got) in [((64, 32, 128, 480), 128), ((130, 32, 128, 480), 160), ((1024, 32, 128, 480), 480), ((64, 480, 480, 480), 480), ((64, 0, 0, 0), 0)] {
            assert_eq!(nearest(want, step, least, most), got);
        }
    }
}
