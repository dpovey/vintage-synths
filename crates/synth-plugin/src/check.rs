//! What every synth has to do, whatever it sounds like: tested in each plug-in by `Synth::check_panel_and_presets`.

use super::*;

const RATE: f32 = 48000.0;

impl<I: Instrument> Synth<I> {
    /// As a host has it, and not on a test's stack, which has room for two of the largest.
    fn ready() -> Box<Self> {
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

    /// After a host's reset nothing is heard of what was played, and the next note is a new engine's first: with every patch, and with the wheels, the
    /// pressure and the pedal where the player has them.
    pub(super) fn check_reset() {
        let mut s = Self::ready();
        for (n, p) in s.library.clone().all().iter().enumerate() {
            let set = |s: &mut Self| {
                for i in 0..s.ptrs.len() {
                    // Safety: see `Send` above
                    let (host, plain) = unsafe { (s.ptrs[i].unmodulated_normalized_value(), p.values.iter().find(|v| v.0 == s.ids[i])) };
                    let to = plain.map_or(host, |v| unsafe { s.ptrs[i].preview_normalized(v.1) });
                    s.shared.drive(i, to, host);
                }
                s.params.cables.0.set(&p.cables);
                if let Some(r) = p.sequence.clone().or_else(|| s.shared.empty(false)) { s.shared.play_back(&r) }
                if let Some(names) = &p.sounds { s.shared.take_sounds(names) }
            };
            set(&mut s);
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
