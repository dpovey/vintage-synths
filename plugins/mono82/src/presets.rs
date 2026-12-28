//! Our own presets, written for this synth (MIT like the code). Anything not listed is at its default.
use synth_panel::Preset;

pub const PRESETS: &[Preset] = &[
    Preset { name: "Init", values: &[] },
    Preset { name: "Rubber Bass", values: &[
        ("range", 0.0), ("saw", 0.7), ("pulse", 0.4), ("sub", 0.7), ("cutoff", 0.32), ("resonance", 0.35),
        ("env_amt", 0.4), ("decay", 0.28), ("sustain", 0.15), ("release", 0.08), ("key_follow", 0.4),
    ] },
    Preset { name: "Acid Line", values: &[
        ("range", 0.0), ("saw", 1.0), ("cutoff", 0.34), ("resonance", 0.82), ("env_amt", 0.38), ("decay", 0.22),
        ("sustain", 0.0), ("release", 0.05), ("glide_mode", 1.0), ("glide_time", 0.09), ("trigger", 1.0), ("vca_mode", 1.0),
    ] },
    Preset { name: "Hollow Lead", values: &[
        ("saw", 0.0), ("pulse", 0.9), ("sub", 0.25), ("cutoff", 0.62), ("resonance", 0.25), ("env_amt", 0.15),
        ("sustain", 0.8), ("release", 0.2), ("glide_mode", 1.0), ("glide_time", 0.12),
    ] },
    Preset { name: "Moving Pulse", values: &[
        ("saw", 0.2), ("pulse", 0.9), ("width", 0.75), ("pwm", 0.0), ("lfo_rate", 0.7), ("cutoff", 0.7),
        ("resonance", 0.15), ("attack", 0.02), ("sustain", 0.9), ("release", 0.35),
    ] },
    Preset { name: "Sub Floor", values: &[
        ("range", 0.0), ("saw", 0.15), ("sub", 1.0), ("cutoff", 0.36), ("env_amt", 0.05), ("resonance", 0.05), ("sustain", 1.0), ("release", 0.1),
    ] },
    Preset { name: "Wind", values: &[
        ("saw", 0.0), ("noise", 0.9), ("cutoff", 0.55), ("resonance", 0.85), ("filter_mod", 0.2), ("lfo_rate", 0.15),
        ("env_amt", 0.0), ("attack", 1.2), ("sustain", 1.0), ("release", 2.0), ("key_follow", 1.0),
    ] },
    Preset { name: "Random Robot", values: &[
        ("saw", 0.5), ("pulse", 0.5), ("lfo_shape", 2.0), ("lfo_rate", 8.0), ("filter_mod", 0.5), ("cutoff", 0.5),
        ("resonance", 0.75), ("trigger", 2.0), ("decay", 0.12), ("sustain", 0.0),
    ] },
];
