//! The time that passes. Rust's own clock stops the program in a browser: there it is the time of the picture being drawn, which the page gives to egui.

#[cfg(not(target_arch = "wasm32"))]
pub use std::time::Instant;
#[cfg(target_arch = "wasm32")]
pub use page::{Instant, set};

#[cfg(target_arch = "wasm32")]
mod page {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::time::Duration;

    static NOW: AtomicU64 = AtomicU64::new(0);
    /// In seconds.
    pub fn set(time: f64) { NOW.store((time * 1e6) as u64, Relaxed) }

    #[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
    pub struct Instant(u64);
    impl Instant {
        pub fn now() -> Self { Self(NOW.load(Relaxed)) }
        pub fn elapsed(self) -> Duration { Duration::from_micros(Self::now().0.saturating_sub(self.0)) }
    }
}
