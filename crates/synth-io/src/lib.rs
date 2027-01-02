//! Sound in and out for a program of ours that hears something: the devices there are, and one stream with input and output together. Core Audio is behind it on a
//! Mac (`mac.rs`), WASAPI on Windows (`windows.rs`) or an interface's ASIO driver (`asio.rs`), and a made-up system in tests (`made_up.rs`). The pedalboard plays through it, and the app when a
//! vocoder is on. What only plays has less to keep in step, and the app uses `cpal` for it.

#[cfg(any(windows, test))]
pub mod asio;
pub mod follow;
#[cfg(target_os = "macos")]
pub mod mac;
pub mod made_up;
#[cfg(any(windows, test))]
mod number;
#[cfg(windows)]
pub mod windows;

/// Something to plug into, or out of, or both.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    /// Stays the same over restarts.
    pub id: String,
    pub name: String,
    /// The thing with a plug that it belongs to. On Windows an interface's input and its output are two devices of one unit; on a Mac each device is its own.
    pub unit: String,
    /// A name for each channel, empty where the device gives none.
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    /// The computer's own microphone or loudspeakers.
    pub built_in: bool,
    /// It goes with no other device: its driver gives both ways at once (ASIO).
    pub whole: bool,
    /// Its channels are a guess until it has been opened.
    pub unread: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Allowed {
    Yes,
    No,
    /// Nobody has been asked.
    Unasked,
}

/// Samples from the string to the speaker, by what adds them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Delay {
    /// What the device or its driver says of itself.
    pub input: u32,
    pub output: u32,
    /// Both blocks.
    pub blocks: u32,
}

/// Channels of one stream, one sample of each in turn.
pub struct Strip<'a> {
    pub samples: &'a [f32],
    pub channels: usize,
}
pub struct StripMut<'a> {
    pub samples: &'a mut [f32],
    pub channels: usize,
}

/// The audio thread's call: the inputs, the outputs to fill, and how many samples each has.
pub type Call = Box<dyn FnMut(&[Strip], &mut [StripMut], usize) + Send>;

/// A stream. Dropping it ends it; its call is not running any more after that.
pub trait Stream {
    fn rate(&self) -> f64;
    fn frames(&self) -> u32;
    fn delay(&self) -> Delay;
    /// Blocks that came too late, since the start.
    fn late(&self) -> u32;
    fn start(&mut self) -> Result<(), String>;
    /// It has ended by itself, or no longer is what it was: unplugged, or at another rate.
    fn lost(&self) -> bool;
    /// Whether the system says that two devices keep time with each other. If not, the input may come later and later.
    fn in_step(&self) -> bool {
        true
    }
    /// Whether the driver has a window with settings of its own.
    fn has_panel(&self) -> bool {
        false
    }
    fn show_panel(&self) {}
}

pub trait System {
    fn devices(&self) -> Vec<Device>;
    /// Whether a device may have come or gone since this was last asked.
    fn changed(&self) -> bool;
    fn allowed(&self) -> Allowed;
    /// Shows the system's question, if it was never answered.
    fn ask(&self);
    /// Opens the page of the system's settings where a refusal is taken back.
    fn show_setting(&self) {}
    /// These two may be one device. The block is as near to `frames` as they allow.
    fn open(&self, input: &str, output: &str, frames: u32, call: Call) -> Result<Box<dyn Stream>, String>;
}

/// The computer's own system, for the program of this name.
pub fn real(name: &'static str) -> Option<Box<dyn System>> {
    let _ = name; // only a Mac shows it
    #[cfg(target_os = "macos")]
    return Some(Box::new(mac::Mac::new(name)));
    #[cfg(windows)]
    return Some(Box::new(windows::Windows::new()));
    #[cfg(not(any(target_os = "macos", windows)))]
    return None;
}

/// How the id of two devices joined by a program of ours begins. Only that program sees them, and nobody is to choose one.
pub const JOINED: &str = "dev.dpvy.joined.";

/// The channel with this number over all strips, as (strip, place in it).
pub fn find(channels: impl Iterator<Item = usize>, number: u32) -> Option<(usize, usize)> {
    let mut left = number as usize;
    for (i, c) in channels.enumerate() {
        if left < c { return Some((i, left)) }
        left -= c;
    }
    None
}
