//! Core Audio behind `System`: one callback with the input and the output together, so that nothing waits between them. An input and an output on two
//! devices are joined in an aggregate device that only this program sees; macOS then makes the input keep time with the output.

use crate::*;
use atomic_refcell::AtomicRefCell;
use block2::RcBlock;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use objc2_core_audio::*;
use objc2_core_audio_types::{AudioBuffer, AudioBufferList, AudioTimeStamp, AudioTimeStampFlags, AudioValueRange};
use objc2_core_foundation::{CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use std::ffi::{CStr, c_void};
use std::ptr::{NonNull, null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::*};
use std::time::{Duration, Instant};

type Id = AudioObjectID;
type Property = AudioObjectPropertyAddress;

const ALL: u32 = kAudioObjectPropertyScopeGlobal;
const IN: u32 = kAudioObjectPropertyScopeInput;
const OUT: u32 = kAudioObjectPropertyScopeOutput;
/// Streams of one device that the call is given: a device with more has the rest silent.
const STREAMS: usize = 64;

fn property(selector: u32, scope: u32, element: u32) -> Property {
    Property { mSelector: selector, mScope: scope, mElement: element }
}

/// One value of a plain type.
fn get<T: Copy>(of: Id, p: Property, mut value: T) -> Option<T> {
    let mut n = size_of::<T>() as u32;
    // Safety: room for a `T`, and its size says so
    let e = unsafe { AudioObjectGetPropertyData(of, NonNull::from(&p), 0, null(), NonNull::from(&mut n), NonNull::from(&mut value).cast()) };
    (e == 0 && n as usize == size_of::<T>()).then_some(value)
}

fn set<T: Copy>(of: Id, p: Property, value: T) -> bool {
    // Safety: as above
    unsafe { AudioObjectSetPropertyData(of, NonNull::from(&p), 0, null(), size_of::<T>() as u32, NonNull::from(&value).cast()) == 0 }
}

/// Values of no fixed number, in whole `u64`s so that any type is aligned, and how many bytes they are.
fn all(of: Id, p: Property) -> (Vec<u64>, usize) {
    let mut n = 0;
    // Safety: the buffer is as long as the system asked for
    unsafe {
        if AudioObjectGetPropertyDataSize(of, NonNull::from(&p), 0, null(), NonNull::from(&mut n)) != 0 || n == 0 { return (Vec::new(), 0) }
        let mut v = vec![0_u64; (n as usize).div_ceil(8)];
        let e = AudioObjectGetPropertyData(of, NonNull::from(&p), 0, null(), NonNull::from(&mut n), NonNull::from(v.as_mut_slice()).cast());
        if e == 0 { (v, n as usize) } else { (Vec::new(), 0) }
    }
}

fn ids(of: Id, p: Property) -> Vec<Id> {
    let (v, bytes) = all(of, p);
    v.iter().flat_map(|x| [*x as u32, (*x >> 32) as u32]).take(bytes / 4).collect()
}

fn text(of: Id, p: Property) -> Option<String> {
    let s: *const CFString = get(of, p, null::<CFString>())?;
    // Safety: the system gives it to us to release
    NonNull::new(s.cast_mut()).map(|s| unsafe { CFRetained::from_raw(s) }.to_string())
}

/// How many channels each of its streams has.
fn streams(of: Id, scope: u32) -> Vec<usize> {
    let (v, bytes) = all(of, property(kAudioDevicePropertyStreamConfiguration, scope, 0));
    if bytes < size_of::<u64>() { return Vec::new() }
    let list = v.as_ptr() as *const AudioBufferList;
    // Safety: the system wrote such a list, with as many buffers as it says; no more are read than there is room for
    unsafe {
        let n = ((*list).mNumberBuffers as usize).min((bytes - std::mem::offset_of!(AudioBufferList, mBuffers)) / size_of::<AudioBuffer>());
        let first = &raw const (*list).mBuffers as *const AudioBuffer;
        (0..n).map(|i| (*first.add(i)).mNumberChannels as usize).collect()
    }
}

fn channels(of: Id, scope: u32) -> usize {
    streams(of, scope).iter().sum()
}

fn names(of: Id, scope: u32) -> Vec<String> {
    (1..=channels(of, scope) as u32).map(|c| text(of, property(kAudioObjectPropertyElementName, scope, c)).unwrap_or_default().trim().to_string()).collect()
}

fn uid(of: Id) -> Option<String> {
    text(of, property(kAudioDevicePropertyDeviceUID, ALL, 0))
}

fn devices() -> Vec<Id> {
    ids(kAudioObjectSystemObject as Id, property(kAudioHardwarePropertyDevices, ALL, 0))
}

fn rate(of: Id) -> f64 {
    get(of, property(kAudioDevicePropertyNominalSampleRate, ALL, 0), 0.0).unwrap_or(0.0)
}

fn number(of: Id, selector: u32, scope: u32) -> u32 {
    get(of, property(selector, scope, 0), 0_u32).unwrap_or(0)
}

/// What the device says it adds on this side, and how long before or after its time it has to have the samples.
fn latency(of: Id, scope: u32) -> (u32, u32) {
    let stream = ids(of, property(kAudioDevicePropertyStreams, scope, 0)).first().map_or(0, |&s| number(s, kAudioStreamPropertyLatency, ALL));
    (number(of, kAudioDevicePropertyLatency, scope) + stream, number(of, kAudioDevicePropertySafetyOffset, scope))
}

/// Waits for what the system does in its own time.
fn wait(until: impl Fn() -> bool) -> bool {
    wait_for(Duration::from_secs(2), until)
}
fn wait_for(long: Duration, until: impl Fn() -> bool) -> bool {
    let since = Instant::now();
    while !until() {
        if since.elapsed() > long { return false }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

/// Devices came or went. Shared by all, since the listener stays.
static CHANGED: AtomicBool = AtomicBool::new(false);

unsafe extern "C-unwind" fn devices_changed(_: Id, _: u32, _: NonNull<Property>, _: *mut c_void) -> i32 {
    CHANGED.store(true, Release);
    0
}

/// With the name of the program, for its aggregate devices.
pub struct Mac(&'static str);

impl Mac {
    pub fn new(name: &'static str) -> Self {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let p = property(kAudioHardwarePropertyDevices, ALL, 0);
            // Safety: the listener touches nothing but a static
            unsafe { AudioObjectAddPropertyListener(kAudioObjectSystemObject as Id, NonNull::from(&p), Some(devices_changed), null_mut()) };
        });
        Self(name)
    }
}

#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {
    static AVMediaTypeAudio: &'static AnyObject;
}

impl System for Mac {
    fn devices(&self) -> Vec<Device> {
        let seen = |id: Id| {
            let (i, o) = (names(id, IN), names(id, OUT));
            let uid = uid(id).filter(|u| !u.starts_with(JOINED))?;
            if i.is_empty() && o.is_empty() { return None }
            let name = text(id, property(kAudioObjectPropertyName, ALL, 0)).unwrap_or_else(|| uid.clone());
            let built_in = number(id, kAudioDevicePropertyTransportType, ALL) == kAudioDeviceTransportTypeBuiltIn;
            Some(Device { unit: uid.clone(), id: uid, name, inputs: i, outputs: o, built_in, ..Default::default() })
        };
        devices().into_iter().filter_map(seen).collect()
    }

    fn changed(&self) -> bool {
        CHANGED.swap(false, AcqRel)
    }

    fn allowed(&self) -> Allowed {
        // Safety: a class method that takes a constant string and returns an NSInteger
        match unsafe { msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: AVMediaTypeAudio] } {
            3_isize => Allowed::Yes,
            0 => Allowed::Unasked,
            _ => Allowed::No,
        }
    }

    fn ask(&self) {
        // `allowed` has the answer then
        let done = RcBlock::new(|_: Bool| ());
        // Safety: as above, with a block that takes a BOOL; the system copies it
        unsafe { msg_send![class!(AVCaptureDevice), requestAccessForMediaType: AVMediaTypeAudio, completionHandler: &*done] }
    }

    fn show_setting(&self) {
        let _ = std::process::Command::new("/usr/bin/open").arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone").spawn();
    }

    fn open(&self, input: &str, output: &str, frames: u32, call: Call) -> Result<Box<dyn Stream>, String> {
        let find = |id: &str| devices().into_iter().find(|&d| uid(d).as_deref() == Some(id)).ok_or("it isn't there".to_string());
        let (i, o) = (find(input)?, find(output)?);
        let joined = if i == o { None } else { Some(Aggregate::new(self.0, (input, i), (output, o))?) };
        let device = joined.as_ref().map_or(i, |a| a.0);
        let range = get(device, property(kAudioDevicePropertyBufferFrameSizeRange, ALL, 0), AudioValueRange { mMinimum: 0.0, mMaximum: 0.0 });
        let frames = range.map_or(frames, |r| frames.clamp(r.mMinimum as u32, (r.mMaximum as u32).max(r.mMinimum as u32)));
        let size = property(kAudioDevicePropertyBufferFrameSize, ALL, 0);
        set(device, size, frames);
        let frames = get(device, size, frames).unwrap_or(frames);

        // the input's channels come first in an aggregate; its own outputs, if it has any, come before those that were asked for
        let shared = Box::leak(Box::new(Shared {
            call: AtomicRefCell::new(Some(call)), skip: if i == o { 0 } else { channels(i, OUT) }, late: AtomicU32::new(0), news: AtomicBool::new(false), span: AtomicU32::new(0),
        }));
        let context = &raw mut *shared as *mut c_void;
        let mut proc: AudioDeviceIOProcID = None;
        // Safety: `shared` is never freed
        let e = unsafe { AudioDeviceCreateIOProcID(device, Some(callback), context, NonNull::from(&mut proc)) };
        if e != 0 { return Err(format!("Core Audio error {}", code(e))) }
        let watched = if i == o { vec![i] } else { vec![i, o] };
        // Joined, the input's own is in the time stamps but for what the device gives here, and the output's is that of another stream.
        let s = Duplex {
            device, proc, shared, rate: rate(device), frames, shape: watched.iter().map(|&d| shape(d)).collect(), watched,
            latency: (latency(device, IN), latency(o, OUT)), joined,
        };
        s.listen(true);
        Ok(Box::new(s))
    }
}

/// Four letters, as Apple writes most of them, or the number.
fn code(e: i32) -> String {
    let c = e.to_be_bytes();
    if c.iter().all(|c| (32..127).contains(c)) { String::from_utf8_lossy(&c).into_owned() } else { e.to_string() }
}

/// Waits for the system to say yes, and not for long again if it never did.
fn confirmed(silent: &AtomicBool, says: impl Fn() -> bool) -> bool {
    let yes = wait_for(Duration::from_millis(if silent.load(Relaxed) { 100 } else { 2000 }), says);
    silent.store(!yes, Relaxed);
    yes
}

/// Two devices as one, for this program only.
struct Aggregate(Id, /** The input keeps time with the output. */ bool);

impl Aggregate {
    /// Its time is the output's.
    fn new(name: &str, input: (&str, Id), output: (&str, Id)) -> Result<Self, String> {
        let key = |k: &CStr| CFString::from_str(k.to_str().unwrap());
        // a number, for a boolean is taken for a no without a word
        let (yes, string) = (&*CFNumber::new_i32(1), |s: &str| CFString::from_str(s));
        let dictionary = |pairs: &[(&CStr, &CFType)]| {
            let keys: Vec<_> = pairs.iter().map(|p| key(p.0)).collect();
            CFDictionary::<CFString, CFType>::from_slices(&keys.iter().map(|k| &**k).collect::<Vec<_>>(), &pairs.iter().map(|p| p.1).collect::<Vec<_>>())
        };
        let part = |(uid, _): (&str, Id), follows: bool| {
            let uid = string(uid);
            let both: [(&CStr, &CFType); 2] = [(kAudioSubDeviceUIDKey, &uid), (kAudioSubDeviceDriftCompensationKey, yes)];
            dictionary(&both[..1 + follows as usize])
        };
        let parts = CFArray::<CFDictionary<CFString, CFType>>::from_retained_objects(&[part(input, true), part(output, false)]);
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let (name, own) = (string(name), string(&format!("{JOINED}{}.{}", std::process::id(), COUNT.fetch_add(1, Relaxed))));
        let (clock, parts): (_, &CFType) = (string(output.0), &parts);
        let about = dictionary(&[
            (kAudioAggregateDeviceUIDKey, &own), (kAudioAggregateDeviceNameKey, &name), (kAudioAggregateDeviceIsPrivateKey, yes),
            (kAudioAggregateDeviceMainSubDeviceKey, &clock), (kAudioAggregateDeviceSubDeviceListKey, parts),
        ]);
        let mut id = 0;
        // Safety: a dictionary as the header describes it
        let e = unsafe { AudioHardwareCreateAggregateDevice(about.as_opaque(), NonNull::from(&mut id)) };
        if e != 0 { return Err(format!("its two devices can't be joined, Core Audio error {}", code(e))) }
        let mut it = Self(id, false);
        // it is put together after the call has returned
        let (ins, outs) = (channels(input.1, IN), channels(input.1, OUT) + channels(output.1, OUT));
        if !wait(|| channels(id, IN) >= ins && channels(id, OUT) >= outs && rate(id) > 0.0) { return Err("its two devices can't be joined".into()) }
        // Without it the input falls behind, and then what is heard is old. That is still better than nothing, and a system that never says it is waited for once.
        static SILENT: AtomicBool = AtomicBool::new(false);
        it.1 = confirmed(&SILENT, || it.follows(input.0));
        Ok(it)
    }

    /// Whether macOS makes this part of it keep time with the other.
    fn follows(&self, part: &str) -> bool {
        ids(self.0, property(kAudioObjectPropertyOwnedObjects, ALL, 0)).into_iter()
            .any(|d| uid(d).as_deref() == Some(part) && number(d, kAudioSubDevicePropertyDriftCompensation, ALL) == 1)
    }
}

impl Drop for Aggregate {
    fn drop(&mut self) {
        // Safety: it is ours
        unsafe { AudioHardwareDestroyAggregateDevice(self.0) };
    }
}

/// What the callbacks reach. Never freed, a hundred bytes for each start: the system doesn't say when the last one has returned.
struct Shared {
    call: AtomicRefCell<Option<Call>>,
    /// Output channels before those that are wanted.
    skip: usize,
    late: AtomicU32,
    /// The device has changed in some way.
    news: AtomicBool,
    /// Samples between the time of the input and that of the output.
    span: AtomicU32,
}

/// What a device has to stay for its stream to go on: there, at its rate, with its channels, and playing to the same place. On some Macs one output is
/// both the headphone socket and the loudspeakers, and that place is its "data source".
type Shape = (bool, u64, Vec<usize>, Vec<usize>, u32);
fn shape(d: Id) -> Shape {
    (number(d, kAudioDevicePropertyDeviceIsAlive, ALL) != 0, rate(d).to_bits(), streams(d, IN), streams(d, OUT), number(d, kAudioDevicePropertyDataSource, OUT))
}

struct Duplex {
    device: Id,
    proc: AudioDeviceIOProcID,
    shared: &'static Shared,
    rate: f64,
    frames: u32,
    /// The devices it is made of, and how they were.
    watched: Vec<Id>,
    shape: Vec<Shape>,
    latency: ((u32, u32), (u32, u32)),
    joined: Option<Aggregate>,
}

impl Duplex {
    fn listen(&self, on: bool) {
        let mut all = vec![(self.device, property(kAudioDeviceProcessorOverload, ALL, 0))];
        for &d in &self.watched {
            for (s, scope) in [
                (kAudioDevicePropertyDeviceIsAlive, ALL), (kAudioDevicePropertyNominalSampleRate, ALL), (kAudioDevicePropertyStreamConfiguration, IN),
                (kAudioDevicePropertyStreamConfiguration, OUT), (kAudioDevicePropertyDataSource, OUT),
            ] { all.push((d, property(s, scope, 0))) }
        }
        let context = &raw const *self.shared as *mut c_void;
        for (d, p) in all {
            // Safety: `shared` is never freed
            unsafe {
                if on { AudioObjectAddPropertyListener(d, NonNull::from(&p), Some(listener), context) } else { AudioObjectRemovePropertyListener(d, NonNull::from(&p), Some(listener), context) }
            };
        }
    }
}

impl Stream for Duplex {
    fn rate(&self) -> f64 {
        self.rate
    }
    fn frames(&self) -> u32 {
        self.frames
    }
    fn delay(&self) -> Delay {
        let ((i, before), (o, after)) = self.latency;
        let span = match self.shared.span.load(Relaxed) { 0 => 2 * self.frames + before + after, n => n };
        Delay { input: i, output: o, blocks: span }
    }
    fn late(&self) -> u32 {
        self.shared.late.load(Relaxed)
    }
    fn start(&mut self) -> Result<(), String> {
        // Safety: both exist until `drop`
        match unsafe { AudioDeviceStart(self.device, self.proc) } { 0 => Ok(()), e => Err(format!("Core Audio error {}", code(e))) }
    }
    fn in_step(&self) -> bool {
        self.joined.as_ref().is_none_or(|a| a.1)
    }
    fn lost(&self) -> bool {
        self.shared.news.swap(false, AcqRel) && self.watched.iter().map(|&d| shape(d)).ne(self.shape.iter().cloned())
    }
}

impl Drop for Duplex {
    fn drop(&mut self) {
        self.listen(false);
        // Safety: as above
        unsafe {
            AudioDeviceStop(self.device, self.proc);
            AudioDeviceDestroyIOProcID(self.device, self.proc);
        }
        // one may still be on its way out
        wait(|| self.shared.call.try_borrow_mut().is_ok_and(|mut c| { c.take(); true }));
    }
}

unsafe extern "C-unwind" fn listener(_: Id, n: u32, which: NonNull<Property>, shared: *mut c_void) -> i32 {
    // Safety: `listen` gave it a `Shared`, and the system a list of `n`
    let (shared, which) = unsafe { (&*(shared as *const Shared), std::slice::from_raw_parts(which.as_ptr(), n as usize)) };
    for p in which {
        if p.mSelector == kAudioDeviceProcessorOverload { shared.late.fetch_add(1, Relaxed); } else { shared.news.store(true, Release) }
    }
    0
}

/// The buffers of a list, which are 32-bit floats: every device gives and takes them so unless somebody asks for something else.
unsafe fn buffers<'a>(list: NonNull<AudioBufferList>) -> &'a [AudioBuffer] {
    unsafe { std::slice::from_raw_parts(&raw const (*list.as_ptr()).mBuffers as *const AudioBuffer, (*list.as_ptr()).mNumberBuffers as usize) }
}

/// On the system's audio thread.
unsafe extern "C-unwind" fn callback(
    _: Id, _: NonNull<AudioTimeStamp>, input: NonNull<AudioBufferList>, in_time: NonNull<AudioTimeStamp>, output: NonNull<AudioBufferList>, out_time: NonNull<AudioTimeStamp>,
    shared: *mut c_void,
) -> i32 {
    // Safety: `open` gave it a `Shared`; the lists are the system's, and ours until this returns
    let (shared, ins, outs, it, ot) = unsafe { (&*(shared as *const Shared), buffers(input), buffers(output), in_time.as_ref(), out_time.as_ref()) };
    let mut strips: [Strip; STREAMS] = std::array::from_fn(|_| Strip { samples: &[], channels: 0 });
    for (s, b) in strips.iter_mut().zip(ins) {
        s.channels = b.mNumberChannels as usize;
        if !b.mData.is_null() { s.samples = unsafe { std::slice::from_raw_parts(b.mData as *const f32, b.mDataByteSize as usize / 4) } }
    }
    let mut to: [StripMut; STREAMS] = std::array::from_fn(|_| StripMut { samples: &mut [], channels: 0 });
    let (mut before, mut n, mut frames) = (0, 0, 0);
    for b in outs {
        let samples: &mut [f32] = if b.mData.is_null() { &mut [] } else { unsafe { std::slice::from_raw_parts_mut(b.mData as *mut f32, b.mDataByteSize as usize / 4) } };
        samples.fill(0.0);
        let channels = b.mNumberChannels as usize;
        if before < shared.skip {
            before += channels;
        } else if n < STREAMS {
            frames = frames.max(samples.len() / channels.max(1));
            to[n] = StripMut { samples, channels };
            n += 1;
        }
    }
    let timed = |t: &AudioTimeStamp| t.mFlags.contains(AudioTimeStampFlags::SampleTimeValid);
    if timed(it) && timed(ot) { shared.span.store((ot.mSampleTime - it.mSampleTime).clamp(0.0, 1e6) as u32, Relaxed) }
    if let Ok(mut call) = shared.call.try_borrow_mut() && let Some(call) = &mut *call { call(&strips[..ins.len().min(STREAMS)], &mut to[..n], frames) }
    0
}

/// The first by hand, for it uses the real devices: `cargo test -p synth-io -- --ignored silent`. Plays silence on those that have no input, and so opens none.
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn run(input: &Device, output: &Device) {
        let calls = Arc::new(AtomicU32::new(0));
        let (n, channels) = (calls.clone(), output.outputs.len());
        let mut s = Mac::new("Vintage test").open(&input.id, &output.id, 64, Box::new(move |ins, outs, frames| {
            n.fetch_add(1, Relaxed);
            assert!(ins.iter().all(|s| s.channels == 0) && frames > 0);
            assert_eq!(outs.iter().map(|o| o.channels).sum::<usize>(), channels);
        })).unwrap();
        s.start().unwrap();
        std::thread::sleep(Duration::from_secs(1));
        let (rate, frames, c) = (s.rate(), s.frames(), calls.load(Relaxed));
        println!("{} to {}: {rate} Hz, {frames} samples, {c} calls, {:?}, {} late, lost: {}", input.name, output.name, s.delay(), s.late(), s.lost());
        assert!(c as f64 > 0.8 * rate / frames as f64);
        drop(s);
        let c = calls.load(Relaxed);
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!((calls.load(Relaxed), Arc::strong_count(&calls)), (c, 1), "no call comes after the end");
    }

    #[test]
    #[ignore]
    fn silent_outputs_are_called_in_time() {
        let all = Mac::new("Vintage test").devices();
        for d in &all { println!("{}: {} in {:?}, {} out {:?}, built in: {}", d.name, d.inputs.len(), d.inputs, d.outputs.len(), d.outputs, d.built_in) }
        let outs: Vec<&Device> = all.iter().filter(|d| d.inputs.is_empty()).collect();
        for d in &outs { run(d, d) }
        if let [a, b, ..] = &outs[..] { run(a, b) }
        assert!(Mac::new("Vintage test").devices().iter().all(|d| d.name != "Vintage test"));
    }

    /// Nothing is started, so no input is opened. A computer with one device has nothing to join, and a device that somebody joined can't be joined again.
    #[test]
    fn of_two_devices_the_input_keeps_time_with_the_output() {
        let all: Vec<(String, Id)> = devices().into_iter().filter_map(|d| Some((uid(d)?, d))).filter(|(u, d)| !u.starts_with(JOINED) && number(*d, kAudioDevicePropertyTransportType, ALL) != kAudioDeviceTransportTypeAggregate).collect();
        let ins = all.iter().filter(|d| channels(d.1, IN) > 0).take(4);
        for i in ins {
            let Some(o) = all.iter().find(|d| d.1 != i.1 && channels(d.1, OUT) > 0) else { continue };
            let a = Aggregate::new("Vintage test", (&i.0, i.1), (&o.0, o.1)).unwrap();
            assert!(a.1 && a.follows(&i.0) && !a.follows(&o.0), "{} doesn't follow {}", i.0, o.0);
            // what the input takes by itself is in the joined one's two figures together, so none of it is added from elsewhere. A sample for another rate
            let takes = |d: Id| { let (l, before) = latency(d, IN); (l + before) as f64 / rate(d) };
            assert!(takes(a.0) + 1.5 / rate(a.0) > takes(i.1), "{}: {} and {}", i.0, takes(a.0), takes(i.1));
            assert_eq!(number(a.0, kAudioDevicePropertyTransportType, ALL), kAudioDeviceTransportTypeAggregate);
        }
    }

    #[test]
    fn a_system_that_never_says_yes_is_waited_for_once() {
        let (silent, since) = (AtomicBool::new(false), Instant::now());
        assert!(!confirmed(&silent, || false) && since.elapsed() >= Duration::from_secs(2));
        let since = Instant::now();
        assert!(!confirmed(&silent, || false) && since.elapsed() < Duration::from_secs(1));
        assert!(confirmed(&silent, || true) && !silent.load(Relaxed));
    }
}
