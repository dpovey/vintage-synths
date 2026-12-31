//! What Octa-R81's controls do, from the values in the Jupiter-8's drawings (service notes, second edition). `scripts/jet_laws.py` works them out, and
//! `notes/octar81.md` says which are estimates. Sliders are 0..1 here, 0 to 10 on the panel; they give 0 to 5 V.

/// Volts for each unit of a transistor pair's tanh.
const PAIR: f32 = 0.0517;

/// From one mark on the slider to the next, 0 to 10.
fn between(marks: &[f32; 11], v: f32) -> f32 {
    let at = 10.0 * v.clamp(0.0, 1.0);
    let i = (at as usize).min(9);
    marks[i] + (marks[i + 1] - marks[i]) * (at - i as f32)
}
/// A transistor that begins to conduct, in volts.
fn conducts(volts: f32) -> f32 {
    const KNEE: f32 = 0.06;
    let x = volts / KNEE;
    if x > 30.0 { volts } else { KNEE * x.exp().ln_1p() }
}
/// Nearly every depth goes through a transistor with its base at ground, which takes 0.6 V: nothing happens below 1.2 on the slider.
pub fn through(v: f32) -> f32 {
    conducts(5.0 * v - 0.6) / 4.4
}

/// 4.7 k from the slider's wiper to its top.
fn times(v: f32) -> f32 {
    between(&[0.0, 0.245, 0.403, 0.516, 0.603, 0.674, 0.735, 0.793, 0.851, 0.916, 1.0], v)
}
pub fn attack_s(v: f32) -> f32 { 0.001 * 6000f32.powf(times(v)) }
/// Decay and release, to within 1 %.
pub fn fall_s(v: f32) -> f32 { 0.001 * 10_000f32.powf(times(v)) }
/// With KEY FOLLOW the envelopes run for a share of each cycle of a clock, which is longer for higher keys.
pub fn speed(key: f32) -> f32 {
    const CYCLE: f32 = 1.2934;
    let volts = (56.0 * (key - 60.0) / 12.0 + 405.0) / 83.0;
    let share = (volts / 7.5).clamp(0.01, 1.0) * (1.0 - (-CYCLE).exp());
    -(1.0 - share).ln() / CYCLE
}

pub fn lfo_hz(v: f32) -> f32 { 0.05 * 800f32.powf(v) }
/// Seconds until the LFO is half way in.
pub fn delay_s(v: f32) -> f32 {
    4.0 * between(&[0.0, 0.205, 0.352, 0.465, 0.557, 0.634, 0.704, 0.771, 0.838, 0.912, 1.0], v).powi(3)
}
/// Notes a second.
pub fn arp_hz(v: f32) -> f32 { 20f32.powf(v) }
/// Seconds an octave.
pub fn glide_s(v: f32) -> f32 { 2.0 * v * v }
/// Seconds until the LFO MOD button has its full effect.
pub fn rise_s(v: f32) -> f32 { 3.0 * v * v }

/// VCO MODULATOR, in semitones each way for the LFO and upwards for the envelope.
pub fn vco_lfo(v: f32) -> f32 {
    12.0 * through(between(&[0.048, 0.115, 0.172, 0.224, 0.278, 0.337, 0.406, 0.491, 0.603, 0.759, 1.0], v))
}
pub fn vco_env(v: f32) -> f32 { 36.0 * through(0.053 + 0.947 * v) }

/// Volts across the pulse width's amplifier, which is far past straight for all three.
pub const PWM_MANUAL: f32 = 0.135;
pub const PWM_LFO: f32 = 0.0667;
pub const PWM_ENV: f32 = 0.094;
/// The pulse's high part. `volts`: one of the above, moved by its source.
#[inline]
pub fn width(depth: f32, volts: f32) -> f32 { 0.5 - 0.469 / 0.989 * depth * (volts / PAIR).tanh() }

/// Octaves that VCO-2's wave moves VCO-1 by, for `volts` from its shaper and CROSS MOD's `depth`: 3 at 5 on the slider from the top of a square.
#[inline]
pub fn cross(depth: f32, volts: f32) -> f32 { 12.3 * depth * (volts * CROSS).tanh() }
const CROSS: f32 = 330.0 / 100_330.0 / PAIR;

/// SOURCE MIX: the levels of VCO-1 and VCO-2.
pub fn mix(v: f32) -> [f32; 2] {
    [
        between(&[1.0, 0.937, 0.874, 0.810, 0.745, 0.674, 0.543, 0.357, 0.170, 0.005, 0.0], v),
        between(&[0.0, 0.025, 0.193, 0.364, 0.536, 0.687, 0.761, 0.823, 0.883, 0.942, 1.0], v),
    ]
}
/// The mixer's amplifiers: 100 k into 470 ohms. A wave of 0 to 10 V comes out 10 V high, and bent.
#[inline]
pub fn mixer(volts: f32) -> f32 { (volts * FOOT).tanh() * (10.0 / 0.7175) }
const FOOT: f32 = 470.0 / 100_470.0 / PAIR;
/// What `mixer` gives on average for a wave that is as long at each height from 0 to 10 V.
pub const MIXER_MEAN: f32 = 5.596;
/// The voice's last amplifier, which is the same one. In volts, and as much out as in when quiet.
#[inline]
pub fn amplifier(volts: f32) -> f32 { (volts * FOOT).tanh() / FOOT }
/// How far open it is. The envelope reaches 10 V and loses 0.6.
#[inline]
pub fn loudness(envelope: f32) -> f32 { conducts(10.0 * envelope - 0.6) / 9.4 }

/// A sine from a triangle by two diodes: third harmonic 32.5 dB down.
#[inline]
pub fn sine(t: f32) -> f32 {
    let u = t * t;
    t * (1.5872 + u * (0.2835 + u * (-3.6624 + u * (4.6543 - 1.8676 * u))))
}

/// The high-pass. It rests a little above 0, so that it lets no steady voltage by.
pub fn high_hz(v: f32) -> f32 {
    let amps = conducts(5.0 * v - 0.6 + 14.4e-6 * 22e3) / 22e3;
    (amps / PAIR * 470.0 / 150_470.0 / (std::f32::consts::TAU * 680e-12)).max(3.0)
}
/// Octaves from CUTOFF at 0 to 10.
const REACH: f32 = 8.97;
/// Octaves above `LOWEST_HZ`.
pub fn cutoff(v: f32) -> f32 { REACH * v }
pub const LOWEST_HZ: f32 = 36.76;
pub fn cutoff_hz(v: f32) -> f32 { LOWEST_HZ * cutoff(v).exp2() }
/// How much goes round at RESONANCE 10: a knock rings, and its swings fall from 8 to 2 as the notes ask.
pub const RESONANCE: f32 = 3.74;
/// Octaves at 10.
pub const VCF_ENV: f32 = 6.0;
pub const VCF_LFO: f32 = 1.8;
/// 100 % at 7.5.
pub const FOLLOW: f32 = 1.397;
/// 150 k into 470 ohms, for 10 V.
#[inline]
pub fn vcf_env(envelope: f32) -> f32 { (0.604 * envelope).tanh() / 0.5399 }
/// Octaves from middle C, through 68 k into 470 ohms.
#[inline]
pub fn follow(octaves: f32) -> f32 { (0.1328 * octaves).tanh() / 0.1328 }

/// VCA LFO MOD, how far down the LFO takes the level at each of the switch's places.
pub const TREMOLO: [f32; 4] = [0.0, 0.234, 0.533, 1.0];

/// The levels of the lower and the upper half with BALANCE at -1..1.
pub fn balance(at: f32) -> [f32; 2] { [1.0 - at.max(0.0), 1.0 + at.min(0.0)] }

#[cfg(test)]
mod tests {
    use super::*;

    fn near(what: &str, got: f32, want: f32, share: f32) {
        assert!((got / want - 1.0).abs() < share, "{what}: {got}, {want} wanted");
    }
    #[test]
    fn the_ranges_of_the_service_notes() {
        near("CUTOFF 10", cutoff_hz(1.0), 18350.0, 0.01);
        near("CUTOFF 4", cutoff_hz(0.4), 442.0, 0.01);
        near("attack", attack_s(1.0) / attack_s(0.0), 6000.0, 0.01);
        near("decay", fall_s(1.0), 10.0, 0.01);
        for (v, hz) in [(0.1, 140.0), (0.2, 461.0), (0.5, 1425.0), (1.0, 3032.0)] { near("HPF", high_hz(v), hz, 0.02) }
        near("LFO", lfo_hz(0.0), 0.05, 0.01);
        near("LFO", lfo_hz(1.0), 40.0, 0.01);
        near("LFO delay", delay_s(1.0), 4.0, 0.01);
        near("arpeggio", arp_hz(1.0), 20.0, 0.01);
        near("CROSS MOD at 5, from a square's top", cross(through(0.5), 10.0), 3.0, 0.01);
        near("VCO ENV MOD", vco_env(1.0), 36.0, 0.01);
        near("VCO LFO MOD", vco_lfo(1.0), 12.0, 0.01);
        near("key follow at 7.5", FOLLOW * through(0.75), 1.0, 0.01);
        // 30 us of the pulse at C in the 2' range
        near("PULSE WIDTH", width(1.0, PWM_MANUAL) / 1046.5, 30e-6, 0.03);
        for (key, share) in [(36.0, 0.32), (60.0, 0.49), (96.0, 0.85)] { near("ENV KEY FOLLOW", speed(key), share, 0.02) }
    }
    #[test]
    fn full_is_full() {
        for (what, got) in [("depth", through(1.0)), ("sine", sine(1.0)), ("loudness", loudness(1.0)), ("envelope", vcf_env(1.0)), ("mixer", mixer(10.0) / 10.0)] {
            near(what, got, 1.0, 0.006);
        }
        assert!(through(0.0) < 1e-5 && loudness(0.0) < 1e-5 && vco_lfo(0.0) < 0.01);
        let mean = (0..1000).map(|i| mixer((i as f32 + 0.5) / 100.0)).sum::<f32>() / 1000.0;
        near("mean", mean, MIXER_MEAN, 0.005);
        assert_eq!((balance(0.0), balance(-1.0), balance(1.0)), ([1.0; 2], [1.0, 0.0], [0.0, 1.0]));
    }
}
