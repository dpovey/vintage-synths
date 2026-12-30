//! A synth's engine as a browser's audio thread calls it: plain functions and places in memory, so that it needs nothing from the page.
#![cfg(target_arch = "wasm32")]

use std::cell::UnsafeCell;
use synth_plugin::apart::{Message, Plays, REPORT, RUN};

mod which;

/// How many messages go across at a time.
const MESSAGES: usize = 1024;

struct Engine {
    player: Option<Box<dyn Plays>>,
    left: [f32; RUN],
    right: [f32; RUN],
    messages: [Message; MESSAGES],
    report: [u32; REPORT],
    /// For the panel, which hasn't got them yet.
    news: Vec<Message>,
}
struct Only(UnsafeCell<Engine>);
// Safety: a module without threads
unsafe impl Sync for Only {}
static ENGINE: Only = Only(UnsafeCell::new(Engine {
    player: None, left: [0.0; RUN], right: [0.0; RUN], messages: [[0; 4]; MESSAGES], report: [0; REPORT], news: Vec::new(),
}));
/// Safety: the page calls one function at a time, and none of them calls another.
#[allow(static_mut_refs)]
fn engine() -> &'static mut Engine { unsafe { &mut *ENGINE.0.get() } }

/// Whether there is a synth at this sample rate.
#[unsafe(no_mangle)]
pub extern "C" fn start(sample_rate: f32) -> bool {
    let e = engine();
    e.player = (which::halves().player)(sample_rate);
    e.player.is_some()
}
#[unsafe(no_mangle)]
pub extern "C" fn left() -> *const f32 { engine().left.as_ptr() }
#[unsafe(no_mangle)]
pub extern "C" fn right() -> *const f32 { engine().right.as_ptr() }
#[unsafe(no_mangle)]
pub extern "C" fn messages() -> *mut Message { engine().messages.as_mut_ptr() }
#[unsafe(no_mangle)]
pub extern "C" fn most_messages() -> usize { MESSAGES }
#[unsafe(no_mangle)]
pub extern "C" fn hear(n: usize) {
    let Engine { player: Some(p), messages, .. } = engine() else { return };
    for m in &messages[..n.min(MESSAGES)] { p.hear(*m) }
}
#[unsafe(no_mangle)]
pub extern "C" fn render(n: usize) {
    let Engine { player: Some(p), left, right, .. } = engine() else { return };
    let n = n.min(RUN);
    p.render(&mut left[..n], &mut right[..n]);
}
#[unsafe(no_mangle)]
pub extern "C" fn report() -> *const u32 {
    let e = engine();
    if let Some(p) = &e.player { p.report(&mut e.report) }
    e.report.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn report_length() -> usize { REPORT }
/// Puts what the panel is to hear in `messages`, and says how many there are. To be asked until there are none.
#[unsafe(no_mangle)]
pub extern "C" fn tell() -> usize {
    let Engine { player: Some(p), messages, news, .. } = engine() else { return 0 };
    if news.is_empty() { p.news(&mut |m| news.push(m)) }
    let n = news.len().min(MESSAGES);
    for (to, m) in messages.iter_mut().zip(news.drain(..n)) { *to = m }
    n
}
