//! Patch cables under the mouse, for jacks; the holes of a matrix need no dragging. notes/cables.md has the design.

use super::*;
use synth_surface::cables::PINS;

/// How far from a jack's middle the mouse is on it.
pub const REACH: f32 = 15.0;

/// How the cables of a panel full of controls are shown. A button there goes from one to the next.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Shown {
    #[default]
    Full,
    Dim,
    /// Only their plugs.
    Off,
}
impl Shown {
    pub fn next(self) -> Self {
        match self { Self::Full => Self::Dim, Self::Dim => Self::Off, Self::Off => Self::Full }
    }
    pub fn strength(self) -> f32 {
        match self { Self::Full => 1.0, Self::Dim => 0.28, Self::Off => 0.0 }
    }
    pub fn name(self) -> &'static str {
        match self { Self::Full => "FULL", Self::Dim => "DIM", Self::Off => "OFF" }
    }
}

/// A cable with one end in a jack and the other in the mouse's hand.
#[derive(Clone, Copy, Debug)]
pub struct Loose {
    /// The jack the other end is in.
    pub fixed: usize,
    /// The input it is being pulled out of, until it is out.
    from: Option<usize>,
    pub at: Pos2,
    /// It has been moved, so there is something to draw and to drop.
    pub out: bool,
    /// The input it was in, so that putting it back changes nothing.
    was: Option<usize>,
}

impl Loose {
    /// The mouse goes down on a jack: a plug that is in an input comes along, otherwise a new cable starts here.
    pub fn pick(b: &Board, jack: usize, at: Pos2) -> Self {
        let source = if b.jacks()[jack].out { None } else { b.now().source(jack) };
        let was = source.map(|_| jack);
        Self { fixed: source.unwrap_or(jack), from: was, at, out: false, was }
    }
    /// True if a plug has just come out.
    pub fn pull(&mut self, b: &Board, at: Pos2) -> bool {
        (self.at, self.out) = (at, true);
        let from = self.from.take();
        if let Some(i) = from { b.unplug(i) }
        from.is_some()
    }
    /// The mouse lets go over this jack or none. True if that changed something.
    pub fn drop(self, b: &Board, over: Option<usize>) -> bool {
        if !self.out { return false }
        let cable = over.and_then(|j| b.pair(self.fixed, j));
        if let Some((o, i)) = cable { b.plug((o, i, 0)) }
        cable.map(|c| c.1) != self.was
    }
}

/// A click on a hole of a matrix: the pin that is in comes out, or one of this colour goes in.
pub(super) fn poke(b: &Board, row: usize, column: usize, colour: u8) {
    if let Some((o, i)) = b.hole(row, column) { turn(b, o, i, colour) }
}
/// The same, by its output and input.
pub(super) fn turn(b: &Board, output: usize, input: usize, colour: u8) {
    if b.pin(output, input).is_some() { b.pull(output, input) } else { b.plug((output, input, colour)) }
}

/// The host hears of parameters only: setting one to what it is tells it that the project has changed.
pub(super) fn changed(s: &ParamSetter, ps: &[P1]) {
    if let Some(p) = ps.first() { p.set_once(s, p.value()) }
}

/// What the drawing depends on.
pub(super) fn digest(b: &Board, v: &View, now: &mut Vec<u32>) {
    if b.jacks().is_empty() { return }
    now.extend(b.cables().into_iter().map(|(o, i, pin)| (o << 16 | i << 4) as u32 | pin as u32));
    now.push(v.shown as u32);
    if let Some(c) = v.loose.filter(|c| c.out) { now.extend([c.fixed as u32, c.at.x.to_bits(), c.at.y.to_bits()]) }
}
/// What a jack, a hole or the pins beside the matrix are.
pub(super) fn says(b: &Board, h: Hit) -> Option<String> {
    match h {
        Hit::Jack(i) => {
            let to: Vec<&str> = b.cables().iter().filter_map(|c| if c.0 == i { Some(c.1) } else if c.1 == i { Some(c.0) } else { None }).map(|j| b.jacks()[j].name).collect();
            let name = b.jacks()[i].name;
            Some(if to.is_empty() { name.into() } else { format!("{name}  {}  {}", if b.jacks()[i].out { "to" } else { "from" }, to.join(", ")) })
        }
        Hit::Hole(r, c) => b.hole(r, c).map(|(o, i)| {
            let pin = b.pin(o, i).map_or(String::new(), |k| format!("   {} pin", PINS[k as usize]));
            format!("{} > {}{pin}", b.jacks()[o].name, b.jacks()[i].name)
        }),
        Hit::Store(k) => Some(["White pins: up to 5 % off", "Red pins: exact, for tuning", "Green pins: a fifth as strong"][k as usize].into()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use synth_surface::cables::Jack;

    const fn jack(id: &'static str, out: bool) -> Jack {
        Jack { id, name: id, out, board: 0 }
    }
    static JACKS: [Jack; 4] = [jack("a", true), jack("b", true), jack("x", false), jack("y", false)];

    /// Drags from one jack to another or to nowhere; what is plugged in then, and whether that is a change.
    fn drag(b: &Board, from: usize, to: Option<usize>) -> (String, bool) {
        let mut c = Loose::pick(b, from, pos2(0.0, 0.0));
        c.pull(b, pos2(9.0, 0.0));
        let changed = c.drop(b, to);
        (b.text(), changed)
    }

    #[test]
    fn cables_are_plugged_moved_and_taken_out() {
        let b = Board::new(&JACKS);
        let is = |t: &str, c: bool| (t.to_string(), c);
        assert_eq!(drag(&b, 0, Some(2)), is("a > x", true));
        assert_eq!(drag(&b, 3, Some(0)), is("a > x, a > y", true), "from an input to an output works too");
        assert_eq!(drag(&b, 2, Some(1)), is("a > y", true), "a plug dropped on an output is out");
    }

    #[test]
    fn a_click_on_a_hole_puts_a_pin_in_and_takes_it_out() {
        let b = Board::matrix(&JACKS);
        poke(&b, 1, 0, 1);
        poke(&b, 0, 0, 0);
        poke(&b, 9, 0, 0);
        assert_eq!(b.text(), "a > x, b > x red");
        poke(&b, 1, 0, 2);
        assert_eq!(b.text(), "a > x", "whatever colour is in the hand");
    }

    #[test]
    fn a_plug_put_back_or_only_clicked_changes_nothing() {
        let b = Board::new(&JACKS);
        b.plug((0, 2, 0));
        assert_eq!(drag(&b, 2, Some(2)), ("a > x".into(), false));
        assert!(!Loose::pick(&b, 2, pos2(0.0, 0.0)).drop(&b, Some(2)));
        assert_eq!(b.text(), "a > x", "a click leaves it in");
        assert_eq!(drag(&b, 1, None), ("a > x".into(), false), "a new cable let go of");
        assert_eq!(drag(&b, 2, Some(3)), ("a > y".into(), true));
        assert_eq!(drag(&b, 1, Some(3)), ("b > y".into(), true), "the second plug takes the input over");
        assert_eq!(drag(&b, 3, None), ("".into(), true));
    }
}
