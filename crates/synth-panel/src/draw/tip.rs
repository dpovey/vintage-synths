//! The small label beside a control, and the values of the controls that hardware moves, in the place of their printed names. Every look has both from
//! here: a look only says which control it is painting (`Pen::own`), and what it painted then says how much room that takes and where its name is.
use super::*;
use crate::tip::value;

/// What was painted for each control and jack: from this shape to before that one, and the ink its words are in.
type Marks = Vec<(Hit, usize, usize, Color32)>;

fn store() -> egui::Id { egui::Id::new("what was painted for which") }
fn next(ctx: &egui::Context) -> usize {
    ctx.graphics(|g| g.get(LayerId::background()).map_or(0, |l| l.next_idx().0))
}

/// While this lives, what is painted belongs to one control or jack.
pub(super) struct Own {
    ctx: egui::Context,
    hit: Hit,
    ink: Color32,
    from: usize,
}
impl Drop for Own {
    fn drop(&mut self) {
        let to = next(&self.ctx);
        self.ctx.data_mut(|d| d.get_temp_mut_or_default::<Marks>(store()).push((self.hit, self.from, to, self.ink)));
    }
}
impl Pen {
    #[must_use]
    pub(super) fn own(&self, c: &Placed) -> Own { self.owns(Hit::Control(c.index), self.ink()) }
    #[must_use]
    pub(super) fn owns(&self, hit: Hit, ink: Color32) -> Own {
        Own { ctx: self.p.ctx().clone(), hit, ink, from: next(self.p.ctx()) }
    }
}
pub(super) fn begin(ctx: &egui::Context) { ctx.data_mut(|d| d.remove::<Marks>(store())) }

/// Words on the panel.
#[derive(Clone)]
struct Print {
    at: usize,
    text: String,
    font: FontId,
    ink: Color32,
    rect: Rect,
    upright: bool,
}
/// Everything that was painted, in screen points.
pub(crate) struct Painted {
    marks: Marks,
    /// Each shape's room, and whether it hides what is under it.
    rooms: Vec<(Rect, bool)>,
    prints: Vec<Print>,
    /// Printed lines and the edges of frames.
    lines: Vec<(usize, Rect)>,
}
impl Painted {
    pub fn new(ctx: &egui::Context) -> Self {
        let marks = ctx.data(|d| d.get_temp::<Marks>(store())).unwrap_or_default();
        let (mut rooms, mut prints, mut lines) = (Vec::new(), Vec::new(), Vec::new());
        ctx.graphics(|g| for (at, c) in g.get(LayerId::background()).into_iter().flat_map(|l| l.all_entries()).enumerate() {
            let rect = c.shape.visual_bounding_rect().intersect(c.clip_rect);
            let solid = match &c.shape {
                Shape::Rect(r) => r.fill.a() == 255 && r.blur_width == 0.0,
                // painted from side to side, not a disc
                Shape::Mesh(m) => m.vertices.len() % 2 == 0 && m.vertices.iter().all(|v| v.color.a() == 255 && (v.pos.x == rect.min.x || v.pos.x == rect.max.x)),
                _ => false,
            };
            rooms.push((rect, solid));
            match &c.shape {
                Shape::LineSegment { .. } => lines.push((at, rect)),
                Shape::Rect(r) if r.stroke.width > 0.0 => {
                    let (a, b, w) = (rect.min, rect.max, r.stroke.width);
                    lines.extend([[a, pos2(b.x, a.y + w)], [pos2(a.x, b.y - w), b], [a, pos2(a.x + w, b.y)], [pos2(b.x - w, a.y), b]].map(|[a, b]| (at, Rect::from_min_max(a, b))));
                }
                _ => {}
            }
            if let Shape::Text(t) = &c.shape && let Some(s) = t.galley.job.sections.first() {
                let ink = t.override_text_color.unwrap_or(if s.format.color == Color32::PLACEHOLDER { t.fallback_color } else { s.format.color });
                prints.push(Print { at, text: t.galley.job.text.clone(), font: s.format.font_id.clone(), ink, rect, upright: t.angle == 0.0 });
            }
        });
        Self { marks, rooms, prints, lines }
    }
    fn of(&self, h: Hit) -> impl Iterator<Item = &(Hit, usize, usize, Color32)> {
        self.marks.iter().filter(move |m| m.0 == h && m.2 > m.1)
    }
    /// How much room something takes, with its scale and its name.
    pub fn room(&self, h: Hit) -> Option<Rect> {
        let r = self.of(h).flat_map(|m| &self.rooms[m.1..m.2]).map(|r| r.0).filter(|r| r.is_positive()).fold(Rect::NOTHING, |a, b| a.union(b));
        r.is_positive().then_some(r)
    }
    /// What something that has no place of its own is to leave free: the words and what belongs to a control or a jack; and the lines, if it can.
    pub fn taken(&self) -> (Vec<Rect>, Vec<Rect>) {
        let owned = self.marks.iter().filter_map(|m| self.room(m.0));
        (self.prints.iter().map(|t| t.rect).chain(owned).collect(), self.lines.iter().map(|x| x.1).collect())
    }
    /// A control's printed name, line by line. A name that is a sign, or that several share, isn't there.
    fn name(&self, c: &Placed) -> Option<Vec<&Print>> {
        let plain = |t: &str| t.trim().to_lowercase();
        // `~` begins a sign, which stays
        let lines: Vec<String> = c.label.split('\n').map(|t| plain(t.split('~').next().unwrap_or(""))).filter(|t| !t.is_empty()).collect();
        let (whole, short) = (plain(c.label), plain(&pedals::short(c.label)));
        let mine: Vec<&Print> = self.prints.iter().filter(|t| t.upright && self.of(Hit::Control(c.index)).any(|m| (m.1..m.2).contains(&t.at))).collect();
        for all in [vec![whole], vec![short], lines] {
            let found: Vec<&Print> = all.iter().flat_map(|line| {
                let first = mine.iter().find(|t| plain(&t.text) == *line);
                // some print is painted twice, a hair apart, to look bold
                mine.iter().filter(move |t| first.is_some_and(|f| f.text == t.text && f.rect.center().distance(t.rect.center()) < 3.0)).copied()
            }).collect();
            if !all.is_empty() && !all[0].is_empty() && all.iter().all(|line| found.iter().any(|t| plain(&t.text) == *line)) { return Some(found) }
        }
        None
    }
    fn owned(&self, at: usize) -> bool { self.marks.iter().any(|m| (m.1..m.2).contains(&at)) }
    /// The name of a control without a label: print that belongs to nothing else, over or under its middle, and is a part of the parameter's name.
    fn heading(&self, p: &Pen, l: &Layout, c: &Placed, named: &dyn Fn(usize) -> String) -> Option<Vec<&Print>> {
        let fits = |i: usize, t: &Print| format!(" {} ", named(i).to_lowercase()).contains(&format!(" {} ", t.text.trim().to_lowercase()));
        let far = |t: &Print, c: &Placed| (t.rect.min.y - p.r(c.rect).max.y).max(p.r(c.rect).min.y - t.rect.max.y);
        let aside = |t: &Print, c: &Placed| (t.rect.center().x - p.r(c.rect).center().x).abs();
        // print that is as near to another control and may be meant for that too stays
        let shared = |t: &Print| l.controls.iter().any(|o| o.index != c.index && fits(o.index, t) && far(t, o) <= far(t, c) + p.s && aside(t, o) < 60.0 * p.s);
        let near = |t: &&Print| t.upright && t.text.chars().any(char::is_alphabetic) && aside(t, c) < 2.0 * p.s && far(t, c) < 45.0 * p.s;
        let mut all: Vec<&Print> = self.prints.iter().filter(near).filter(|t| fits(c.index, t) && !self.owned(t.at) && !shared(t)).collect();
        all.sort_by(|a, b| far(a, c).total_cmp(&far(b, c)));
        let first = *all.first()?;
        all.retain(|t| t.text == first.text && t.rect.center().distance(first.rect.center()) < 3.0);
        Some(all)
    }
}

/// Puts something of this size beside `room`: above it if it can, else below, or to the right or left, inside `within`. `x` is where along a wide
/// room the mouse is. If there is a choice, it covers as little as it can of `avoid`.
pub(super) fn beside(size: Vec2, room: Rect, x: f32, within: Rect, gap: f32, avoid: &[Rect]) -> Option<Rect> {
    let half = size / 2.0;
    let x = if room.width() > 3.0 * size.x { x } else { room.center().x };
    let inside = |c: Pos2| pos2(
        c.x.clamp(within.min.x + half.x, (within.max.x - half.x).max(within.min.x + half.x)),
        c.y.clamp(within.min.y + half.y, (within.max.y - half.y).max(within.min.y + half.y)),
    );
    let y = room.center().y;
    let places = [pos2(x, room.min.y - gap - half.y), pos2(x, room.max.y + gap + half.y), pos2(room.max.x + gap + half.x, y), pos2(room.min.x - gap - half.x, y)];
    let covered = |r: &Rect| avoid.iter().map(|a| a.intersect(*r)).filter(|a| a.is_positive()).map(|a| a.area()).sum::<f32>();
    places.map(|c| Rect::from_center_size(inside(c), size)).into_iter().filter(|r| !r.intersects(room)).min_by(|a, b| covered(a).total_cmp(&covered(b)))
}

/// The first of these faces that has every letter.
fn face(ctx: &egui::Context, first: FontId, text: &str) -> FontId {
    let faces = [first.clone(), FontId::new(first.size, diagram::lettering()), FontId::proportional(first.size)];
    ctx.fonts(|f| faces.iter().find(|x| f.has_glyphs(x, text)).cloned()).unwrap_or(faces[2].clone())
}

/// The size of the label's letters at this scale of the panel, on the screen.
fn letters(s: f32) -> f32 { (11.0 * s).clamp(11.0, 18.0) }

/// Where the label for `text` goes, and its words.
fn plate(p: &Pen, text: String, room: Rect, mouse: Pos2, panel: Rect, display: Rect) -> (Rect, Arc<egui::Galley>) {
    let size = letters(p.s);
    let k = size / 11.0;
    let font = face(p.p.ctx(), FontId::new(size, diagram::lettering()), &text);
    let words = p.p.layout_no_wrap(text, font, Color32::from_rgb(0xf4, 0xef, 0xe2));
    let wide = words.size() + vec2(13.0, 6.0) * k;
    let within = panel.shrink(3.0);
    let r = beside(wide, room, mouse.x, within, 4.0 * k, &[display]);
    (r.unwrap_or(Rect::from_center_size(within.center(), wide)), words)
}

/// How much room the thing under the label takes on the screen.
fn taken(p: &Pen, l: &Layout, painted: &Painted, what: Hit, mouse: Pos2) -> Rect {
    painted.room(what).unwrap_or(Rect::NOTHING).union(match what {
        Hit::Control(i) => l.pedals.iter().chain(&l.controls).find(|c| c.index == i).map_or(Rect::NOTHING, |c| p.r(c.rect)),
        Hit::Jack(_) => Rect::NOTHING,
        // a hole, a line or an area is what is close to the mouse
        _ => Rect::from_center_size(p.at(mouse), Vec2::splat(18.0 * p.s)),
    })
}

/// The label for `text`, its words, and the room it leaves free. `before` is what it left free until now, in design points.
pub(crate) fn place(p: &Pen, l: &Layout, painted: &Painted, what: Hit, mouse: Pos2, text: String, before: Option<Rect>) -> (Rect, Arc<egui::Galley>, Rect) {
    let room = before.map_or(Rect::NOTHING, |r| p.r(r)).union(taken(p, l, painted, what, mouse));
    let (r, words) = plate(p, text, room, p.at(mouse), p.r(Rect::from_min_size(Pos2::ZERO, l.size)), p.r(l.display));
    (r, words, room)
}
pub(crate) fn pen(ctx: &egui::Context, s: f32, def: &Panel) -> Pen { Pen { p: ctx.layer_painter(LayerId::background()), s, style: def.style } }

/// The label, over everything.
pub(super) fn label(p: &Pen, l: &Layout, painted: &Painted, v: &View, text: String) {
    let Some((what, mouse)) = v.tip.shown() else { return };
    let (r, words, room) = place(p, l, painted, what, mouse, text, v.tip.room.get());
    v.tip.room.set(Some(Rect::from_min_max((room.min.to_vec2() / p.s).to_pos2(), (room.max.to_vec2() / p.s).to_pos2())));
    let k = letters(p.s) / 11.0;
    p.p.rect(r, 3.0 * k, Color32::from_rgb(0x0d, 0x0d, 0x0f), Stroke::new(1.0f32, Color32::from_rgb(0x8b, 0x87, 0x7c)), StrokeKind::Inside);
    p.p.galley(r.center() - words.size() / 2.0, words, Color32::WHITE);
}

/// A value in a control's printed name's place, or beside a control without one.
#[derive(Debug)]
pub(crate) struct Said {
    pub control: usize,
    pub rect: Rect,
    /// It stands where the name was, between these two.
    pub place: Option<(f32, f32)>,
    text: String,
    font: FontId,
    colour: Color32,
    /// The shapes that go, and the one it takes the place of.
    gone: Vec<usize>,
    over: usize,
}
impl Said {
    pub fn text(&self) -> &str { &self.text }
}

/// Lit print: amber, or a deep shade of it where the panel is pale and its print dark.
fn lit(ink: Color32) -> Color32 {
    let bright = 0.30 * ink.r() as f32 + 0.59 * ink.g() as f32 + 0.11 * ink.b() as f32;
    if bright > 110.0 { Color32::from_rgb(0xff, 0xc2, 0x4a) } else { Color32::from_rgb(0xb0, 0x3c, 0x00) }
}

/// The same, shorter each time; and the bare number, for a place where nothing else fits: 500 may be milliseconds and 1.00 seconds.
fn shorter(t: &str) -> (Vec<String>, Option<String>) {
    // a dial's own number comes before what it means: the panel has that number too
    let last = t.rsplit("  ").next().unwrap_or(t);
    let mut all = vec![t.to_string(), last.to_string(), last.replace(' ', "")];
    all.dedup();
    let number: String = last.chars().take_while(|c| c.is_ascii_digit() || "+-−.".contains(*c)).collect();
    let bare = number.chars().any(|c| c.is_ascii_digit()) && number.len() < last.len();
    (all, bare.then_some(number))
}

/// Below this share of the name's size a value is written beside the control instead.
const LEAST: f32 = 0.6;
/// And so is one whose letters would be smaller than this on the screen, unless the name's are.
const SMALLEST: f32 = 6.0;

/// Where the values of these controls go. `say` gives a control's words, or nothing if it isn't one of them.
pub(crate) fn values(p: &Pen, l: &Layout, painted: &Painted, named: &dyn Fn(usize) -> String, say: &dyn Fn(&Placed) -> Option<String>) -> Vec<Said> {
    let ctx = p.p.ctx();
    let panel = p.r(Rect::from_min_size(Pos2::ZERO, l.size));
    let measure = |t: &str, f: &FontId| p.p.layout_no_wrap(t.into(), f.clone(), Color32::WHITE).size();
    let wanted = l.controls.iter().chain(&l.pedals).filter_map(|c| Some((c, say(c)?)));
    wanted.filter_map(|(c, text)| {
        let h = Hit::Control(c.index);
        let (_, _, end, ink) = *painted.of(h).last()?;
        let is = |t: String, font: FontId, rect: Rect, colour: Color32| Said { control: c.index, rect, place: None, text: t, font, colour, gone: Vec::new(), over: end - 1 };
        if let Some(name) = painted.name(c).or_else(|| painted.heading(p, l, c, named).filter(|_| c.label.is_empty())) {
            let was = name.iter().fold(Rect::NOTHING, |a, t| a.union(t.rect));
            let (first, ink) = (&name[0].font, name[0].ink);
            // up to the next thing on either side; a neighbour's name may be lit too, so of the gap to other words only half
            let (mut left, mut right) = (panel.min.x, panel.max.x);
            let tall = measure("0", first).y * 0.35;
            let print = |i: usize| painted.prints.binary_search_by_key(&i, |t| t.at).is_ok();
            for (i, (r, solid)) in painted.rooms.iter().enumerate() {
                if name.iter().any(|t| t.at == i) || !r.is_finite() || r.max.y < was.center().y - tall || r.min.y > was.center().y + tall { continue }
                let share = if print(i) { 0.5 } else { 1.0 };
                if r.min.x <= was.min.x + 0.5 && r.max.x >= was.max.x - 0.5 {
                    if *solid && r.min.y <= was.min.y && r.max.y >= was.max.y { (left, right) = (r.min.x, r.max.x) } else if !print(i) { (left, right) = (left.max(r.min.x), right.min(r.max.x)) }
                }
                // names that touch are neighbours too; any other shape that reaches into this one is under it
                else if r.max.x <= was.min.x + 0.5 || print(i) && r.center().x < was.center().x { left = left.max(was.min.x + (r.max.x - was.min.x).min(0.0) * share) }
                else if r.min.x >= was.max.x - 0.5 || print(i) { right = right.min(was.max.x + (r.min.x - was.max.x).max(0.0) * share) }
            }
            let (left, right) = ((left + p.s).min(was.min.x), (right - p.s).max(was.max.x));
            let room = right - left;
            let least = (LEAST * first.size).max(first.size.min(SMALLEST));
            // letters come in whole pixels only
            let pixel = 1.0 / ctx.pixels_per_point();
            let fit = |t: String| {
                let mut font = face(ctx, first.clone(), &t);
                let mut size = measure(&t, &font);
                while size.x > room && font.size > least {
                    font.size = ((font.size * (room / size.x).min(0.999)) / pixel).floor() * pixel;
                    size = measure(&t, &font);
                }
                (size.x <= room && font.size >= least - pixel).then_some((t, font, size))
            };
            let (all, number) = shorter(&text);
            let tried: Vec<_> = all.into_iter().filter_map(fit).collect();
            let best = tried.iter().find(|t| t.1.size >= 0.85 * first.size).or_else(|| tried.iter().max_by(|a, b| a.1.size.total_cmp(&b.1.size)));
            if let Some((t, font, size)) = best.cloned().or_else(|| number.and_then(fit)) {
                // print beside its control stays in line with it
                let on = p.r(c.rect).center().x;
                let x = if was.min.x > on { was.min.x + size.x / 2.0 } else if was.max.x < on { was.max.x - size.x / 2.0 } else { was.center().x };
                let x = x.clamp(left + size.x / 2.0, (right - size.x / 2.0).max(left + size.x / 2.0));
                let gone: Vec<usize> = name.iter().map(|t| t.at).collect();
                return Some(Said { over: gone[0], gone, place: Some((left, right)), ..is(t, font, Rect::from_center_size(pos2(x, was.center().y), size), lit(ink)) });
            }
        }
        let font = face(ctx, FontId::new((7.5 * p.s).max(8.0), moulded::lettering()), &text);
        let size = measure(&text, &font);
        let room = painted.room(h)?.intersect(panel);
        // what it would cover: other words, lines, and other controls
        let near = room.expand2(size + Vec2::splat(9.0));
        let others: Vec<Rect> = painted.prints.iter().map(|t| t.rect).chain(painted.lines.iter().filter(|x| !painted.owned(x.0)).map(|x| x.1)).chain(l.controls.iter().chain(&l.pedals).filter(|o| o.index != c.index && painted.room(Hit::Control(o.index)).is_some()).map(|o| p.r(o.rect))).filter(|r| r.intersects(near)).collect();
        let rect = beside(size, room, painted.room(h)?.center().x, panel.shrink(2.0), 1.5 * p.s, &others)?;
        Some(is(text, font, rect, lit(ink)))
    }).collect()
}

/// The values of the controls that hardware moves, but for the one that has the label.
pub(super) fn lights(p: &Pen, l: &Layout, painted: &Painted, ps: &[P1], v: &View) {
    let labelled = v.tip.shown().map(|t| t.0);
    let say = |c: &Placed| {
        let y = if let Kind::Stick(y) = c.kind { Some(y) } else { None };
        let moved = [Some(c.index), y].into_iter().flatten().filter(|i| v.lit.has(*i));
        let words = moved.map(|i| value(c, i, ps)).collect::<Vec<_>>().join("  ");
        (!words.is_empty() && labelled != Some(Hit::Control(c.index))).then_some(words)
    };
    for x in values(p, l, painted, &|i| ps[i].name().into(), &say) {
        let words = p.p.layout_no_wrap(x.text, x.font, x.colour);
        let words = Shape::galley(x.rect.min, words, x.colour);
        p.p.ctx().graphics_mut(|g| {
            let list = g.entry(LayerId::background());
            for i in &x.gone { list.mutate_shape(egui::layers::ShapeIdx(*i), |s| s.shape = Shape::Noop) }
            // in its turn, so that a board that lies over the control lies over this too
            list.mutate_shape(egui::layers::ShapeIdx(x.over), |s| s.shape = match std::mem::replace(&mut s.shape, Shape::Noop) { Shape::Noop => words, was => Shape::Vec(vec![was, words]) });
        });
    }
}

/// The controls that were moved a moment ago, each with a light under its body: what it painted but for its print, its scale, its shadow, and a lamp or a plate
/// that stands apart. It goes in before the control's first shape, so it covers nothing of the control.
pub(super) fn moved(p: &Pen, l: &Layout, v: &View) {
    let ctx = p.p.ctx();
    let marks = ctx.data(|d| d.get_temp::<Marks>(store())).unwrap_or_default();
    let all: Vec<(&Placed, f32)> = l.controls.iter().chain(&l.pedals).filter_map(|c| {
        let up = if let Kind::Stick(y) = c.kind { v.glow.controls.light(y) } else { 0.0 };
        Some((c, v.glow.controls.light(c.index).max(up))).filter(|c| c.1 > 0.0)
    }).collect();
    ctx.graphics_mut(|g| {
        let list = g.entry(LayerId::background());
        let lights: Vec<(usize, Shape)> = all.iter().filter_map(|(c, k)| {
            let mine = || marks.iter().filter(|m| m.0 == Hit::Control(c.index) && m.2 > m.1);
            let mut bodies = Vec::new();
            for (i, e) in list.all_entries().enumerate() { if mine().any(|m| (m.1..m.2).contains(&i)) { body(&e.shape, &mut bodies) } }
            bodies.retain(|b| b.0.intersects(p.r(c.rect)));
            let r = bodies.iter().fold(Rect::NOTHING, |r, b| r.union(b.0)).intersect(p.r(Rect::from_min_size(Pos2::ZERO, l.size)));
            let r = if r.is_positive() { r } else { p.r(c.rect.shrink2(0.2 * c.rect.size())) };
            // a disc that is as large as all of it
            let round = bodies.iter().any(|b| b.1 && b.0.width() > 0.9 * r.width() && b.0.height() > 0.9 * r.height());
            Some((mine().next()?.1, glow::under(p, r, round, *k)))
        }).collect();
        for (at, light) in lights {
            list.mutate_shape(egui::layers::ShapeIdx(at), |s| s.shape = Shape::Vec(vec![light, std::mem::replace(&mut s.shape, Shape::Noop)]));
        }
    });
}
/// The solid pieces of a shape, and whether each is a disc.
fn body(s: &Shape, to: &mut Vec<(Rect, bool)>) {
    match s {
        Shape::Vec(all) => all.iter().for_each(|s| body(s, to)),
        Shape::Rect(r) if r.fill.a() > 200 && r.blur_width == 0.0 => to.push((r.rect, r.corner_radius.nw as f32 > 0.45 * r.rect.width())),
        Shape::Mesh(m) if m.vertices.iter().all(|v| v.color.a() > 200) => to.push((m.calc_bounds(), m.vertices.len() > 24)),
        Shape::Circle(c) if c.fill.a() > 200 => to.push((Rect::from_center_size(c.center, Vec2::splat(2.0 * c.radius)), true)),
        Shape::Path(c) if c.fill.a() > 200 => to.push((c.visual_bounding_rect(), c.points.len() > 5)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_loses_its_unit_last() {
        assert_eq!(shorter("4.71  262 Hz"), (vec!["4.71  262 Hz".into(), "262 Hz".into(), "262Hz".into()], Some("262".into())));
        assert_eq!(shorter("7.8"), (vec!["7.8".into()], None));
        assert_eq!(shorter("Single Cycle"), (vec!["Single Cycle".into(), "SingleCycle".into()], None));
    }
}
