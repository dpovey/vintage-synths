//! What every synth has to do, whatever it sounds like: tested in each plug-in by `Synth::check_panel_and_presets`.

use super::*;
use std::collections::VecDeque;

const RATE: f32 = 48000.0;

/// In kB: what a thread has on macOS unless its maker asks for more. As tested, Drum-K66 needs the most, about 320 (F-2024).
const SMALL: usize = 512;
/// Runs it on a small stack. One that is too small ends the test with a message that names the plug-in.
pub(crate) fn on_a_small_stack(name: &str, run: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().name(format!("{name} on {SMALL} kB")).stack_size(SMALL << 10).spawn(run).unwrap().join().unwrap();
}

impl<I: Instrument> Synth<I> {
    /// As a host has it, and not on a test's stack, which has room for two of the largest.
    pub(super) fn ready() -> Box<Self> {
        let mut s = Box::new(Self::default());
        s.engine = I::Engine::new(RATE);
        s
    }
    /// Has the engine play `seconds` with the patch as it stands. An instrument that hears gets a rough tone of this level.
    fn play_to(&mut self, level: f32, seconds: f32) -> Vec<f32> {
        let patch = self.patch();
        let mut out = Vec::new();
        for _ in 0..(seconds * RATE) as usize / BLOCK {
            self.connect(&Transport::default());
            if I::INPUTS != Inputs::None {
                let x: [f32; BLOCK] = std::array::from_fn(|i| if (out.len() / 2 + i) % 240 < 90 { level } else { -0.5 * level });
                self.engine.hear(&x, &x);
            }
            let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
            self.engine.render(&patch, &mut l, &mut r);
            out.extend(l.into_iter().chain(r));
        }
        out
    }
    fn play(&mut self, seconds: f32) -> Vec<f32> { self.play_to(0.4, seconds) }
    /// A chord, of which one key is let go.
    fn phrase(&mut self) -> Vec<f32> {
        let patch = self.patch();
        self.connect(&Transport::default());
        for (key, velocity) in [(48, 0.8), (52, 0.7), (55, 0.4)] { self.engine.note_on(key, velocity, &patch) }
        let mut out = self.play(0.06);
        let patch = self.patch();
        self.engine.note_off(55, &patch);
        out.extend(self.play(0.03));
        out
    }

    /// Made, given a sound, set to another rate, and played live and ahead of time.
    pub(super) fn check_stack() {
        on_a_small_stack(I::NAME, || {
            let mut s = Box::new(Self::default());
            let all = s.library.clone();
            for (sr, ahead) in [(RATE, false), (44_100.0, true)] {
                s.engine = I::Engine::new(sr);
                s.engine.ahead(ahead);
                s.chain = effects::Chain::new(sr);
                s.put(all.all().last().unwrap());
                let keys = [36, 48, 60].map(|note| NoteEvent::NoteOn { timing: 0, voice_id: None, channel: 0, note, velocity: 0.8 });
                s.through([&[0.1; 200]; 2], keys);
            }
        });
    }

    /// CLAP's note-off for any key lets go of all of them, as MIDI's "all notes off" does. (A drum that was struck sounds on after both.)
    pub(super) fn check_every_key() {
        let after = |off: NoteEvent<()>| {
            let mut s = Self::ready();
            let patch = s.patch();
            for note in [48, 60, 200] { s.event(NoteEvent::NoteOn { timing: 0, voice_id: None, channel: 0, note, velocity: 0.8 }, &patch) }
            s.play(0.01);
            s.event(off, &patch);
            let out = s.play(0.02);
            (s.engine.sounding(), s.told.sounding, out)
        };
        let all = after(NoteEvent::MidiCC { timing: 0, channel: 0, cc: 123, value: 0.0 });
        assert!(all == after(NoteEvent::NoteOff { timing: 0, voice_id: None, channel: 0, note: 0xff, velocity: 0.0 }), "{}: keys are held", I::NAME);
        assert!(all == after(NoteEvent::Choke { timing: 0, voice_id: None, channel: 0, note: 0xff }), "{}: keys are held", I::NAME);
    }

    /// As a host calls it, in mono or stereo: these sounds into the main input and the side chain, where the synth has them, and these events at the first sample.
    pub(super) fn through(&mut self, into: [&[f32]; 2], events: impl IntoIterator<Item = NoteEvent<()>>) -> Vec<f32> {
        let mut events = VecDeque::from_iter(events);
        let transport = nih_plug::prelude::Transport::new(RATE);
        let (mut main, mut side) = ([0; 2].map(|_| into[0].to_vec()), into[1].to_vec());
        self.channels_in = if I::INPUTS == Inputs::None { 0 } else { 2 };
        for at in (0..side.len()).step_by(100) {
            let end = (at + 100).min(side.len());
            let (mut buffer, mut beside) = (Buffer::default(), Buffer::default());
            let [l, r] = &mut main;
            // Safety: the slices are as long as said, and outlive the buffers
            unsafe {
                buffer.set_slices(end - at, |s| *s = vec![&mut l[at..end], &mut r[at..end]]);
                beside.set_slices(end - at, |s| *s = vec![&mut side[at..end]]);
            }
            let inputs = if I::INPUTS == Inputs::MainAndSide { std::slice::from_mut(&mut beside) } else { &mut [] };
            self.process(&mut buffer, &mut AuxiliaryBuffers { inputs, outputs: &mut [] }, &mut apart::Host { events: &mut events, transport: &transport });
        }
        main.concat()
    }

    /// Whatever another plug-in or the host sends, a synth with an input goes on as if that had been silence; and a note isn't struck harder than a key can be.
    pub(super) fn check_door() {
        let on = |velocity| NoteEvent::NoteOn { timing: 0, voice_id: None, channel: 0, note: 60, velocity };
        let silence = [0.0; 1200];
        let hard = Self::ready().through([&silence; 2], [on(1.0)]);
        assert!(hard == Self::ready().through([&silence; 2], [on(1e30)]), "{}: a velocity of 1e30 is more than 1", I::NAME);
        if I::INPUTS == Inputs::None { return }
        let odd = [f32::NAN, f32::INFINITY, -1e30, f32::NEG_INFINITY, 1e30];
        let all = Self::default().library.clone();
        let mut heard = false;
        for p in all.all().iter() {
            let play = |odd: [f32; 5], level: f32| {
                let mut s = Self::ready();
                s.put(p);
                let sound: Vec<f32> = (0..4800).map(|i| match i {
                    // one sample of each, and then nothing else for 10 ms
                    700..=1100 if i % 100 == 0 => odd[i / 100 - 7],
                    2000..2500 => odd[i % 5],
                    _ => level * (i as f32 * 0.05).sin(),
                }).collect();
                s.through([&sound; 2], [on(0.8)])
            };
            let good = play([0.0; 5], 0.3);
            assert!(good == play(odd, 0.3), "{}, {}: a bad sample stays in it", I::NAME, p.name);
            heard |= good != play([0.0; 5], 0.0);
        }
        assert!(heard, "{}: no patch lets its input be heard", I::NAME);
    }

    /// Everything as a patch has it.
    pub(super) fn put(&mut self, p: &Preset) {
        for i in 0..self.ptrs.len() {
            // Safety: see `Send` above
            let (host, plain) = unsafe { (self.ptrs[i].unmodulated_normalized_value(), p.values.iter().find(|v| v.0 == self.ids[i])) };
            let to = plain.map_or(host, |v| unsafe { self.ptrs[i].preview_normalized(v.1) });
            self.shared.drive(i, to, host);
        }
        self.params.cables.0.set(&p.cables);
        if let Some(r) = p.sequence.clone().or_else(|| self.shared.empty(false)) { self.shared.play_back(&r) }
        if let Some(names) = &p.sounds { self.shared.take_sounds(names) }
    }
    /// Every setting elsewhere: half its way from where it is.
    fn upset(&mut self) {
        for i in 0..self.ptrs.len() {
            let host = unsafe { self.ptrs[i].unmodulated_normalized_value() };
            let now = self.shared.playing(i, host);
            self.shared.drive(i, if now < 0.5 { now + 0.5 } else { now - 0.5 }, host);
        }
    }

    /// After a host's reset nothing is heard of what was played, and the next note is a new engine's first: with every patch, and with the wheels, the
    /// pressure and the pedal where the player has them.
    pub(super) fn check_reset() {
        let mut s = Self::ready();
        for (n, p) in s.library.clone().all().iter().enumerate() {
            s.put(p);
            let new = |s: &mut Self| {
                s.engine = I::Engine::new(RATE);
                s.engine.bend(0.3);
                s.engine.wheel(0.5);
                for e in [Expression::Breath, Expression::Foot, Expression::Pressure] { s.engine.express(e, 0.4) }
                s.connect(&Transport::default());
                let patch = s.patch();
                s.engine.pedal(n % 2 == 1, &patch);
            };
            new(&mut s);
            let first = s.phrase();
            // what glides to a setting is still on its way when the patch comes back
            s.upset();
            s.phrase();
            s.put(p);
            <Self as Plugin>::reset(&mut s);
            let far = |a: &[f32], b: &[f32]| a.iter().zip(b).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            let off = far(&s.phrase(), &first);
            // -140 dB: a circuit that is solved in steps comes back to its rest only as near as it was to begin with
            assert!(off < 1e-7, "{}, {}: the next note after a reset is {off:e} off a new one's first", I::NAME, p.name);
            <Self as Plugin>::reset(&mut s);
            let rest = s.play_to(0.0, 0.05);
            if rest.iter().any(|x| *x != 0.0) {
                // a frequency shifter's carrier leaks into silence, also a new one's
                new(&mut s);
                let off = far(&rest, &s.play_to(0.0, 0.05));
                assert!(off < 1e-7, "{}, {}: {off:e} is heard after a reset", I::NAME, p.name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use synth_panel::{FRAMED, Panel};

    /// Every key sounds the same but for 13 and 14, which break it for good: in what is heard, and in its part alone.
    #[derive(Default)]
    struct Fragile { keys: u128, broken: [bool; 2], part: [f32; BLOCK] }
    impl Engine for Fragile {
        type Patch = ();
        fn new(_: f32) -> Self { Self::default() }
        fn note_on(&mut self, note: u8, _: f32, _: &()) {
            self.keys |= 1 << note;
            self.broken = [self.broken[0] || note == 13, self.broken[1] || note == 14];
        }
        fn note_off(&mut self, note: u8, _: &()) { self.keys &= !(1 << note) }
        fn pedal(&mut self, _: bool, _: &()) {}
        fn bend(&mut self, _: f32) {}
        fn wheel(&mut self, _: f32) {}
        fn all_off(&mut self) { self.keys = 0 }
        fn reset(&mut self) { *self = Self::default() }
        fn render(&mut self, _: &(), left: &mut [f32], right: &mut [f32]) {
            let level = [0.0, 0.25][(self.keys != 0) as usize];
            left.fill(if self.broken[0] { f32::NAN } else { level });
            right.fill(level);
            self.part.fill(if self.broken[1] { f32::INFINITY } else { level });
        }
        fn part(&self, _: usize) -> &[f32] { &self.part }
        fn sounding(&self) -> u128 { self.keys }
        fn silent(&self) -> bool { self.keys == 0 }
    }
    #[derive(Params, Default)]
    struct Nothing {}
    struct Breaks;
    impl Instrument for Breaks {
        const NAME: &'static str = "Breaks";
        const CLAP_ID: &'static str = "";
        const DESCRIPTION: &'static str = "";
        const IDS: &'static [&'static str] = &[];
        const PATCHES: &'static str = "[]";
        const FADERS: &'static [usize] = &[];
        const KNOBS: &'static [usize] = &[];
        const OUTPUTS: &'static [&'static str] = &["Part"];
        type Params = Nothing;
        type Engine = Fragile;
        fn panel() -> Panel { Panel { name: "", tagline: "", size: (100, 100), style: FRAMED, rows: Vec::new() } }
        fn patch(_: &mut dyn FnMut(usize) -> f32) {}
    }
    fn on(note: u8, voice_id: Option<i32>) -> NoteEvent<()> {
        NoteEvent::NoteOn { timing: 0, voice_id, channel: 0, note, velocity: 0.8 }
    }

    /// It is silent for a block at most, and plays the next note.
    #[test]
    fn a_synth_that_breaks_starts_anew() {
        for (key, parts) in [(13, 0), (13, 1), (14, 1)] {
            let mut s = Synth::<Breaks>::ready();
            let song = Transport::default();
            let (mut l, mut r) = ([1.0; BLOCK], [1.0; BLOCK]);
            s.event(on(key, None), &());
            assert!(!s.sound(&(), &song, parts, &mut l, &mut r));
            assert!(l == [0.0; BLOCK] && r == l && s.told.sounding == 0);
            s.event(on(60, None), &());
            assert!(s.sound(&(), &song, parts, &mut l, &mut r));
            assert!(l == [0.25; BLOCK] && r == l);
        }
        // what nobody hears breaks nothing
        let mut s = Synth::<Breaks>::ready();
        assert!(s.through([&[0.0; 200]; 2], [on(14, None)]) == [0.25; 400]);
    }

    /// CLAP may name a note by its number alone, with -1 for the key.
    #[test]
    fn a_note_off_with_a_number_ends_that_note_only() {
        let after = |voice_id| {
            let mut s = Synth::<Breaks>::ready();
            for (key, id) in [(60, 7), (64, 8), (67, 9)] { s.event(on(key, Some(id)), &()) }
            // struck again under another number: the old one means nothing now
            s.event(on(67, Some(10)), &());
            s.event(NoteEvent::NoteOff { timing: 0, voice_id, channel: 0, note: 0xff, velocity: 0.0 }, &());
            s.engine.keys
        };
        assert_eq!([after(Some(8)), after(Some(9)), after(None)], [1 << 60 | 1 << 67, 1 << 60 | 1 << 64 | 1 << 67, 0]);
    }

    #[test]
    fn pressure_is_at_most_1() {
        let mut s = Synth::<Breaks>::ready();
        for pressure in [1e30, -1e30] {
            s.event(NoteEvent::PolyPressure { timing: 0, voice_id: None, channel: 0, note: 60, pressure }, &());
            assert_eq!(s.shared.pressures()[60], if pressure > 0.0 { 1.0 } else { 0.0 });
        }
    }
}
