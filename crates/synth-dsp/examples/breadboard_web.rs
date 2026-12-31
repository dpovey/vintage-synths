//! The same circuits as WebAssembly, for `scripts/breadboard_web.mjs`, which measures them against the page's own solver. A circuit comes as text, one `name + kind value nets`
//! for each part; without any it is the Rat's.
use std::cell::RefCell;
use synth_dsp::{
    breadboard::{Board, List, Player, read_changes},
    fx::rat,
};

const ROOM: usize = 1 << 16;
enum Playing {
    Mono(Board<1>, Player<1>),
    Stereo(Board<2>, Player<2>),
}
struct Page {
    /// Text comes in here.
    text: Vec<u8>,
    /// Volts go in here, and what comes out replaces them.
    wave: Vec<f64>,
    playing: Option<Playing>,
}
thread_local!(static PAGE: RefCell<Page> = RefCell::new(Page { text: vec![0; ROOM], wave: vec![0.0; ROOM], playing: None }));
fn page<T>(f: impl FnOnce(&mut Page) -> T) -> T {
    PAGE.with(|p| f(&mut p.borrow_mut()))
}

#[unsafe(no_mangle)]
pub extern "C" fn text() -> *mut u8 {
    page(|p| p.text.as_mut_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn wave() -> *mut f64 {
    page(|p| p.wave.as_mut_ptr())
}
/// A circuit from the text, between the nets `in` and `out`; or the Rat, in stereo, by the code written for it or by lists. Gives the sums of a step, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn make(length: usize, rate: f64, by_code: bool) -> f64 {
    page(|p| {
        let (playing, report) = if length == 0 {
            let (mut board, player) = Board::new(rat::parts(), &[0.15; 2], rate, by_code.then_some(rat::WRITTEN), false).ok()?;
            let report = board.set(vec![]).ok()?;
            (Playing::Stereo(board, player), report)
        } else {
            let mut list = List { parts: vec![], input: "in".into(), output: "out".into() };
            let (parts, lost) = read_changes(std::str::from_utf8(&p.text[..length]).ok()?, &list);
            if !lost.is_empty() { return None }
            list.parts = List::of(parts);
            let (mut board, player) = Board::new(list, &[], rate, None, false).ok()?;
            let report = board.set(vec![]).ok()?;
            (Playing::Mono(board, player), report)
        };
        p.playing = Some(playing);
        Some(report.sums)
    }).unwrap_or(0.0)
}
/// Builds what the text changes, and gives whether it can be played.
#[unsafe(no_mangle)]
pub extern "C" fn change(length: usize) -> bool {
    page(|p| {
        let text = std::str::from_utf8(&p.text[..length]).unwrap_or("");
        match &mut p.playing {
            Some(Playing::Mono(b, _)) => b.set(read_changes(text, b.stock()).0).is_ok(),
            Some(Playing::Stereo(b, _)) => b.set(read_changes(text, b.stock()).0).is_ok(),
            None => false,
        }
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn play(steps: usize) {
    page(|Page { wave, playing, .. }| {
        let wave = &mut wave[..steps];
        match playing {
            Some(Playing::Mono(_, p)) => { p.begin(); for x in wave { [*x] = p.process([*x]) } }
            Some(Playing::Stereo(_, p)) => { p.begin(); for x in wave { [*x, _] = p.process([*x; 2]) } }
            None => {}
        }
    })
}
