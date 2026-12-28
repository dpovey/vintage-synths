//! Alone in its binary, because it counts every allocation of its thread.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use synth_dsp::fx::{Slot, every};

thread_local!(static COUNT: Cell<usize> = const { Cell::new(0) });
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

#[test]
fn effects_neither_allocate_nor_free_while_they_run() {
    for info in every() {
        let mut s = Slot::new(info, 48000.0);
        let settings: Vec<Vec<f32>> = [0.0, 1.0].iter().map(|t| info.knobs.iter().map(|k| k.min + t * (k.max - k.min)).collect()).collect();
        let (mut l, mut r) = ([0.1; 512], [0.1; 512]);
        let before = COUNT.get();
        for i in 0..600 {
            s.process(i % 50 < 40, &settings[i / 7 % 2], &mut l, &mut r);
            if i == 300 { s.clear() }
            (l, r) = ([if i < 400 { 0.1 } else { 0.0 }; 512], [0.1; 512]);
        }
        assert_eq!(COUNT.get(), before, "{}", info.name);
    }
}
