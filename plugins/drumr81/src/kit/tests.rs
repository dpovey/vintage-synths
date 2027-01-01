use super::*;
use synth_dsp::bench::{self, Job, code_is_current_for};

#[test]
fn the_code_is_that_of_the_circuits() {
    macro_rules! current { ($($name:literal $from:literal $make:expr;)*) => { $(code_is_current_for(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/code/", $name, ".rs"), $from, [$make].map(|m| move |sr| m(sr).steps));)* } }
    current! {
        "trigger" "../voices.rs" voices::trigger;
        "bass" "../voices.rs" voices::bass;
        "snare" "../voices.rs" voices::snare;
        "swell" "../voices.rs" voices::swell;
        "toms" "../voices.rs" voices::toms;
        "cymbal" "../voices.rs" voices::cymbal;
        "hats" "../voices.rs" voices::hats;
        "mixer" "../mixer.rs" mixer::mixer;
    }
}

impl Kit {
    /// Solved as if all sounded, without a stroke.
    fn wake(&mut self) {
        for l in &mut self.life { (l.awake, l.quiet) = (true, 0) }
        self.awake = true;
    }
}
/// One stroke for `scripts/drumr81_circuits.py`, after `before` samples. Without the script this does nothing.
#[test]
fn plays_for_a_script() {
    bench::play(|job: &Job| {
        let mut kit = Kit::new(job.rate as f32);
        let (d, before, accent) = (Drum::ALL[job.knob("voice") as usize], job.knob("before") as usize, job.knob("accent"));
        let own = job.knob("own") > 0.0;
        let every = job.knob("ticks");
        let mut k = [job.knob("up") as f32; KNOBS];
        k[VOICES] = job.knob("volume") as f32;
        let mut i = 0usize;
        kit.tone = (!own).then_some(0.0);
        move |x| {
            if !own { kit.tone = Some(x) }
            if i < before { kit.wake() }
            if i == before {
                let [plain, loud] = kit.trigger(0.5);
                for l in &mut kit.life { *l = STILL }
                kit.hit(d, if accent > 0.0 { loud } else { plain }, 1.0);
            }
            if every > 0.0 && (i as f64 % every) < 1.0 { kit.tick() }
            i += 1;
            kit.next(&k) as f64
        }
    });
}
