//! For the tests of every synth and effect: labels and lit values on its panel, for every control in every state of it, and the glow of its keys.
use super::*;
pub use crate::circuit::check::circuit;
use draw::tip::Painted;
use egui::{Event, Shape};

/// A host that changes nothing.
pub(crate) struct Host;
impl GuiContext for Host {
    fn plugin_api(&self) -> PluginApi { PluginApi::Clap }
    fn request_resize(&self) -> bool { false }
    unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {}
    unsafe fn raw_set_parameter_normalized(&self, _: ParamPtr, _: f32) {}
    unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {}
    fn get_state(&self) -> nih_plug::prelude::PluginState { unimplemented!() }
    fn set_state(&self, _: nih_plug::prelude::PluginState) {}
}

/// The words in a picture, with their colours.
fn words(shape: &Shape, to: &mut Vec<(String, Color32)>) {
    match shape {
        Shape::Vec(all) => all.iter().for_each(|s| words(s, to)),
        Shape::Text(t) => to.push((t.galley.job.text.clone(), t.galley.job.sections.first().map_or(t.fallback_color, |s| s.format.color))),
        _ => {}
    }
}
fn rooms(shape: &Shape, to: &mut Vec<Rect>) {
    match shape {
        Shape::Vec(all) => all.iter().for_each(|s| rooms(s, to)),
        Shape::Text(t) => to.push(t.visual_bounding_rect()),
        _ => {}
    }
}
fn screen(size: (u32, u32), k: f32) -> Rect { Rect::from_min_size(Pos2::ZERO, vec2(size.0 as f32, size.1 as f32) * k) }

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    ctx.set_fonts(draw::fonts());
    ctx
}

/// A panel in a window of its own that nobody sees, with a mouse and a clock.
struct Window<'a, P: Params> {
    ed: &'a Editor<P>,
    ps: &'a [P1],
    ctx: egui::Context,
    view: View,
    deciders: Vec<usize>,
    picture: Vec<(String, Color32)>,
    /// Where those words are.
    rooms: Vec<Rect>,
}
impl<P: Params> Window<'_, P> {
    /// Whether it painted, and when it wants to look again.
    fn at(&mut self, time: f64, events: Vec<Event>) -> (bool, f64) {
        let size = self.ed.panel.size;
        let input = egui::RawInput { screen_rect: Some(screen(size, 1.0)), time: Some(time), events, ..Default::default() };
        let (ed, ps, view, deciders) = (self.ed, self.ps, &mut self.view, &self.deciders);
        let out = self.ctx.run(input, |ctx| frame(ctx, &ParamSetter::new(&Host), ed, ps, &[size], deciders, view));
        let again = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay.as_secs_f64();
        if out.shapes.is_empty() { return (false, again) }
        self.picture.clear();
        out.shapes.iter().for_each(|s| words(&s.shape, &mut self.picture));
        self.rooms.clear();
        out.shapes.iter().for_each(|s| rooms(&s.shape, &mut self.rooms));
        (true, again)
    }
    fn point(&mut self, time: f64, at: Pos2) -> (bool, f64) { self.at(time, vec![Event::PointerMoved(at)]) }
    /// What it says more often than `than` does.
    fn new_words(&self, than: &[(String, Color32)]) -> Vec<String> {
        let mut old: Vec<&str> = than.iter().map(|w| w.0.as_str()).collect();
        self.picture.iter().filter(|w| old.iter().position(|o| *o == w.0).map(|i| old.swap_remove(i)).is_none()).map(|w| w.0.clone()).collect()
    }
}

/// How long a value can be here.
fn longest(c: &Placed, i: usize, q: &P1) -> String {
    if let Kind::Pick(list) = c.kind && c.index == i { return list.iter().map(|s| s.label).max_by_key(|t| t.chars().count()).unwrap_or("").into() }
    let n = q.steps().unwrap_or(40).clamp(1, 128);
    (0..=n).map(|k| q.text(k as f32 / n as f32)).max_by_key(|t| t.chars().count()).unwrap_or_default()
}

/// One state of the panel.
struct State {
    size: (u32, u32),
    lid: bool,
    page: u8,
    module: Option<u8>,
    effects: bool,
    chosen: Option<(usize, u8)>,
}

/// The shapes, the lid, the pages, the modules, the parts that parameters choose, and the effects' board: each state once, not every combination.
fn states<P: Params>(ed: &Editor<P>, ps: &[P1]) -> Vec<State> {
    let shapes = ed.panel.shapes();
    let base = |size| State { size, lid: false, page: 0, module: None, effects: false, chosen: None };
    let last = shapes[shapes.len() - 1];
    let sections = || ed.panel.rows.iter().flatten();
    let mut all: Vec<State> = shapes.iter().map(|s| base(*s)).collect();
    if sections().any(|s| s.lid.is_some()) { all.push(State { lid: true, ..base(last) }) }
    let pages: std::collections::BTreeSet<u8> = sections().filter_map(|s| s.page).chain(if let Look::Studio(_) = ed.panel.style.look { 1..4 } else { 0..0 }).filter(|p| *p > 0).collect();
    let modules: std::collections::BTreeSet<u8> = sections().filter_map(|s| s.module).collect();
    for page in pages {
        all.push(State { page, ..base(last) });
        if let Look::Studio(_) = ed.panel.style.look && page != studio::SEQUENCER { all.extend(modules.iter().map(|m| State { page, module: Some(*m), ..base(last) })) }
    }
    for i in ed.panel.deciders() { all.extend((1..=ps[i].steps().unwrap_or(1)).map(|n| State { chosen: Some((i, n as u8)), ..base(last) })) }
    if !ed.pedals.is_empty() { all.push(State { effects: true, ..base(shapes[0]) }) }
    all
}

/// Paints the panel in this state, and asks about the picture.
fn paint<P: Params, T>(ctx: &egui::Context, ed: &Editor<P>, ps: &[P1], st: &State, k: f32, v: &View, ask: impl Fn(&egui::Context, &Layout) -> T) -> (T, Vec<(String, Color32)>) {
    let step = |i: usize| st.chosen.filter(|c| c.0 == i).map_or_else(|| (ps[i].value() * ps[i].steps().unwrap_or(1) as f32).round() as u8, |c| c.1);
    let l = Layout::new(&ed.panel, &ed.pedals, st.size, st.lid, st.page, st.module, 0, &step);
    for (i, a) in l.pedals.iter().enumerate() {
        for b in &l.pedals[..i] { assert!(!a.rect.shrink(0.1).intersects(b.rect.shrink(0.1)), "{}: {} and {} on the board overlap", ed.panel.name, ps[a.index].name(), ps[b.index].name()) }
    }
    let mut answer = None;
    let out = ctx.run(egui::RawInput { screen_rect: Some(screen(st.size, k)), ..Default::default() }, |ctx| {
        draw::panel(ctx, k, &ed.panel, &ed.pedals, &l, ps, &ed.surface, v, "Init", &ed.library, &ed.cables);
        answer = Some(ask(ctx, &l));
    });
    let mut said = Vec::new();
    out.shapes.iter().for_each(|s| words(&s.shape, &mut said));
    (answer.unwrap(), said)
}

fn view(st: &State) -> View {
    let mut v = View { lid: st.lid, effects: st.effects, glow: glow::Glow::fixed(false, false), ..Default::default() };
    (v.studio.page, v.studio.module, v.monitor.page) = (st.page, st.module, st.page);
    v
}

pub fn panel<P: Params>(ed: &Editor<P>) {
    let ps: Vec<P1> = ed.params.param_map().into_iter().map(|(id, ptr, _)| P1 { id, ptr }).collect();
    let ctx = context();
    let mut wrong = Vec::new();
    let mut pointed = Vec::new();
    for st in &states(ed, &ps) {
        for k in [MIN_SCALE, 1.0, MAX_SCALE] { places(&ctx, ed, &ps, st, k, &mut wrong) }
        same_words(&ctx, ed, &ps, st, &mut pointed);
    }
    wrong.sort();
    wrong.dedup();
    assert!(wrong.is_empty(), "{}: {} labels or values are in a wrong place:\n{}", ed.panel.name, wrong.len(), wrong.join("\n"));
    for st in &states(ed, &ps) { moves(&ctx, ed, &ps, st) }
    if ed.panel.style.look.is_effect() { return }
    for st in &states(ed, &ps) { glows(&ctx, ed, &ps, st) }
    presses(&ctx, ed, &ps, &states(ed, &ps)[0]);
    beyond(ed, &ps);
    asks(ed, &ps);
    mouse(ed, &ps);
    hardware(ed, &ps);
}

/// Every label is inside the panel and off its own control, at its longest; and so is every value, which also leaves other words and controls free.
fn places<P: Params>(ctx: &egui::Context, ed: &Editor<P>, ps: &[P1], st: &State, k: f32, wrong: &mut Vec<String>) {
    let found = paint(ctx, ed, ps, st, k, &view(st), |ctx, l| {
        let mut found = Vec::new();
        let p = draw::tip::pen(ctx, k, &ed.panel);
        let painted = Painted::new(ctx);
        let all = l.controls.iter().chain(l.pedals.iter().filter(|_| st.effects));
        let long = |c: &Placed| {
            let y = if let Kind::Stick(y) = c.kind { Some(y) } else { None };
            [Some(c.index), y].into_iter().flatten().map(|i| longest(c, i, &ps[i])).collect::<Vec<_>>()
        };
        let labels = all.clone().map(|c| (Hit::Control(c.index), c.rect, format!("{}  {}", ps[c.index].name(), long(c).join("   "))));
        let jacks = l.jacks.iter().map(|j| (Hit::Jack(j.index), Rect::from_center_size(pos2(j.x, j.y), vec2(9.0, 9.0)), format!("{}  from  {}", ed.cables.jacks()[j.index].name, ed.cables.jacks()[0].name)));
        for (h, r, text) in labels.chain(jacks) {
            if painted.room(h).is_none() { found.push(format!("{h:?} {text:?} isn't painted as a control")) }
            for x in [r.min.x + 1.0, r.center().x, r.max.x - 1.0] {
                let (label, _, room) = draw::tip::place(&p, l, &painted, h, pos2(x, r.center().y), text.clone(), None);
                if label.intersects(room) { found.push(format!("{h:?} at {k}: the label {text:?} is on its control, {label:?} on {room:?}")) }
                if !p.r(Rect::from_min_size(Pos2::ZERO, l.size)).contains_rect(label) { found.push(format!("{h:?} at {k}: the label {text:?} is off the panel")) }
            }
        }
        // the board hides what it lies over, and nothing of an effect's own plug-in is moved by hardware
        let on_board = |i: usize| l.pedals.iter().any(|c| c.index == i);
        let mapped = |c: &Placed| !ed.panel.style.look.is_effect() && on_board(c.index) == st.effects;
        let lit = draw::tip::values(&p, l, &painted, &|i| ps[i].name().into(), &|c| mapped(c).then(|| long(c).join("  ")).filter(|t| !t.is_empty()));
        let list = std::env::var_os("LIST_VALUES").is_some() && k == 1.0;
        for (n, x) in lit.iter().enumerate() {
            let what = format!("{} {:?} at {k}", x.control, ps[x.control].name());
            if list && x.place.is_none() { println!("BESIDE {}: {} ({})", ed.panel.name, ps[x.control].name(), l.controls.iter().chain(&l.pedals).find(|c| c.index == x.control).map_or("", |c| c.label)) }
            if !p.r(Rect::from_min_size(Pos2::ZERO, l.size)).contains_rect(x.rect) { found.push(format!("{what}: the value is off the panel")) }
            let Some((left, right)) = x.place else { continue };
            if x.rect.min.x < left - 0.1 || x.rect.max.x > right + 0.1 { found.push(format!("{what}: the value {:?} spills, {:?} in {left}..{right}", x.text(), x.rect)) }
            for y in lit[..n].iter().filter(|y| y.place.is_some()) {
                if x.rect.shrink(0.5).intersects(y.rect.shrink(0.5)) { found.push(format!("{what}: its value {:?} {:?} is on {:?} of {:?}", x.text(), x.rect, y.rect, ps[y.control].name())) }
            }
        }
        found
    }).0;
    wrong.extend(found.into_iter().map(|f| format!("{:?} page {} module {:?} chosen {:?}: {f}", st.size, st.page, st.module, st.chosen)));
}

/// Pointing at a control changes no word on the panel. Each is asked once: `pointed` has those that were there in another state.
fn same_words<P: Params>(ctx: &egui::Context, ed: &Editor<P>, ps: &[P1], st: &State, pointed: &mut Vec<Hit>) {
    let ask = |_: &egui::Context, l: &Layout| l.controls.iter().chain(l.pedals.iter().filter(|_| st.effects)).map(|c| Hit::Control(c.index)).chain(l.jacks.iter().map(|j| Hit::Jack(j.index))).collect::<Vec<_>>();
    let (all, before) = paint(ctx, ed, ps, st, 1.0, &view(st), ask);
    let before: Vec<String> = before.into_iter().map(|w| w.0).collect();
    for h in all {
        if pointed.contains(&h) { continue }
        pointed.push(h);
        let after = paint(ctx, ed, ps, st, 1.0, &View { hover: Some(h), ..view(st) }, |_, _| ()).1;
        assert!(after.into_iter().map(|w| w.0).eq(before.iter().cloned()), "{}: pointing at {h:?} changes what the panel says", ed.panel.name);
    }
}

fn window<'a, P: Params>(ed: &'a Editor<P>, ps: &'a [P1]) -> Window<'a, P> {
    let mut w = Window { ed, ps, ctx: context(), view: View { glow: glow::Glow::fixed(false, false), ..Default::default() }, deciders: ed.panel.deciders(), picture: Vec::new(), rooms: Vec::new() };
    w.at(0.0, Vec::new());
    w
}

/// The mouse rests on a control for half a second, and leaves.
fn mouse<P: Params>(ed: &Editor<P>, ps: &[P1]) {
    let mut w = window(ed, ps);
    let l = w.view.layout.as_ref().unwrap().3.clone();
    let look = ed.panel.style.look;
    let Some((at, i)) = l.controls.iter().find_map(|c| (l.hit(look, false, c.rect.center()) == Some(Hit::Control(c.index))).then_some((c.rect.center(), c.index))) else { panic!("no control to point at") };
    let label = tip::words(Hit::Control(i), look, &l, ps, &ed.cables).unwrap();
    let before = w.picture.clone();
    w.point(1.0, at);
    w.at(1.2, Vec::new());
    let (painted, again) = w.at(1.25, Vec::new());
    assert!(!painted && (0.2..=0.26).contains(&again), "{}: it looks again when the label is due, not in {again} s", ed.panel.name);
    w.at(1.49, Vec::new());
    assert_eq!(w.new_words(&before), Vec::<String>::new(), "{}: too soon", ed.panel.name);
    w.at(1.51, Vec::new());
    assert_eq!(w.new_words(&before), [label], "{}: only the label is new", ed.panel.name);
    w.at(1.6, Vec::new());
    let (painted, again) = w.at(1.7, Vec::new());
    assert!(!painted && again > 1e6, "{}: at rest it neither paints nor asks to, but in {again} s", ed.panel.name);
    w.at(9.0, vec![Event::PointerGone]);
    assert_eq!(w.picture, before, "{}: the label is gone", ed.panel.name);
}

/// Hardware moves two controls: their names give way to their values and come back. Nothing else does that.
fn hardware<P: Params>(ed: &Editor<P>, ps: &[P1]) {
    let mut w = window(ed, ps);
    let l = w.view.layout.as_ref().unwrap().3.clone();
    let sh = &ed.surface;
    let before = w.picture.clone();
    let mut surface = synth_surface::Surface::default();
    let two: Vec<&Placed> = l.controls.iter().filter(|c| sh.bound(c.index)).take(2).collect();
    // from outside, by automation and with the wheels
    for (n, c) in two.iter().enumerate() {
        surface.value(sh, c.index, ps[c.index].value());
        sh.drive(c.index, ps[c.index].value(), ps[c.index].value());
        surface.value(sh, c.index, 1.0 - 0.1 * n as f32);
        surface.value(sh, c.index, ps[c.index].value());
    }
    assert!(!surface.cc(sh, 0, 1, 0.5, |_| 0.0, |_| None), "{}: the modulation wheel is bound", ed.panel.name);
    sh.show_wheel(0, 0.0);
    w.at(0.1, Vec::new());
    assert!(!w.view.lit.any(), "{}: only hardware lights a value", ed.panel.name);
    let turn = |s: &mut synth_surface::Surface, c: &Placed| {
        let (ch, cc) = (0..16).flat_map(|ch| (0..120).map(move |cc| (ch, cc))).find(|(ch, cc)| sh.binds(*ch, *cc) == Some(c.index)).unwrap();
        s.cc(sh, ch, cc, ps[c.index].value(), |i| ps[i].value(), |i| ps[i].steps());
    };
    if two.len() < 2 { return }
    turn(&mut surface, two[0]);
    turn(&mut surface, two[1]);
    w.at(0.2, Vec::new());
    assert!(two.iter().all(|c| w.view.lit.has(c.index)), "{}: two at once", ed.panel.name);
    let lit = w.new_words(&before);
    assert!((1..=2).contains(&lit.len()), "{}: {lit:?} are new", ed.panel.name);
    w.at(0.9, Vec::new());
    assert_eq!(w.new_words(&before), lit);
    w.at(1.01, Vec::new());
    assert_eq!(w.picture, before, "{}: the names are back", ed.panel.name);
}

/// How hard the keys are struck here.
const HARD: f32 = 0.5;
/// Everything a panel paints in this state, with these keys playing.
fn shapes<P: Params>(ctx: &egui::Context, ed: &Editor<P>, ps: &[P1], st: &State, keys: u128, glow: bool) -> (Vec<Shape>, Vec<(u128, Rect)>) {
    ed.surface.set_sounding(keys);
    for k in (0..128).filter(|k| keys >> k & 1 == 1) { ed.surface.strike(k, HARD) }
    let mut v = View { glow: glow::Glow::fixed(glow, false), ..view(st) };
    let played = draw::glow::played(ed.panel.style.look, ps, &ed.surface, &v);
    v.glow.keys.play(&played, 0.0);
    let (all, l) = drawn(ctx, ed, ps, st, &v);
    ed.surface.set_sounding(0);
    (all, draw::glow::places(ed.panel.style.look, &l, HARD))
}
fn drawn<P: Params>(ctx: &egui::Context, ed: &Editor<P>, ps: &[P1], st: &State, v: &View) -> (Vec<Shape>, Layout) {
    let step = |i: usize| st.chosen.filter(|c| c.0 == i).map_or_else(|| (ps[i].value() * ps[i].steps().unwrap_or(1) as f32).round() as u8, |c| c.1);
    let l = Layout::new(&ed.panel, &ed.pedals, st.size, st.lid, st.page, st.module, 0, &step);
    let out = ctx.run(egui::RawInput { screen_rect: Some(screen(st.size, 1.0)), ..Default::default() }, |ctx| {
        draw::panel(ctx, 1.0, &ed.panel, &ed.pedals, &l, ps, &ed.surface, v, "Init", &ed.library, &ed.cables);
    });
    (out.shapes.into_iter().map(|s| s.shape).collect(), l)
}

/// Each key that plays, alone and in a chord, gets its light and nothing else does; without the setting there is none.
fn glows<P: Params>(ctx: &egui::Context, ed: &Editor<P>, ps: &[P1], st: &State) {
    let name = ed.panel.name;
    let (still, places) = shapes(ctx, ed, ps, st, 0, false);
    assert!(places.len() >= 10, "{name}: {} places for a glow", places.len());
    assert!(shapes(ctx, ed, ps, st, 0, true).0 == still, "{name}: nothing plays, so nothing glows");
    let ones = places.iter().map(|p| 1 << p.0.trailing_zeros());
    for keys in ones.chain([places.iter().step_by(4).fold(0, |a, p| a | p.0)]) {
        let (off, on) = (shapes(ctx, ed, ps, st, keys, false).0, shapes(ctx, ed, ps, st, keys, true).0);
        // what is new is in one piece: the light, over the panel and under the effects' board
        let first = off.iter().zip(&on).position(|(a, b)| a != b).unwrap_or(off.len());
        let new = &on[first..first + on.len() - off.len()];
        assert!(!new.is_empty() && on[first + new.len()..] == off[first..], "{name}: key {keys:b} changes the panel's own drawing");
        let lit: Vec<Rect> = places.iter().filter(|p| p.0 & keys != 0).map(|p| p.1).collect();
        for s in new {
            let r = s.visual_bounding_rect();
            assert!(lit.iter().any(|l| l.expand(26.0).contains_rect(r)), "{name}: light at {r:?}, but {lit:?} play");
            // the light of the key itself, which is solid, stays on it
            if let Shape::Mesh(_) = s { assert!(lit.iter().any(|l| l.expand(0.1).contains_rect(r)), "{name}: {r:?} is off its key") }
        }
        for l in &lit { assert!(new.iter().any(|s| matches!(s, Shape::Mesh(_)) && l.expand(0.1).contains_rect(s.visual_bounding_rect())), "{name}: {l:?} plays and is dark") }
    }
}

/// Each control that moves gets a light of its own, under it, and nothing else changes; without the setting there is none.
fn moves<P: Params>(ctx: &egui::Context, ed: &Editor<P>, ps: &[P1], st: &State) {
    let name = ed.panel.name;
    let paint = |on: bool, moved: &[usize]| {
        let mut v = View { glow: glow::Glow::fixed(false, on), ..view(st) };
        // one by one, as hands do
        let mut at = vec![0.5; ps.len()];
        v.glow.watch(at.iter().copied(), 0);
        for i in moved {
            at[*i] = 0.6;
            v.glow.watch(at.iter().copied(), 0);
        }
        drawn(ctx, ed, ps, st, &v)
    };
    let (still, l) = paint(true, &[]);
    let mut all: Vec<&Placed> = if st.effects { l.pedals.iter().collect() } else { l.controls.iter().collect() };
    all.sort_by_key(|c| c.index);
    all.dedup_by_key(|c| c.index);
    let every: Vec<usize> = all.iter().map(|c| c.index).collect();
    assert!(paint(false, &every).0 == still, "{name}: a light without the setting");
    let lights = |moved: &[usize]| -> Vec<Rect> {
        let now = paint(true, moved).0;
        assert_eq!(now.len(), still.len(), "{name}");
        still.iter().zip(&now).filter(|(a, b)| a != b).flat_map(|(a, b)| {
            let mut under = Vec::new();
            let mut b = b;
            while let (true, Shape::Vec(two)) = (b != a, b) {
                assert_eq!(two.len(), 2, "{name}: more than a light is new");
                under.push(two[0].visual_bounding_rect());
                b = &two[1];
            }
            assert!(b == a, "{name}: the control itself is drawn another way");
            under
        }).collect()
    };
    let near = |c: &Placed, r: &Rect| r.intersects(c.rect) && c.rect.expand(34.0).contains_rect(*r);
    let lit = lights(&every);
    let dark: Vec<(&str, Rect, Option<&Rect>)> = all.iter().filter(|c| !lit.iter().any(|r| near(c, r))).map(|c| (ps[c.index].name(), c.rect, lit.iter().find(|r| r.contains(c.rect.center())))).collect();
    assert!(dark.is_empty() && lit.len() == all.len(), "{name}: {} lights for {} controls, and not at {dark:?}", lit.len(), all.len());
    for c in all.iter().step_by(all.len().div_ceil(4).max(1)) {
        let one = lights(&[c.index]);
        assert!(one.len() == 1 && near(c, &one[0]), "{name}: {} moves, and the light is at {one:?}", ps[c.index].name());
    }
}

/// A note that the panel has no key for shows all the same: on the keys, in another octave that is told, or by its name at their end. A click still
/// plays what the key says, and without the setting the keys stay where they are.
fn beyond<P: Params>(ed: &Editor<P>, ps: &[P1]) {
    let (name, look, sh) = (ed.panel.name, ed.panel.style.look, &ed.surface);
    if let Look::Machines(_) = look { return }
    let mut w = window(ed, ps);
    let own = w.view.layout.as_ref().unwrap().3.clone();
    let keys = draw::glow::places(look, &own, HARD).iter().fold(0, |k, p| k | p.0);
    let (first, last) = (keys.trailing_zeros() as u8, 127 - keys.leading_zeros() as u8);
    let before = w.picture.clone();
    let mut covers = Vec::new();
    let out = [0, first.saturating_sub(13), first.saturating_sub(1), last + 1, last + 13, 127].map(|n| n.min(127));
    for (i, n) in out.into_iter().enumerate().filter(|n| !(first..=last).contains(&n.1)) {
        sh.set_sounding(1 << n);
        sh.strike(n, HARD);
        w.view.glow = glow::Glow::fixed(false, false);
        w.at(i as f64 + 1.0, Vec::new());
        assert!(w.view.layout.as_ref().unwrap().3.keys == own.keys && w.new_words(&before).is_empty(), "{name}: without the setting nothing moves");
        w.view.glow = glow::Glow::fixed(true, false);
        w.at(i as f64 + 1.1, Vec::new());
        let l = w.view.layout.as_ref().unwrap().3.clone();
        let (new, by) = (w.new_words(&before), w.view.glow.by);
        let on_keys = draw::glow::places(look, &l, HARD).iter().any(|p| p.0 >> n & 1 == 1);
        assert!(on_keys || new.contains(&look.note(n)), "{name}: note {n} shows nowhere: {new:?}");
        assert_eq!(new.iter().any(|t| t.contains("octave")), by != 0, "{name}: {by} octaves, and it says {new:?}");
        // the plates with that are beside the keys, on nothing else
        for t in new.iter().filter(|t| t.contains("octave") || **t == look.note(n)) {
            // the panel itself may say the same elsewhere
            let (i, r) = w.rooms.iter().enumerate().rfind(|(i, _)| w.picture[*i].0 == *t).unwrap();
            let keys = draw::glow::places(look, &l, HARD).into_iter().map(|p| p.1);
            let other = w.rooms.iter().enumerate().filter(|o| o.0 != i).map(|o| *o.1);
            let covered: Vec<Rect> = keys.chain(other).chain(l.controls.iter().map(|c| c.rect)).filter(|o| o.intersect(r.shrink(1.0)).is_positive()).collect();
            if !covered.is_empty() { covers.push(format!("{} at {r:?} is over {covered:?}", w.picture[i].0)) }
        }
        assert!(look.has_octaves() || by == 0, "{name}");
        if by == 0 { continue }
        assert!(l.keys.iter().zip(&own.keys).all(|(a, b)| a.0 as i32 == b.0 as i32 + 12 * by as i32 && (a.1, a.2) == (b.1, b.2)), "{name}: another octave, in the same places");
        let (key, r, _) = l.keys[0];
        let at = pos2(r.center().x, r.max.y - 4.0);
        let click = |w: &mut Window<P>, t: f64, pressed| w.at(t, vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]);
        click(&mut w, i as f64 + 1.2, true);
        assert_eq!(sh.panel_note.load(Relaxed), key, "{name}: a click plays the key it is on");
        // what comes meanwhile doesn't move the key from under the mouse
        sh.set_sounding(1 << (key as i32 - 12 * by as i32));
        w.at(i as f64 + 1.3, Vec::new());
        assert_eq!(w.view.glow.by, by, "{name}");
        click(&mut w, i as f64 + 1.4, false);
        assert_eq!(sh.panel_note.load(Relaxed), 0xff, "{name}");
    }
    sh.set_sounding(0);
    assert!(covers.is_empty(), "{name}: {covers:#?}");
}

/// Pressure colours the key it is on, and with the channel's all that play.
fn presses<P: Params>(ctx: &egui::Context, ed: &Editor<P>, ps: &[P1], st: &State) {
    let places = shapes(ctx, ed, ps, st, 0, false).1;
    let keys = [places[0].0, places[5].0].map(|k| k.trailing_zeros() as u8);
    let both = 1 << keys[0] | 1 << keys[1];
    let paint = || shapes(ctx, ed, ps, st, both, true).0;
    let amber = paint();
    let changed = |now: &[Shape]| -> Vec<bool> {
        let new: Vec<Rect> = amber.iter().zip(now).filter(|(a, b)| a != b).map(|p| p.1.visual_bounding_rect()).collect();
        keys.iter().map(|k| places.iter().any(|p| p.0 >> k & 1 == 1 && new.iter().any(|r| p.1.expand(26.0).contains_rect(*r)))).collect()
    };
    ed.surface.press(Some(keys[0]), 0.7);
    assert_eq!(changed(&paint()), [true, false], "{}: one key is pressed", ed.panel.name);
    ed.surface.let_up();
    ed.surface.press(None, 0.7);
    assert_eq!(changed(&paint()), [true, true], "{}: the channel is", ed.panel.name);
    ed.surface.let_up();
    assert!(paint() == amber, "{}", ed.panel.name);
}

/// A right-click on a key opens the box, a click on one of its lines turns that glow on, and one beside it only closes it.
fn asks<P: Params>(ed: &Editor<P>, ps: &[P1]) {
    let mut w = window(ed, ps);
    let l = w.view.layout.as_ref().unwrap().3.clone();
    let at = draw::glow::places(ed.panel.style.look, &l, HARD).iter().map(|p| p.1.center() + vec2(0.0, 0.4 * p.1.height())).find(|p| l.hit(ed.panel.style.look, false, *p).is_some_and(played_with)).expect("a key to click");
    let click = |w: &mut Window<P>, t: f64, at: Pos2, button| for (i, pressed) in [true, false].into_iter().enumerate() {
        w.at(t + 0.1 * i as f64, vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button, pressed, modifiers: Default::default() }]);
    };
    let says = |w: &Window<P>| [&glow::PLAYED_KEYS, &glow::MOVED_CONTROLS].map(|g| w.picture.iter().any(|t| t.0 == g.label)) == [true; 2];
    let on = |w: &mut Window<P>| [w.view.glow.setting.on(), w.view.glow.moving.on()];
    click(&mut w, 1.0, at, egui::PointerButton::Secondary);
    let r = w.view.asks.unwrap_or_else(|| panic!("{}: no box", ed.panel.name));
    assert!(says(&w) && Rect::from_min_size(Pos2::ZERO, l.size).contains_rect(r) && !r.contains(at));
    let off = pos2(l.size.x / 2.0, 6.0);
    click(&mut w, 2.0, off, egui::PointerButton::Primary);
    assert!(w.view.asks.is_none() && !says(&w) && on(&mut w) == [false; 2]);
    for (i, now) in [(1, [false, true]), (0, [true, true]), (1, [true, false])] {
        click(&mut w, 3.0 + i as f64, at, egui::PointerButton::Secondary);
        click(&mut w, 3.5 + i as f64, draw::glow::lines(r).nth(i).unwrap().center(), egui::PointerButton::Primary);
        assert!(w.view.asks.is_none() && on(&mut w) == now && ed.surface.panel_note.load(Relaxed) == 0xff, "{}: it is on, and no key was played", ed.panel.name);
    }
}
