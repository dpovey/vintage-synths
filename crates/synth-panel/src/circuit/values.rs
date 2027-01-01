//! The values and types that the editor offers for a part, and how it writes them.
use synth_dsp::breadboard::{CHANNELS, CHIPS, DIODES, Kind, TRANSISTORS};

/// As a person writes it: `4.7 µF`, `1N914`. Nothing for a wire.
pub fn amount(kind: &Kind) -> String {
    let unit = match kind {
        Kind::Resistor(_) | Kind::Pot(_) => "Ω", Kind::Capacitor(_) => "F", Kind::Coil(_) => "H", Kind::Supply(_) => "V",
        _ => return match kind.value().as_str() { "red-LED" => "red LED".into(), "silicon-high-gain" => "high gain".into(), t => t.into() },
    };
    let text = kind.value().replace('u', "µ");
    let digits = text.trim_end_matches(|c: char| c.is_alphabetic());
    format!("{digits} {}{unit}", &text[digits.len()..])
}

/// What its slider goes from and to, and whether by steps that are as long everywhere, not as many for each ten times more.
pub fn range(kind: &Kind) -> Option<(f64, f64, bool)> {
    Some(match kind {
        Kind::Resistor(_) => (1.0, 1e7, false), Kind::Pot(_) => (1e3, 1e7, false), Kind::Capacitor(_) => (1e-12, 1e-3, false), Kind::Coil(_) => (1e-4, 10.0, false), Kind::Supply(_) => (1.0, 24.0, true),
        _ => return None,
    })
}
pub fn number(kind: &Kind) -> Option<f64> {
    match *kind { Kind::Resistor(x) | Kind::Pot(x) | Kind::Capacitor(x) | Kind::Coil(x) | Kind::Supply(x) => Some(x), _ => None }
}
/// Where a value is on the slider, 0 to 1.
pub fn place(kind: &Kind) -> f32 {
    let (Some((a, b, even)), Some(x)) = (range(kind), number(kind)) else { return 0.0 };
    (if even { (x - a) / (b - a) } else { (x / a).ln() / (b / a).ln() }).clamp(0.0, 1.0) as f32
}

/// The values that resistors and capacitors are sold in: 24 for each ten times more, and 12 for capacitors.
const E24: [&str; 24] = ["1", "1.1", "1.2", "1.3", "1.5", "1.6", "1.8", "2", "2.2", "2.4", "2.7", "3", "3.3", "3.6", "3.9", "4.3", "4.7", "5.1", "5.6", "6.2", "6.8", "7.5", "8.2", "9.1"];
/// All of them within the slider's range, or with `fine` those with three digits.
fn sold(kind: &Kind, fine: bool) -> Vec<f64> {
    let Some((a, b, even)) = range(kind) else { return vec![] };
    if even { return (0..).map(|i| a + i as f64 * if fine { 0.1 } else { 0.5 }).map(|x| (x * 10.0).round() / 10.0).take_while(|x| *x <= b).collect() }
    let digits: Vec<String> = match kind {
        _ if fine => (0..96).map(|i| format!("{:.2}", 10f64.powf(i as f64 / 96.0))).collect(),
        Kind::Capacitor(_) => E24.iter().step_by(2).map(|d| d.to_string()).collect(),
        _ => E24.iter().map(|d| d.to_string()).collect(),
    };
    // read as text, so that it is the same number as one that is typed
    let from = a.log10().round() as i32;
    (from..=b.log10().round() as i32).flat_map(|e| digits.iter().map(move |d| format!("{d}e{e}").parse().unwrap())).filter(|x: &f64| *x >= a * 0.999 && *x <= b * 1.001).collect()
}
fn like(kind: &Kind, x: f64) -> Kind {
    match kind { Kind::Resistor(_) => Kind::Resistor(x), Kind::Pot(_) => Kind::Pot(x), Kind::Capacitor(_) => Kind::Capacitor(x), Kind::Coil(_) => Kind::Coil(x), Kind::Supply(_) => Kind::Supply(x), other => *other }
}
/// The part that is sold and lies nearest to this place on the slider.
pub fn at(kind: &Kind, place: f32, fine: bool) -> Kind {
    let away = |x: &f64| (self::place(&like(kind, *x)) - place.clamp(0.0, 1.0)).abs();
    sold(kind, fine).into_iter().min_by(|a, b| away(a).total_cmp(&away(b))).map_or(*kind, |x| like(kind, x))
}
/// The next one up or down.
pub fn next(kind: &Kind, up: bool, fine: bool) -> Kind {
    let Some(now) = number(kind) else { return *kind };
    let all = sold(kind, fine);
    let to = if up { all.iter().find(|x| **x > now * 1.0001) } else { all.iter().rev().find(|x| **x < now * 0.9999) };
    to.map_or(*kind, |x| like(kind, *x))
}

/// The types that it can be.
pub fn types(kind: &Kind) -> Vec<Kind> {
    match kind {
        Kind::Diode(_) => DIODES.iter().map(Kind::Diode).collect(),
        Kind::Npn(_) => TRANSISTORS.iter().map(Kind::Npn).collect(),
        Kind::Pnp(_) => TRANSISTORS.iter().map(Kind::Pnp).collect(),
        Kind::NChannel(_) => CHANNELS.iter().map(Kind::NChannel).collect(),
        Kind::Chip(_) => CHIPS.iter().map(Kind::Chip).collect(),
        _ => vec![],
    }
}
/// What a type is like. The numbers are what the model has.
pub fn says(kind: &Kind) -> String {
    match kind {
        // how many volts at a milliampere
        Kind::Diode(d) => format!("Conducts from about {:.1} V", d.volts * (1e-3 / d.amperes).ln()),
        Kind::Npn(t) | Kind::Pnp(t) => format!("From about {:.1} V, amplifies {} times", 0.02585 * (1e-3 / t.amperes).ln(), t.gain),
        Kind::NChannel(t) => format!("{} mA at most, and none at {} V", t.amperes * 1e3, -t.shut),
        Kind::Chip(c) => format!("Its output moves at most {:.2} V in a µs", c.slew[0].max(c.slew[1]) * 1e-6),
        _ => String::new(),
    }
}
/// The same kind of part as it was typed. Many write `4,7k`; but `4,700` is 4.7 to some and 4700 to others, and is neither here.
pub fn typed(kind: &Kind, text: &str) -> Option<Kind> {
    if text.split_once(',').is_some_and(|(_, rest)| rest.len() == 3 && rest.bytes().all(|b| b.is_ascii_digit())) { return None }
    kind.with(&text.replace(',', "."))
}
/// How one may be typed.
pub fn example(kind: &Kind) -> &'static str {
    match kind { Kind::Capacitor(_) => "as 47n or 2u2", Kind::Coil(_) => "as 100m or 1", Kind::Supply(_) => "as 9 or 4.5", _ => "as 4k7 or 560" }
}
pub fn called(kind: &Kind) -> &'static str {
    match kind { Kind::Npn(_) => "transistor, npn", Kind::Pnp(_) => "transistor, pnp", Kind::NChannel(_) => "field-effect transistor", Kind::Pot(_) => "pot", other => other.word() }
}
/// What its ends are called; nothing where either is as good.
pub fn ends(kind: &Kind) -> &'static [&'static str] {
    match kind {
        Kind::Diode(_) => &["anode", "cathode"], Kind::Npn(_) | Kind::Pnp(_) => &["base", "collector", "emitter"], Kind::NChannel(_) => &["gate", "drain", "source"],
        Kind::Chip(_) => &["+ input", "− input", "output", "supply"], Kind::Supply(_) => &["volts", "ground"], _ => &["one end", "other end"],
    }
}
/// The parts that can be added, as they are at first, and what their buttons say.
pub fn new() -> [(&'static str, Kind); 6] {
    [("RESISTOR", Kind::Resistor(10e3)), ("CAPACITOR", Kind::Capacitor(10e-9)), ("DIODE", Kind::Diode(&DIODES[0])), ("WIRE", Kind::Wire), ("NPN", Kind::Npn(&TRANSISTORS[0])), ("JFET", Kind::NChannel(&CHANNELS[0]))]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_read_as_on_a_part() {
        let says = |k| amount(&k);
        assert_eq!([says(Kind::Resistor(560.0)), says(Kind::Resistor(4.7e3)), says(Kind::Capacitor(4.7e-6)), says(Kind::Capacitor(100e-12)), says(Kind::Supply(4.5)), says(Kind::Wire)], ["560 Ω", "4.7 kΩ", "4.7 µF", "100 pF", "4.5 V", ""]);
        assert!(new().iter().flat_map(|k| types(&k.1)).chain(types(&Kind::Chip(&CHIPS[0]))).all(|k| amount(&k).len() <= 9 && !says(k).is_empty()));
    }
    #[test]
    fn the_slider_gives_what_is_sold_and_finds_it_again() {
        for kind in [Kind::Resistor(47.0), Kind::Capacitor(22e-9), Kind::Capacitor(2.2e-6), Kind::Supply(9.0), Kind::Resistor(1e6), Kind::Pot(100e3)] {
            assert_eq!(at(&kind, place(&kind), false), kind, "a stock value is one of them, to the last bit");
            assert_eq!(next(&next(&kind, true, false), false, false), kind);
            assert_ne!(at(&kind, place(&kind) + 0.05, true), kind);
        }
        assert_eq!((at(&Kind::Resistor(1.0), 9.0, false), next(&Kind::Resistor(1e7), true, false)), (Kind::Resistor(1e7), Kind::Resistor(1e7)));
    }
}
