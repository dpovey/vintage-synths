//! A page that shows a `Sheet`: its parts can be selected and changed, its knobs turned, and it calculates the voltage of every wire.

use crate::{Anchor, Device, EARTH, Sheet, Symbol, Text};
use std::fmt::Write;
use synth_dsp::schematic::Origin;

fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => { out.push('\\'); out.push(c) }
            '\n' => out.push_str("\\n"),
            // so that no text can end the script it is in
            '<' => out.push_str("\\u003c"),
            c => out.push(c),
        }
    }
    out + "\""
}
fn list<T>(items: impl IntoIterator<Item = T>, each: impl Fn(T) -> String) -> String {
    format!("[{}]", items.into_iter().map(each).collect::<Vec<_>>().join(","))
}
fn net(n: usize) -> i64 { if n == EARTH { -1 } else { n as i64 } }
fn place(section: Option<usize>) -> i64 { section.map_or(-1, |s| s as i64) }
fn text(t: &Text) -> String {
    let anchor = match t.anchor { Anchor::Start => "start", Anchor::Middle => "middle", Anchor::End => "end" };
    format!("[{},{},\"{anchor}\",{}]", t.at.0, t.at.1, quoted(&t.text))
}

fn data(s: &Sheet) -> String {
    let mut o = String::from("{\n\"parts\":[\n");
    for (i, p) in s.parts.iter().enumerate() {
        let kind = match p.symbol {
            Symbol::Resistor => "R", Symbol::Capacitor => "C", Symbol::Diode => "D", Symbol::Pot => "P", Symbol::Rheostat => "V", Symbol::Amplifier => "A",
            Symbol::Follower => "B", Symbol::Transistor => "Q", Symbol::Pulse => "S", Symbol::Noise => "N", Symbol::Output => "J",
            Symbol::Input | Symbol::Wire | Symbol::Coil | Symbol::Channel | Symbol::Rail => unreachable!("only in the drawing of a list"),
        };
        let origin = match p.about.origin { Origin::ServiceNotes => 0, Origin::Later => 1, Origin::Ours => 2, Origin::Simplified => 3, Origin::Unrecorded => 4 };
        let _ = write!(o, "{}{{\"kind\":\"{kind}\",\"x\":{},\"y\":{},\"up\":{},\"pins\":{},\"value\":{},\"label\":{},\"name\":{},\"no\":{},\"says\":{},\"origin\":{origin},\"linear\":{},\"gives\":{},\"section\":{}}}",
            if i > 0 { ",\n" } else { "" }, p.at.0, p.at.1, p.upright, list(&p.pins, |p| format!("[{},{},{}]", p.0, p.1, net(p.2))),
            p.value.map_or("null".into(), |v| format!("{v:e}")), text(&p.label), quoted(p.about.name), quoted(p.about.number), quoted(p.about.says), p.linear, net(p.gives), place(p.section));
    }
    let _ = write!(o, "\n],\n\"wires\":{}", list(&s.wires, |w| format!("[{},{}]", net(w.net), quoted(&w.points.iter().map(|p| format!("{},{}", p.0, p.1)).collect::<Vec<_>>().join(" ")))));
    let _ = write!(o, ",\n\"dots\":{},\n\"grounds\":{},\n\"titles\":{}", list(&s.dots, |d| format!("[{},{},{}]", d.0, d.1, d.2)), list(&s.grounds, |g| format!("[{},{}]", g.0, g.1)), list(&s.titles, text));
    let _ = write!(o, ",\n\"nets\":{},\n\"knobs\":{}", list(&s.nets, |n| quoted(n)), list(&s.knobs, |k| format!("[{},{}]", quoted(k.label), k.at)));
    let _ = write!(o, ",\n\"sections\":{},\n\"netSections\":{}", list(&s.sections, |t| quoted(t)), list(0..s.nets.len(), |n| place(s.section(n)).to_string()));
    let _ = write!(o, ",\n\"devices\":{}\n}}", list(&s.devices, |d| match d {
        Device::Source { net, plain, most } => format!("{{\"is\":\"source\",\"net\":{net},\"plain\":{plain},\"most\":{most}}}"),
        Device::Balance { knob, ohms, ends, wiper } => format!("{{\"is\":\"balance\",\"knob\":{knob},\"ohms\":{ohms},\"ends\":[{},{}],\"wiper\":{wiper}}}", ends[0], ends[1]),
        Device::Charge { knob, from, wiper, foot_net, foot, drop, behind, to, through } =>
            format!("{{\"is\":\"charge\",\"knob\":{knob},\"from\":{from},\"wiper\":{wiper},\"footNet\":{foot_net},\"foot\":{foot:.4},\"drop\":{drop:.4},\"behind\":{behind},\"to\":{to},\"through\":{through}}}"),
        Device::Chopper { at, noise, base, emitter_net, collector, supply, bias, couple, emitter } =>
            format!("{{\"is\":\"chopper\",\"at\":{at},\"noise\":{noise},\"base\":{base},\"emitterNet\":{emitter_net},\"collector\":{collector},\"supply\":{supply},\"bias\":{bias},\"couple\":{couple},\"emitter\":{emitter}}}"),
        Device::Level { knob, ohms, sum, out, beside, treble } =>
            format!("{{\"is\":\"level\",\"knob\":{knob},\"ohms\":{ohms},\"sum\":{sum},\"out\":{out},\"beside\":{beside},\"treble\":{treble}}}"),
    }));
    o
}

/// The page's own calculation alone, for a test to run beside the plug-in's: after it, `simulate(D, knobs, volts, {})` gives what each net of `D` does.
pub fn model(s: &Sheet) -> String {
    let page = include_str!("page.html");
    let script = page.split_once("<script id=\"model\">").and_then(|p| p.1.split_once("</script>")).expect("the page has a model").0;
    format!("const D={};\n{script}", data(s))
}

/// The whole page, in one file. `title` is for its tab and for who can't see the drawing.
pub fn page(title: &str, s: &Sheet) -> String {
    let f = s.frame.expect("a drawing of nothing");
    let pad = 14;
    let escaped = title.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    include_str!("page.html")
        .replace("{{title}}", &escaped)
        .replace("{{box}}", &format!("{} {} {} {}", f.x0 - pad, f.y0 - pad, f.x1 - f.x0 + 2 * pad, f.y1 - f.y0 + 2 * pad))
        .replace("{{data}}", &data(s))
}
