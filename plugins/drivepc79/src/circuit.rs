//! What the editor has to know of the pedal's circuit: how it is drawn, what each part does, and the changes that it is known for.
use crate::Ix;
use synth_dsp::fx::rat;
use synth_panel::{Ready, Wiring};
use synth_schematic::Item::{self, *};

pub static WIRING: Wiring = Wiring {
    parts: rat::parts,
    drawing: DRAWING,
    knobs: &[("DISTORTION", Ix::distortion as usize), ("FILTER", Ix::filter as usize)],
    about: ABOUT,
    ready: READY,
    places: [(168.0, 402.0), (392.0, 402.0)],
    live: rat::live,
    turns: rat::turns,
};

const DRAWING: &[Item] = &[
    Titled("input", &[Down(&["R17"]), On("C1"), Up(&["R1", "half-supply"]), On("R2"), Down(&["C2"])]),
    Titled("amplifier", &[Chip { chip: "U1", across: &["C3", "DISTORTION"], feet: &[&["R4", "C5"], &["R5", "C6"]] }]),
    Titled("clipper", &[On("R6"), On("C7"), Down(&["D1"]), Down(&["D2"])]),
    Turn,
    Titled("filter", &[On("FILTER"), On("R8"), Down(&["C8"])]),
    Titled("follower", &[On("C9"), Down(&["R9"]), Follower("J1", "supply"), Down(&["R10"]), On("C10"), Down(&["R11"])]),
];

const ABOUT: &[(&str, &str)] = &[
    ("supply", "The battery. It sets how far the chip's output can swing before it stops."),
    ("half-supply", "Half the supply, which the sound swings around inside the chip. In the pedal two resistors make it from the battery, so change it along with the supply."),
    ("R17", "Keeps the input at ground while nothing is plugged in."),
    ("C1", "Lets the sound in and keeps steady voltage apart. With R1 it passes everything above 7 Hz."),
    ("R1", "Holds the chip's + input at half the supply."),
    ("R2", "With C2 it keeps out what is far above hearing, such as radio."),
    ("C2", "Takes what is far above hearing to ground: with R2, from 160 kHz up."),
    ("U1", "The amplifier. It is asked for far more than it can give: loud notes stop near the ends of the supply, and treble comes out weaker because the chip is slow."),
    ("DISTORTION", "The DISTORTION knob. The chip amplifies by its ohms over those of R4 and R5, so more ohms are more distortion."),
    ("C3", "Takes the highest treble away: with DISTORTION all the way up, from 16 kHz."),
    ("R4", "One of two ways from the chip's − input to ground, which set how much it amplifies. Fewer ohms amplify more. This one works from 60 Hz up."),
    ("C5", "Closes the way through R4 to the deepest bass, which is then amplified less. More farads let more bass in."),
    ("R5", "The second way to ground, with a twelfth of R4's ohms. It works fully only from 1.5 kHz up, and gives most of the pedal's gain."),
    ("C6", "Closes the way through R5 to bass and middle. More farads distort those more."),
    ("R6", "Stands between the chip and the diodes, so that the chip can't simply push through them."),
    ("C7", "Passes the sound to the diodes without the chip's steady voltage. It also charges until as much flows through one diode as through the other."),
    ("D1", "Conducts when the sound goes far enough above ground, and cuts its tops off there."),
    ("D2", "Conducts when the sound goes far enough below ground, and cuts its bottoms off there."),
    ("FILTER", "The FILTER knob. With C8 it takes treble away: more ohms are darker."),
    ("R8", "What is left of FILTER when the knob is all the way down."),
    ("C8", "Takes the treble to ground. FILTER sets from where: 32 kHz down to 475 Hz."),
    ("C9", "Passes the sound on to J1 without any steady voltage."),
    ("R9", "Holds J1's gate at ground."),
    ("J1", "Repeats the sound with more strength, so that what is plugged in after the pedal doesn't change the filter."),
    ("R10", "Carries J1's current. The sound is taken from its upper end."),
    ("C10", "Keeps J1's steady voltage inside the pedal."),
    ("R11", "The ohms of the VOLUME knob. What the knob does is worked out after the circuit."),
];

/// What they say is heard is held against the circuit by `what_the_known_changes_say_is_so`.
const READY: &[Ready] = &[
    Ready {
        name: "Ruetz",
        does: "Less distortion, most of all in the middle and the treble, so the bass stands out.",
        why: "R5 is out, so the way to ground that amplifies the treble most is gone. What is left amplifies evenly from 60 Hz up. People cut this resistor, or put a trimmer in its place.",
        source: "diystompboxes.com, “ruetz mod”",
        text: "R5 out",
    },
    Ready {
        name: "Red lights",
        does: "Louder and less squashed, as in the Turbo RAT.",
        why: "A red LED conducts from about 1.7 V, a silicon diode from 0.6. The sound grows further before it is cut, and the chip itself does more of the clipping.",
        source: "en.wikipedia.org, “Pro Co RAT”",
        text: "D1 = red-LED\nD2 = red-LED",
    },
    Ready {
        name: "Germanium",
        does: "Soft notes distort too, and all is a little less loud, as in the You Dirty RAT.",
        why: "Germanium conducts from a fifth to half a volt, and bit by bit. The sound is cut early and with round edges. VOLUME makes up for the 2 to 3 dB that it costs.",
        source: "en.wikipedia.org, “Pro Co RAT”",
        text: "D1 = 1N34A\nD2 = 1N34A",
    },
    Ready {
        name: "No diodes",
        does: "Much louder. Only the chip clips, and soft notes stay cleaner.",
        why: "Nothing holds the sound back before the chip reaches the ends of its supply. It stops nearer to one end than to the other, so loud notes get an edge on one side first.",
        source: "forum.pedalpcb.com, “Favorite Rat Mods?”",
        text: "D1 out\nD2 out",
    },
    Ready {
        name: "The later chip",
        does: "A little more treble in soft notes. Loud ones stay as they are.",
        why: "Later pedals have an OP07 in place of the LM308. It is half as fast again, which gives 3 dB more at 5 kHz while nothing clips. People speak of a great difference; in this circuit there is a small one.",
        source: "forum.pedalpcb.com, “Favorite Rat Mods?”",
        text: "U1 = OP07",
    },
    Ready {
        name: "Two unlike diodes",
        does: "Louder. Often said to be rougher on one side, but it isn't.",
        why: "With one LED and one silicon diode you would expect the tops to be cut later than the bottoms. But C7 charges until as much flows one way as the other, and then both sides are cut alike.",
        source: "our own measurements of this circuit",
        text: "D1 = red-LED",
    },
    Ready {
        name: "Fuzz bass",
        does: "The bass distorts as much as the treble. Thick and loose.",
        why: "Ten times the farads at C6 open the way through R5 from 150 Hz up, where it opened from 1.5 kHz. Chords turn to mud, single low notes to a wall.",
        source: "an idea of ours, from the circuit",
        text: "C6 = 22u",
    },
    Ready {
        name: "Without the filter",
        does: "All the fizz that the diodes make.",
        why: "C8 takes the treble to ground. Without it FILTER has nothing to work with, and turning it does next to nothing.",
        source: "an idea of ours, from the circuit",
        text: "C8 out",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;
    use synth_dsp::breadboard::{Said, Workbench, read_changes};

    const SR: f32 = 48000.0;
    /// The loudness, and the shares of the first eight harmonics, of a tone through the pedal with its knobs there.
    fn play(text: &str, hz: f32, volts: f32, knobs: [f32; 3]) -> (f32, [f32; 8]) {
        let bench = Workbench::new(rat::parts());
        assert!(bench.set(read_changes(text, bench.stock()).0, true));
        let mut pedal = rat::live(&bench, SR, &knobs);
        assert!(!matches!(bench.look().said, Said::LeftOut(_)), "{text}: {:?}", bench.look().said);
        let n = 36000;
        let mut l: Vec<f32> = (0..n).map(|i| volts * (TAU * hz * i as f32 / SR).sin()).collect();
        let mut r = l.clone();
        for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) { pedal.run(&knobs, l, r) }
        bench.stop();
        // whole rounds of every tone that is used
        let end = &l[n - 9600..];
        let level = |hz: f32| { let (s, c) = end.iter().enumerate().fold((0.0, 0.0), |(s, c), (i, x)| { let a = TAU * hz * i as f32 / SR; (s + x * a.sin(), c + x * a.cos()) }); (s * s + c * c).sqrt() * 2.0 / end.len() as f32 };
        let of: [f32; 8] = std::array::from_fn(|i| level(hz * (i + 1) as f32));
        (of.iter().map(|x| x * x).sum::<f32>().sqrt(), of)
    }
    /// All the frequencies that a text names.
    fn hertz(text: &str) -> Vec<f64> {
        let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == ',').map(|w| w.trim_end_matches(['.', ':'])).collect();
        words.windows(2).filter_map(|w| Some(w[0].parse::<f64>().ok()? * match w[1] { "Hz" => 1.0, "kHz" => 1e3, _ => return None })).collect()
    }
    #[test]
    fn the_frequencies_in_the_texts_are_those_of_the_parts() {
        use synth_dsp::breadboard::Kind;
        let list = rat::parts();
        let of = |name: &str| match list.parts.iter().find(|p| p.name == name).unwrap().kind { Kind::Resistor(x) | Kind::Capacitor(x) | Kind::Pot(x) => x, k => panic!("{k:?}") };
        let corner = |ohms: f64, c: &str| 1.0 / (std::f64::consts::TAU * ohms * of(c));
        let all = [
            ("C1", vec![corner(of("R1"), "C1")]), ("C2", vec![corner(of("R2"), "C2")]), ("C3", vec![corner(of("DISTORTION"), "C3")]),
            ("R4", vec![corner(of("R4"), "C5")]), ("R5", vec![corner(of("R5"), "C6")]), ("C8", vec![corner(of("R8"), "C8"), corner(of("R8") + of("FILTER"), "C8")]),
        ];
        for (part, text) in ABOUT {
            let (says, is) = (hertz(text), all.iter().find(|a| a.0 == *part).map_or(vec![], |a| a.1.clone()));
            assert!(says.len() == is.len() && says.iter().zip(&is).all(|(a, b)| (a / b - 1.0).abs() < 0.05), "{part}: the text says {says:?} Hz, and it is {is:.0?}");
        }
        assert!((of("R4") / of("R5") - 12.0).abs() < 0.5);
    }
    fn db(x: f32) -> f32 { 20.0 * x.log10() }

    #[test]
    fn what_the_known_changes_say_is_so() {
        // soft enough not to clip, at 100 Hz, 1 kHz and 5 kHz; and a note that clips, with its harmonics over its first and the even ones over the odd
        let measure = |text: &str| {
            let soft = [100.0, 1000.0, 5000.0].map(|hz| db(play(text, hz, 1e-4, [0.5, 0.3, 1.0]).0 / 1e-4));
            let (loud, of) = play(text, 110.0, 0.2, [0.5, 0.0, 1.0]);
            let sum = |from: usize| db(of.iter().skip(from).step_by(2).map(|x| x * x).sum::<f32>().sqrt() / of[0]);
            let deep = play(text, 50.0, 0.01, [0.5, 0.0, 1.0]).1;
            (soft, db(loud), sum(2), sum(1), db(deep[2] / deep[0]), db(play(text, 110.0, 0.003, [0.5, 0.0, 1.0]).1[2] / play(text, 110.0, 0.003, [0.5, 0.0, 1.0]).1[0]))
        };
        let was = measure("");
        println!("{:20} {was:.1?}", "original");
        let all: Vec<_> = READY.iter().map(|r| { let m = measure(r.text); println!("{:20} {m:.1?}", r.name); (r.name, m) }).collect();
        let of = |name: &str| all.iter().find(|a| a.0 == name).unwrap().1;
        let gains = |name: &str| { let m = of(name); [0, 1, 2].map(|i| m.0[i] - was.0[i]) };
        let g = gains("Ruetz");
        assert!(g[1] < -6.0 && g[0] > g[1] + 6.0, "less in the middle than in the bass: {g:?}");
        assert!(of("Red lights").1 > was.1 + 5.0 && of("No diodes").1 > of("Red lights").1 + 2.0 && of("Two unlike diodes").1 > was.1 + 3.0);
        assert!((-3.0..-2.0).contains(&(of("Germanium").1 - was.1)) && of("Germanium").5 > was.5 + 20.0);
        let g = gains("The later chip");
        assert!(g[0].abs() < 0.3 && (2.5..3.5).contains(&g[2]) && (of("The later chip").1 - was.1).abs() < 0.2, "{g:?}");
        assert!((of("Two unlike diodes").3 - was.3).abs() < 0.5, "no more even harmonics than before");
        assert!(gains("Fuzz bass")[0] > 3.0);
        let treble = |filter: f32| db(play("C8 out", 5000.0, 1e-4, [0.5, filter, 1.0]).0);
        assert!(gains("Without the filter")[2] > 2.0 && (treble(0.0) - treble(1.0)).abs() < 1.5, "FILTER still does {}", treble(0.0) - treble(1.0));
    }
}
