//! Our own presets, written for this synth (MIT like the code). Anything not listed is at its default.
use synth_panel::Preset;

pub const PRESETS: &[Preset] = &[
    Preset { name: "Init", values: &[] },
    Preset { name: "Broad Brass", values: &[
        ("b_fine", 0.1), ("cutoff", 0.4), ("resonance", 0.12), ("env_amt", 0.55), ("f_attack", 0.07), ("f_decay", 0.9),
        ("f_sustain", 0.55), ("f_release", 0.25), ("attack", 0.03), ("decay", 0.8), ("sustain", 0.9), ("release", 0.25),
        ("vel_filter", 1.0), ("track", 1.0),
    ] },
    Preset { name: "Slow Strings", values: &[
        ("volume", 0.68),
        ("a_pulse", 1.0), ("a_saw", 0.0), ("b_freq", 12.0), ("b_fine", 0.08), ("mix_b", 0.5), ("lfo_rate", 0.7), ("lfo_amt", 0.45),
        ("wheel_a", 0.0), ("wheel_b", 0.0), ("wheel_width_a", 1.0), ("cutoff", 0.62), ("env_amt", 0.1), ("attack", 0.6),
        ("release", 1.4), ("sustain", 1.0), ("vintage", 0.5), ("spread", 0.6), ("voices", 1.0),
    ] },
    Preset { name: "Sync Tear", values: &[
        ("volume", 0.9),
        ("sync", 1.0), ("a_freq", 5.0), ("mix_b", 0.0), ("pm_env", 0.62), ("pm_freq", 1.0), ("cutoff", 0.75), ("env_amt", 0.1),
        ("f_attack", 0.004), ("f_decay", 1.6), ("f_sustain", 0.1), ("sustain", 0.9), ("unison", 1.0), ("detune", 0.2), ("glide", 0.06),
    ] },
    Preset { name: "Struck Metal", values: &[
        ("volume", 0.9),
        ("a_saw", 0.0), ("a_pulse", 1.0), ("b_saw", 0.0), ("b_tri", 1.0), ("b_freq", 19.0), ("b_fine", 0.35), ("mix_b", 0.15),
        ("pm_b", 0.55), ("pm_freq", 1.0), ("cutoff", 0.55), ("env_amt", 0.3), ("f_decay", 1.8), ("f_sustain", 0.0), ("decay", 3.0),
        ("sustain", 0.0), ("release", 2.0), ("f_release", 2.0), ("track", 2.0),
    ] },
    Preset { name: "Growl Bass", values: &[
        ("a_freq", -12.0), ("b_freq", -12.0), ("b_saw", 1.0), ("b_fine", 0.05), ("mix_a", 1.0), ("mix_b", 1.0), ("pm_b", 0.3), ("pm_filter", 1.0),
        ("cutoff", 0.3), ("resonance", 0.35), ("env_amt", 0.42), ("f_decay", 0.35), ("f_sustain", 0.15), ("decay", 0.8), ("sustain", 0.7),
        ("release", 0.08), ("f_release", 0.08), ("track", 1.0),
    ] },
    Preset { name: "Five-Stack Lead", values: &[
        ("volume", 0.88),
        ("unison", 1.0), ("detune", 0.45), ("b_freq", -12.0), ("glide", 0.09), ("cutoff", 0.55), ("resonance", 0.3), ("env_amt", 0.3),
        ("f_decay", 1.0), ("f_sustain", 0.5), ("sustain", 1.0), ("release", 0.2), ("f_release", 0.2), ("spread", 0.5),
    ] },
    Preset { name: "Tine Keys", values: &[
        ("volume", 0.95),
        ("a_saw", 0.0), ("a_pulse", 1.0), ("a_width", 0.18), ("b_saw", 0.0), ("b_tri", 1.0), ("b_freq", 12.0), ("mix_a", 0.6), ("mix_b", 0.7),
        ("cutoff", 0.42), ("env_amt", 0.3), ("f_decay", 0.9), ("f_sustain", 0.0), ("decay", 2.2), ("sustain", 0.0), ("release", 0.3),
        ("vel_filter", 1.0), ("track", 2.0),
    ] },
    Preset { name: "Warm Pad", values: &[
        ("volume", 0.78),
        ("b_freq", -12.0), ("b_fine", 0.12), ("mix_a", 0.7), ("mix_b", 0.7), ("cutoff", 0.38), ("resonance", 0.2), ("env_amt", 0.25),
        ("f_attack", 1.2), ("f_decay", 3.0), ("f_sustain", 0.5), ("f_release", 2.0), ("attack", 0.5), ("sustain", 1.0), ("release", 2.0),
        ("vintage", 0.6), ("spread", 0.8), ("voices", 1.0),
    ] },
    Preset { name: "Loose Rattle", values: &[
        ("b_saw", 1.0), ("b_pulse", 1.0), ("b_low", 1.0), ("b_key", 0.0), ("b_freq", 11.0), ("mix_b", 0.0), ("pm_b", 0.6), ("pm_filter", 1.0),
        ("cutoff", 0.35), ("resonance", 0.7), ("env_amt", 0.15), ("sustain", 1.0), ("release", 0.6),
    ] },
    Preset { name: "Whistling Wind", values: &[
        ("volume", 0.9),
        ("mix_a", 0.0), ("mix_b", 0.0), ("mix_noise", 0.9), ("cutoff", 0.5), ("resonance", 0.8), ("env_amt", 0.0), ("track", 2.0),
        ("lfo_amt", 0.35), ("wheel_a", 0.0), ("wheel_b", 0.0), ("wheel_filter", 1.0), ("wheel_mix", 0.8), ("lfo_rate", 0.3),
        ("attack", 1.0), ("sustain", 1.0), ("release", 2.0),
    ] },
];
