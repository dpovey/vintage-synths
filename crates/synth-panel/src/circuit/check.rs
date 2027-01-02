//! For the test of each unit that has a `Wiring`: its drawing and texts are whole, everything fits into the window, and everything that can be clicked does what it says.
use super::{picture::Mark, *};
use egui::{Event, PointerButton};
use synth_dsp::breadboard::{DIODES, Fault, Said, Why, write_changes};

/// What a host hears of the window: each gesture's begin and end.
#[derive(Default)]
struct Heard(Mutex<Vec<&'static str>>);
impl GuiContext for Heard {
    fn plugin_api(&self) -> PluginApi { PluginApi::Clap }
    fn request_resize(&self) -> bool { false }
    unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) { self.0.lock().unwrap().push("begin") }
    unsafe fn raw_set_parameter_normalized(&self, _: ParamPtr, _: f32) {}
    unsafe fn raw_end_set_parameter(&self, _: ParamPtr) { self.0.lock().unwrap().push("end") }
    fn get_state(&self) -> nih_plug::prelude::PluginState { unimplemented!() }
    fn set_state(&self, _: nih_plug::prelude::PluginState) {}
}

struct Window<'a, P: Params> {
    ed: &'a Editor<P>,
    c: &'a Circuit,
    ps: Vec<P1>,
    ctx: egui::Context,
    desk: Desk,
    host: Heard,
    size: Vec2,
    time: f64,
}
impl<'a, P: Params> Window<'a, P> {
    fn new(ed: &'a Editor<P>, size: Vec2) -> Self {
        let c = ed.circuit.as_ref().unwrap();
        c.open.store(true, Relaxed);
        let ctx = egui::Context::default();
        ctx.set_fonts(draw::fonts());
        let ps = ed.params.param_map().into_iter().map(|(id, ptr, _)| P1 { id, ptr }).collect();
        let mut w = Self { ed, c, ps, ctx, desk: Desk::default(), host: Heard::default(), size, time: 0.0 };
        w.pass(vec![]);
        w
    }
    fn scale(&self) -> f32 { (self.size.x / SIZE.0 as f32).min(self.size.y / SIZE.1 as f32).max(SMALLEST) }
    fn pass(&mut self, events: Vec<Event>) {
        self.time += 1.0;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), time: Some(self.time), events, ..Default::default() };
        let (ed, ps, c, desk, host) = (self.ed, &self.ps, self.c, &mut self.desk, &self.host);
        let _ = self.ctx.run(input, |ctx| frame(ctx, &ParamSetter::new(host), ed, ps, c, desk));
    }
    fn button(&mut self, at: Pos2, pressed: bool) {
        let pos = (at.to_vec2() * self.scale()).to_pos2();
        self.pass(vec![Event::PointerMoved(pos), Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() }]);
    }
    fn click_at(&mut self, at: Pos2) {
        self.button(at, true);
        self.button(at, false);
        // the next one is no double click
        self.desk.last_click = None;
    }
    fn click(&mut self, spot: Spot) {
        let at = self.desk.picture.place(&spot).unwrap_or_else(|| panic!("{spot:?} isn't there, with {:?} chosen", self.desk.pick));
        assert_eq!(self.desk.picture.at(at).as_ref(), Some(&spot), "something lies over it");
        self.click_at(at);
    }
    fn text(&mut self, t: &str) { self.pass(vec![Event::Text(t.into())]) }
    fn key(&mut self, key: egui::Key) { self.pass(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]) }
    fn choose(&mut self, pick: Option<Pick>, ready: Option<usize>) {
        (self.desk.pick, self.desk.ready, self.desk.scroll) = (pick, ready, 0.0);
        self.pass(vec![]);
    }
    /// What the host has heard since it was last asked.
    fn heard(&self) -> Vec<&'static str> { std::mem::take(&mut *self.host.0.lock().unwrap()) }
    fn has(&self) -> String { write_changes(&self.c.bench.look().changes).replacen("breadboard 1\n", "", 1) }

    /// Draws what the desk has `seen`, whatever the workbench has.
    fn paint(&mut self) {
        let (ed, ps, c, k, size) = (self.ed, &self.ps, self.c, self.scale(), self.size);
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
        let desk = &mut self.desk;
        let _ = self.ctx.run(input, |ctx| desk.picture = picture::make(ctx, k, size / k, ed, ps, c, desk));
        // the next pass draws what there is
        desk.drawn = None;
    }
    /// Words that leave their room, lie over others or under a box, at the side, above and below the drawing.
    fn faults(&self) -> Vec<String> {
        let k = self.scale();
        let marks = &self.desk.picture.marks;
        let words: Vec<(&str, Rect, Rect, usize)> = marks.iter().enumerate().filter_map(|(i, (m, room))| {
            let Mark::Words { at, align, text, size, bold, wide, .. } = m else { return None };
            let size = self.ctx.fonts(|f| f.layout(text.clone(), picture::font(size * k, *bold), Color32::WHITE, wide.map_or(f32::INFINITY, |w| w * k))).size() / k;
            Some((text.as_str(), align.anchor_size(*at, size), *room, i))
        }).collect();
        let paper = *self.desk.picture.paper;
        let mut wrong = vec![];
        for (i, (text, r, room, nr)) in words.iter().enumerate() {
            if *room == paper { continue }
            if r.min.x < room.min.x - 0.5 || r.max.x > room.max.x + 0.5 { wrong.push(format!("{text:?} is wider than its room")) }
            // the side can be scrolled, and nothing else
            if *room != *self.desk.picture.side && (r.min.y < room.min.y - 0.5 || r.max.y > room.max.y + 0.5) { wrong.push(format!("{text:?} is higher than its room")) }
            if marks[*nr..].iter().any(|(m, other)| other == room && matches!(m, Mark::Fill(b, ..) if b.intersects(r.shrink(1.0)))) { wrong.push(format!("{text:?} lies under a box")) }
            for (other, s, ..) in words[..i].iter().filter(|w| w.2 == *room) {
                if r.shrink(1.0).intersects(s.shrink(1.0)) { wrong.push(format!("{text:?} lies over {other:?}")) }
            }
        }
        wrong
    }
}

/// See the top of this file.
pub fn circuit<P: Params>(ed: &Editor<P>) {
    let c = ed.circuit.as_ref().expect("a circuit");
    let (w, stock) = (c.wiring, c.bench.stock());
    let sheet = c.sheet();
    let (faults, missing) = (sheet.faults(), sheet.missing(stock));
    assert!(faults.is_empty() && missing.is_empty(), "the drawing: {faults:#?}, not in it: {missing:?}");
    for p in &stock.parts { assert_eq!(w.about.iter().filter(|a| a.0 == p.name).count(), 1, "texts about {}", p.name) }
    assert_eq!(w.about.len(), stock.parts.len());
    for p in stock.parts.iter().filter(|p| matches!(p.kind, Is::Pot(_))) { assert_eq!(w.knobs.iter().filter(|k| k.0 == p.name).count(), 1, "the knob of {}", p.name) }
    for (i, r) in w.ready.iter().enumerate() {
        let (changes, lost) = read_changes(r.text, stock);
        assert!(lost.is_empty() && !changes.is_empty() && !changes.iter().any(|c| matches!(c.1, Change::Add(..))), "{}: {lost:?}", r.name);
        let with = w.put(i, stock, &vec![]);
        assert!((0..w.ready.len()).all(|j| w.has(j, stock, &with) == (i == j)) && r.take(stock, &with).is_empty(), "{} isn't alone", r.name);
    }
    let layout = Layout::new(&ed.panel, &ed.pedals, ed.panel.size, false, 0, None, 0, &|_| 0);
    for r in places(c) { assert!(Rect::from_min_size(Pos2::ZERO, layout.size).contains_rect(r) && !layout.controls.iter().any(|q| q.rect.intersects(r)), "{r:?} on the panel is taken") }

    for size in [vec2(SIZE.0 as f32, SIZE.1 as f32), vec2(ed.panel.size.0 as f32, ed.panel.size.1 as f32), LEAST, vec2(1900.0, 1100.0)] { fits(ed, size) }
    works(ed);
    drags(ed);
    c.bench.original();
    c.open.store(false, Relaxed);
}

/// The smallest window that its corner makes.
const LEAST: Vec2 = vec2(420.0, 330.0);

/// Each part, wire and ready-made change, chosen: what there is to read about it can be read.
fn fits<P: Params>(ed: &Editor<P>, size: Vec2) {
    let c = ed.circuit.as_ref().unwrap();
    let stock = c.bench.stock();
    let mut w = Window::new(ed, size);
    for changed in [false, true] {
        let part = stock.parts.iter().find(|p| matches!(p.kind, Is::Resistor(_))).unwrap();
        if changed {
            let (_, to) = in_line(stock, &vec![], &Left::default(), &part.name, Is::Resistor(4.75e6)).unwrap();
            assert!(c.bench.set(to, true));
        } else { c.bench.set(vec![], true); }
        let picks = stock.parts.iter().map(|p| p.name.clone()).chain(changed.then(|| "X1".into())).map(Pick::Part).chain(nets(stock, &c.bench.look().changes).into_iter().map(Pick::Net));
        let all: Vec<_> = (0..c.wiring.ready.len()).map(|i| (None, Some(i))).chain(picks.map(|p| (Some(p), None))).chain([(None, None)]).collect();
        for (pick, ready) in all {
            w.choose(pick.clone(), ready);
            let wrong = w.faults();
            assert!(wrong.is_empty(), "{size:?}, {pick:?} {ready:?}: {wrong:#?}");
        }
    }
    // one of each kind and type that can be added, chosen
    let net = stock.parts[0].ends[0].clone();
    for (_, new) in values::new() {
        for kind in [new].into_iter().chain(values::types(&new)) {
            let (name, ends) = ("X1".to_string(), vec![net.clone(); kind.ends()]);
            // what the window shows of it, whether it plays or not
            w.desk.seen = Some((0, Seen { changes: vec![(name.clone(), Change::Add(kind, ends))], ..c.bench.look() }));
            w.desk.pick = Some(Pick::Part(name));
            w.paint();
            let wrong = w.faults();
            assert!(wrong.is_empty(), "{size:?}, {kind:?}: {wrong:#?}");
        }
    }
    // the longest that there is to say
    let fault = Fault { part: "half-supply".into(), why: Why::Harms(Box::new(Fault { part: "DISTORTION".into(), why: Why::Unsteady })) };
    let long = "X123 + capacitor 47n a-net-with-a-very-long-name-here another-net-with-a-very-long-name";
    for said in [Said::FellBack(fault.clone()), Said::Refused(fault), Said::LeftOut(vec![long.into(); 40])] {
        w.desk.seen = Some((0, Seen { said: said.clone(), ..c.bench.look() }));
        w.desk.pick = None;
        w.paint();
        let wrong = w.faults();
        assert!(wrong.is_empty(), "{size:?}, {said:?}: {wrong:#?}");
    }
    w.desk.seen = None;
    // every part and every wire can be clicked in the drawing
    c.bench.set(vec![], true);
    w.choose(None, None);
    for p in &stock.parts { w.click(Spot::Part(p.name.clone())); assert_eq!(w.desk.pick, Some(Pick::Part(p.name.clone()))) }
    for n in stock.nets() {
        // a supply's wire is at its own sign, which is the supply as a part
        let supply = stock.parts.iter().find(|p| matches!(p.kind, Is::Supply(_)) && p.ends[0] == n).map(|p| Pick::Part(p.name.clone()));
        w.choose(supply, None);
        w.click(Spot::Net(n.into())); assert_eq!(w.desk.pick, Some(Pick::Net(n.into())));
    }
}

fn works<P: Params>(ed: &Editor<P>) {
    let c = ed.circuit.as_ref().unwrap();
    let stock = c.bench.stock();
    c.bench.set(vec![], true);
    let mut w = Window::new(ed, vec2(SIZE.0 as f32, SIZE.1 as f32));
    let p = stock.parts.iter().find(|p| matches!(p.kind, Is::Resistor(_)) && p.ends[1] != GROUND).unwrap();
    let name = p.name.clone();

    // a value: typed, thrown away, dragged, and back by a double click
    w.click(Spot::Part(name.clone()));
    assert_eq!(w.heard(), [""; 0], "nothing has changed yet");
    w.click(Spot::Value);
    w.text("6k8");
    w.key(egui::Key::Enter);
    assert_eq!(w.has(), format!("{name} = 6.8k\n"));
    assert_eq!(w.heard(), ["begin", "end"], "the host hears that the project has changed");
    let says = |w: &Window<P>, text: &str| w.desk.picture.marks.iter().any(|(m, _)| matches!(m, Mark::Words { text: t, .. } if t.contains(text)));
    for wrong in ["abc", "4,700"] {
        w.click(Spot::Value);
        w.text(wrong);
        w.key(egui::Key::Enter);
        assert!(w.has() == format!("{name} = 6.8k\n") && says(&w, &format!("“{wrong}” isn't a value")), "{wrong}");
    }
    w.click(Spot::Value);
    assert!(!says(&w, "isn't a value"));
    w.text("6,8k");
    w.key(egui::Key::Enter);
    assert_eq!((w.has(), says(&w, "isn't a value")), (format!("{name} = 6.8k\n"), false));
    w.click(Spot::Value);
    w.key(egui::Key::Enter);
    assert!(!says(&w, "isn't a value"), "nothing was typed");
    w.click(Spot::Value);
    w.text("1");
    w.key(egui::Key::Escape);
    assert_eq!((w.has(), w.desk.pick.is_some()), (format!("{name} = 6.8k\n"), true), "Escape keeps what was");
    let undo = |w: &mut Window<P>| w.click(Spot::Undo);
    undo(&mut w);
    assert_eq!(w.has(), "");
    let track = *w.desk.picture.slide;
    let along = |x: f32| pos2(track.min.x + x * track.width(), track.center().y);
    w.button(along(0.5), true);
    for i in 0..5 { let at = (along(0.55 + 0.05 * i as f32).to_vec2() * w.scale()).to_pos2(); w.pass(vec![Event::PointerMoved(at)]) }
    w.button(along(0.75), false);
    let dragged = w.has();
    assert!(dragged.starts_with(&format!("{name} = ")), "{dragged}");
    undo(&mut w);
    assert_eq!(w.has(), "", "a whole drag is one step");
    w.click(Spot::Redo);
    assert_eq!(w.has(), dragged);
    for _ in 0..2 { w.button(along(0.2), true); w.button(along(0.2), false) }
    w.desk.last_click = None;
    assert_eq!(w.has(), "", "a double click is the original");

    // out, bridged, put back
    w.click(Spot::Out);
    assert_eq!(w.has(), format!("{name} out\n"));
    w.click(Spot::Bridge);
    assert_eq!(w.has(), format!("{name} bridged\n"));
    w.click(Spot::Back);
    assert_eq!(w.has(), "");

    // one in line, which is then the chosen one and goes again
    let new = values::new()[1].1;
    w.click(Spot::Series(new));
    assert_eq!((w.has(), w.desk.pick.clone()), (format!("{name}.1 > {name}-a\nX1 + capacitor 10n {} {name}-a\n", p.ends[0]), Some(Pick::Part("X1".into()))));
    assert_eq!(w.desk.picture.at(w.desk.picture.place(&Spot::Part("X1".into())).unwrap()), Some(Spot::Part("X1".into())), "it is in the drawing");
    w.click(Spot::Out);
    assert_eq!((w.has(), w.desk.pick.clone()), (String::new(), None));

    // from wire to wire, and an end somewhere else
    w.click(Spot::Net(p.ends[0].clone()));
    w.click(Spot::Add(new));
    w.click(Spot::Cancel);
    w.click(Spot::Add(new));
    w.click(Spot::Net(GROUND.into()));
    assert_eq!(w.has(), format!("X1 + capacitor 10n {} ground\n", p.ends[0]));
    w.click(Spot::Stock);
    w.click(Spot::Part(name.clone()));
    w.click(Spot::Move(1));
    w.click(Spot::Net(GROUND.into()));
    assert_eq!(w.has(), format!("{name}.2 > ground\n"));
    w.click(Spot::Stock);
    w.key(egui::Key::Escape);
    assert!(w.desk.pick.is_none());

    // the ready-made ones, in and out
    for i in 0..c.wiring.ready.len() {
        w.choose(None, Some(i));
        let r = &c.wiring.ready[i];
        let at = w.desk.picture.spots().find(|s| s.1 == Spot::Try(i)).map(|s| s.0.center()).unwrap_or_else(|| panic!("{} is below the window's edge", r.name));
        w.click_at(at);
        assert!(c.wiring.has(i, stock, &c.bench.look().changes), "{}", r.name);
        w.click_at(at);
        assert_eq!(w.has(), "", "{}", r.name);
    }
    w.click(Spot::Even);
    assert!(c.bench.look().even);
    w.click(Spot::Even);
    w.click(Spot::Close);
    assert!(!c.is_open());
}

/// Drags that leave the window or pass what can't be.
fn drags<P: Params>(ed: &Editor<P>) {
    let c = ed.circuit.as_ref().unwrap();
    let stock = c.bench.stock();
    c.bench.original();
    let mut w = Window::new(ed, vec2(SIZE.0 as f32, SIZE.1 as f32));
    if let Some((_, knob)) = c.wiring.knobs.first() {
        let at = w.desk.picture.place(&Spot::Knob(*knob)).unwrap();
        w.button(at, true);
        w.pass(vec![Event::PointerMoved(((at - vec2(0.0, 20.0)).to_vec2() * w.scale()).to_pos2())]);
        w.pass(vec![Event::PointerGone]);
        assert_eq!(w.heard(), ["begin"], "the button is still down");
        w.button(at - vec2(0.0, 60.0), false);
        assert_eq!(w.heard(), ["end"]);
        w.desk.last_click = None;
    }
    // a diode across a supply burns when that goes up
    let Some(supply) = stock.parts.iter().find(|p| matches!(p.kind, Is::Supply(_))) else { return };
    let to = stock.with(&stock.with(&vec![], &supply.name, Change::Be(Is::Supply(1.0))), "X1", Change::Add(Is::Diode(&DIODES[0]), supply.ends.clone()));
    assert!(c.bench.set(to, true), "{:?}", c.bench.look().said);
    w.choose(Some(Pick::Part(supply.name.clone())), None);
    let before = w.has();
    let track = *w.desk.picture.slide;
    let along = |volts: f32| pos2(track.min.x + values::place(&Is::Supply(volts as f64)) * track.width(), track.center().y);
    w.button(along(6.0), true);
    assert!(matches!(c.bench.look().said, Said::Refused(_)) && w.has() == before, "{:?}", c.bench.look().said);
    let scale = w.scale();
    w.pass(vec![Event::PointerMoved((along(1.5).to_vec2() * scale).to_pos2())]);
    w.button(along(1.5), false);
    assert_ne!(w.has(), before);
    w.click(Spot::Undo);
    assert_eq!(w.has(), before, "one step back is where the drag began");
}
