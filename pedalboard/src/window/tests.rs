//! A hand with a mouse and keys works the whole window, without a screen: the panels then have no pictures, but they work.

use super::*;
use crate::made_up::{MadeUp, Nature};
use crate::store::Store;
use eframe::egui::{Event, PointerButton, Pos2, RawInput, Shape};
use std::path::PathBuf;

struct Desk {
    ctx: Context,
    window: Option<Window>,
    world: MadeUp,
    dir: PathBuf,
    size: Vec2,
    time: f64,
    /// Every text that was drawn last, and where.
    texts: Vec<(String, Rect)>,
}

impl Desk {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pedalboard-window-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut mixer = Nature::new("Mixer", 14, 6, 44100.0);
        mixer.device.inputs = (1..=12).map(|n| format!("Channel {n}")).chain(["Master L".into(), "Master R".into()]).collect();
        let world = MadeUp::new(vec![Nature::new("Box", 2, 2, 48000.0), mixer]);
        let ctx = Context::default();
        dress(&ctx);
        let mut d = Self { ctx, window: None, world, dir, size: SIZE, time: 0.0, texts: Vec::new() };
        d.begin();
        d
    }
    /// With these on the board and the sound on.
    fn playing(name: &str, pedals: &[&str]) -> (Self, Vec<u32>) {
        let mut d = Self::new(name);
        d.w().rig.choose(Some("box".into()), Some("box".into()));
        d.w().rig.sound(true);
        d.w().page = None;
        let ids = pedals.iter().enumerate().map(|(i, p)| d.w().rig.add(pedals::ALL.iter().find(|k| k.id == *p).unwrap(), i).unwrap()).collect();
        d.wait(60);
        (d, ids)
    }
    fn begin(&mut self) {
        self.window = None;
        let mut rig = Rig::new(Store::new(self.dir.clone()), Box::new(self.world.clone()));
        rig.hears_midi = false;
        self.window = Some(Window::new(rig));
        self.wait(3);
    }
    fn w(&mut self) -> &mut Window {
        self.window.as_mut().unwrap()
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.frame_with(events, Modifiers::NONE);
    }
    fn frame_with(&mut self, events: Vec<Event>, modifiers: Modifiers) {
        self.time += 1.0 / 60.0;
        self.world.play(800, &mut |_, _| 0.0);
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), time: Some(self.time), events, modifiers, focused: true, ..Default::default() };
        let w = self.window.as_mut().unwrap();
        let out = self.ctx.run(input, |c| w.show(c, None));
        self.texts.clear();
        fn look(s: &Shape, clip: Rect, to: &mut Vec<(String, Rect)>) {
            match s {
                Shape::Text(t) => { let r = t.visual_bounding_rect(); if clip.intersects(r) { to.push((t.galley.text().into(), r)) } }
                Shape::Vec(all) => all.iter().for_each(|s| look(s, clip, to)),
                _ => {}
            }
        }
        for s in &out.shapes { look(&s.shape, s.clip_rect, &mut self.texts) }
    }
    fn wait(&mut self, frames: usize) {
        for _ in 0..frames { self.frame(vec![]) }
    }

    fn point(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
    }
    fn press(&mut self, p: Pos2, pressed: bool) {
        self.frame(vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
    }
    fn click(&mut self, p: Pos2) {
        self.point(p);
        self.press(p, true);
        self.press(p, false);
        self.wait(2);
    }
    /// From one place to another in ten steps, without letting go.
    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.point(from);
        self.press(from, true);
        for i in 1..=10 { self.point(from + (to - from) * i as f32 / 10.0) }
        self.wait(3);
    }
    fn drop(&mut self, at: Pos2) {
        self.press(at, false);
        self.wait(60);
    }
    /// The middle of this text, the last one that was drawn if there are several.
    fn find(&self, text: &str) -> Option<Pos2> {
        self.texts.iter().rev().find(|t| t.0 == text || t.0.starts_with(text) && text.len() > 7).map(|t| t.1.center())
    }
    #[track_caller]
    fn click_on(&mut self, text: &str) {
        let Some(p) = self.find(text) else { panic!("no \"{text}\" among {:?}", self.texts.iter().map(|t| &t.0).collect::<Vec<_>>()) };
        self.click(p);
    }
    fn key(&mut self, key: Key, modifiers: Modifiers) {
        let e = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
        self.frame_with(vec![e(true)], modifiers);
        self.frame_with(vec![e(false)], modifiers);
        self.wait(1);
    }
    fn plain(&mut self, key: Key) {
        self.key(key, Modifiers::NONE);
    }

    /// A place on a pedal's panel, in the panel's own units.
    fn on(&mut self, id: u32, x: f32, y: f32) -> Pos2 {
        let corner = self.corner();
        let w = self.window.as_ref().unwrap();
        let (r, kind) = (w.board.spot(&w.rig, id).unwrap(), w.rig.item(id).unwrap().kind);
        corner + r.min.to_vec2() + (pos2(x, y) - kind.shape().0.min) * kind.size * w.board.scale()
    }
    /// The pedal that is shown large: where its panel's units begin, and its scale.
    fn large(&mut self, id: u32) -> (Pos2, f32) {
        let w = self.window.as_ref().unwrap();
        assert_eq!(w.board.large, Some(id));
        let (r, body) = (w.board.spread.unwrap(), w.rig.item(id).unwrap().kind.shape().0);
        let k = r.width() / body.width();
        (r.min - body.min.to_vec2() * k, k)
    }
    /// The board's.
    fn corner(&self) -> Pos2 {
        let below = self.texts.iter().find(|t| t.0 == "AMPLIFIER").unwrap().1;
        pos2(END, below.min.y.floor() - 8.0)
    }
    fn order(&mut self) -> Vec<u32> {
        self.w().rig.order.on.clone()
    }
    fn is_on(&mut self, id: u32) -> bool {
        self.w().rig.item(id).unwrap().is_on()
    }
    fn get(&mut self, id: u32, what: &str) -> f32 {
        self.w().rig.item(id).unwrap().drawn.get(what).unwrap()
    }
}
impl Drop for Desk {
    fn drop(&mut self) {
        self.window = None;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Bare metal of a foot pedal of 380 by 452.
const METAL: (f32, f32) = (110.0, 330.0);

#[test]
fn from_the_first_start_to_a_board_that_plays() {
    let mut d = Desk::new("first");
    assert_eq!(d.w().page, Some(Page::First));
    assert!(d.find("Plug the guitar in").is_some());
    assert_eq!(d.w().rig.settings.input, None, "nobody knows this one, so it isn't taken for granted");
    let first = d.texts.iter().find(|t| t.0 == "Choose").unwrap().1.center();
    d.click(first);
    d.click_on("Box (2 inputs)");
    assert_eq!(d.w().rig.settings.output.as_deref(), Some("box"), "the same one for both");
    d.wait(2);
    d.click_on("Turn the sound on");
    assert_eq!((d.w().page.clone(), d.w().rig.silence.clone()), (None, None));
    assert!(d.find("−12 dB").is_some() || d.find("-12 dB").is_some(), "it starts quiet");
    d.click_on("Add a pedal");
    d.wait(15);
    d.click_on("Wah-Du82");
    // the drawer is wider than the window; an ordinary mouse wheel moves it
    assert!(d.find("Chorus-R79").is_none());
    let card = d.find("Fuzz-Da66").unwrap();
    d.point(card);
    // until it is there, and a turn more, so that it isn't half behind the edge
    let mut turns = 0;
    while turns < 40 {
        let there = d.find("Chorus-R79").is_some();
        d.frame(vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -150.0), modifiers: Modifiers::NONE }]);
        d.wait(30);
        turns += 1;
        if there { break }
    }
    d.click_on("Chorus-R79");
    d.wait(30);
    let on = d.order();
    assert_eq!(on.len(), 2);
    assert!(d.find("Add another (1 on)").is_some());
    assert_eq!(d.w().board.gallery(&Context::default(), None), true, "a picture for every card");
    // the switch under the chorus, which has none of its own
    d.click_on("On");
    assert!(!d.is_on(on[1]) && d.find("Off").is_some());
    d.click_on("Close");
    assert!(d.find("All pedals").is_none());
}

#[test]
fn an_interface_that_is_known_is_filled_in() {
    let mut d = Desk::new("known");
    d.world.world().devices.push(Nature::new("Scarlett 2i2 USB", 4, 2, 48000.0));
    d.begin();
    assert_eq!((d.w().rig.settings.input.clone(), d.w().page.clone()), (Some("scarlett 2i2 usb".into()), Some(Page::First)));
    // the gain is asked for as its own program shows it, from 7 dB up
    assert!(d.find("as it shows it").is_some() && d.find("7.0 dB").is_some(), "{:?}", d.texts.iter().map(|t| &t.0).collect::<Vec<_>>());
    assert!((d.w().rig.level().trim() - 12.8).abs() < 0.1);
}

#[test]
fn an_interface_that_is_not_known_is_asked_for() {
    let (mut d, _) = Desk::playing("unknown", &[]);
    d.w().rig.settings.levels.clear();
    d.w().page = Some(Page::Sound);
    d.wait(3);
    assert!(d.find("The interface is a").is_some() && d.find("Choose the interface, or").is_some());
    assert!(d.find("Gain set on it").is_none() && d.w().rig.told_level().is_none());
    // also when it is what it counts as anyway
    let list = d.find("The interface is a").unwrap() + vec2(200.0, 0.0);
    d.click(list);
    d.wait(2);
    d.click_on("Focusrite Scarlett 2i2");
    d.wait(2);
    assert_eq!(d.w().rig.told_level(), Some(Level::default()));
    assert!(d.find("Gain set on it").is_some());
}

#[test]
fn a_key_that_is_held_down_does_its_work_once() {
    let (mut d, ids) = Desk::playing("held", &["fuzzeh70", "drivepc79", "flangeeh78", "phasemx74"]);
    let hold = |d: &mut Desk, key: Key, modifiers: Modifiers| {
        let e = |pressed, repeat| Event::Key { key, physical_key: None, pressed, repeat, modifiers };
        d.frame_with(vec![e(true, false)], modifiers);
        for _ in 0..6 { d.frame_with(vec![e(true, true)], modifiers) }
        d.frame_with(vec![e(false, false)], modifiers);
    };
    hold(&mut d, Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(d.w().board.selected, Some(ids[3]), "a selection goes on to the end");
    hold(&mut d, Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(d.order(), [ids[0], ids[1], ids[3], ids[2]]);
    hold(&mut d, Key::Space, Modifiers::NONE);
    assert!(!d.is_on(ids[3]));
    hold(&mut d, Key::M, Modifiers::NONE);
    assert_eq!(d.w().rig.silence, Some(Silence::Asked));
    hold(&mut d, Key::H, Modifiers::NONE);
    assert_eq!(d.order().len(), 3);
}

#[test]
fn the_level_is_measured_with_the_sound_off_and_then_taken() {
    let (mut d, _) = Desk::playing("playing", &[]);
    d.w().rig.choose_level(Level::Own(12.8));
    d.w().page = Some(Page::Sound);
    d.wait(3);
    d.click_on("Set it by playing");
    assert!(d.find("The sound is off. Play open chords").is_some() && d.find("Off while it listens").is_some() && d.find("Sound is on").is_none());
    d.world.play(4800, &mut |c, k| if c == 0 { 0.2 * (k as f32 * 0.03).sin() } else { 0.0 });
    d.wait(1);
    assert!(d.find("Go on, as hard").is_some());
    if let Some((Some(since), _)) = &mut d.w().rig.measuring { *since -= Duration::from_secs(6) }
    d.wait(3);
    assert!(d.find("Your loudest chord came in at -14 dB. That gives a level of 12.6 dB instead of 12.8").is_some(), "{:?}", d.texts.iter().map(|t| &t.0).collect::<Vec<_>>());
    d.click_on("Use it");
    assert!((d.w().rig.level().trim() - 12.6).abs() < 0.05);
    // it ends with the page
    d.wait(2);
    d.click_on("Set it by playing");
    assert!(d.w().rig.measuring.is_some());
    d.w().page = None;
    d.wait(2);
    assert!(d.w().rig.measuring.is_none() && d.w().rig.silence.is_none() && d.find("Sound is on").is_some());
}

#[test]
fn a_board_with_the_same_name_in_other_letters_is_not_replaced_unasked() {
    let (mut d, _) = Desk::playing("same", &["fuzzeh70"]);
    d.w().rig.save_board("Blues");
    d.w().page = Some(Page::Name("blues".into()));
    d.wait(3);
    assert!(d.find("There is a board with this name, \"Blues\"").is_some());
    d.plain(Key::Enter);
    assert_eq!(d.w().page, Some(Page::Name("blues".into())), "the key alone doesn't");
    d.click_on("Replace it");
    assert_eq!((d.w().page.clone(), d.w().rig.boards()), (None, vec!["blues".to_string()]));
}

#[test]
fn a_knob_turns_a_switch_switches_and_bare_metal_picks_the_pedal_up() {
    let (mut d, ids) = Desk::playing("hand", &["wahdu82", "phasemx74", "fuzzeh70", "phasecm74"]);
    let phaser = ids[1];
    let (knob, was) = (d.on(phaser, 230.0, 100.0), d.get(phaser, "speed"));
    d.drag(knob, knob - vec2(0.0, 40.0));
    assert!(!d.w().board.in_hand());
    d.drop(knob - vec2(0.0, 40.0));
    assert!(d.get(phaser, "speed") > 1.2 * was && d.order() == ids, "{} after {was}", d.get(phaser, "speed"));
    let foot = d.on(phaser, 230.0, 402.0);
    d.click(foot);
    assert!(!d.is_on(phaser));
    // over to the amplifier's end
    let metal = d.on(phaser, 110.0, 250.0);
    let far = pos2(END + 30.0, metal.y);
    d.drag(metal, far);
    assert!(d.w().board.in_hand());
    assert_eq!(d.order(), ids, "the sound changes when it is put down");
    d.drop(far);
    assert_eq!(d.order(), [ids[0], ids[2], ids[3], phaser]);
    d.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(d.order(), ids);
    d.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(d.order()[3], phaser);
    d.wait(60);
    // Esc puts it back
    let metal = d.on(phaser, 110.0, 250.0);
    d.drag(metal, pos2(SIZE.x - END - 20.0, metal.y));
    d.plain(Key::Escape);
    d.press(metal, false);
    assert_eq!(d.order(), [ids[0], ids[2], ids[3], phaser]);
}

#[test]
fn the_drawer_takes_pedals_and_gives_them_back() {
    let (mut d, ids) = Desk::playing("drawer", &["fuzzeh70", "drivepc79", "flangeeh78"]);
    d.plain(Key::A);
    d.wait(40);
    let fuzz = d.on(ids[0], METAL.0, METAL.1);
    let down = pos2(700.0, SIZE.y - 60.0);
    d.drag(fuzz, down);
    d.drop(down);
    assert_eq!((d.order(), d.w().rig.order.hidden.clone()), (ids[1..].to_vec(), vec![(ids[0], 0)]));
    assert!(d.find("Fuzz-Eh70 is off the board. Its settings are kept.").is_some());
    // the last one drawn is the one beside that text, over the one in the bar
    d.click_on("Undo");
    assert_eq!(d.order(), ids);
}

#[test]
fn a_card_goes_to_the_place_where_it_is_dropped() {
    let (mut d, ids) = Desk::playing("card", &["fuzzeh70", "drivepc79", "flangeeh78"]);
    d.plain(Key::A);
    d.wait(40);
    let card = d.find("Fuzz-Da66").unwrap();
    let right = pos2(SIZE.x - END - 40.0, 300.0);
    d.drag(card, right);
    assert!(d.w().board.in_hand());
    d.drop(right);
    let on = d.order();
    assert_eq!((on.len(), &on[1..]), (4, &ids[..]), "nearest to the guitar");
    // and thrown back into the drawer before it has lain anywhere, it is gone
    let card = d.find("Wah-Du82").unwrap();
    d.drag(card, right);
    let down = pos2(700.0, SIZE.y - 60.0);
    d.point(down);
    d.drop(down);
    assert_eq!(d.order(), on);
    let n = d.w().rig.items.len();
    assert_eq!(n, 4);
    // a hidden one goes back with its settings
    d.w().rig.step_on(ids[1]);
    d.w().rig.hide(ids[1]);
    d.wait(40);
    d.click_on("Put it back, as it was");
    assert_eq!(d.order(), on);
    assert!(!d.is_on(ids[1]));
}

#[test]
fn a_click_on_bare_metal_shows_a_pedal_large_and_its_knobs_turn_there() {
    let (mut d, ids) = Desk::playing("large", &["phasemx74", "plateet57", "fuzzeh70"]);
    let phaser = ids[0];
    let metal = d.on(phaser, 110.0, 250.0);
    // its footswitch and its knobs still work on the board, and a drag still picks it up
    let foot = d.on(phaser, 230.0, 402.0);
    d.click(foot);
    assert!(!d.is_on(phaser) && d.w().board.large.is_none());
    d.drag(metal, metal + vec2(0.0, 30.0));
    assert!(d.w().board.in_hand());
    d.drop(metal + vec2(0.0, 30.0));
    assert_eq!((d.w().board.large, d.order()), (None, ids.clone()));
    let metal = d.on(phaser, 110.0, 250.0);
    d.click(metal);
    d.wait(20);
    assert_eq!(d.w().board.large, Some(phaser));
    assert!(d.find("Based on the MXR Phase 90").is_some(), "{:?}", d.texts);
    let (at, k) = d.large(phaser);
    assert!(k > 1.4 * d.w().board.scale(), "{k}");
    // what lies under it is out of reach
    let (knob, was) = (at + vec2(230.0, 100.0) * k, d.get(phaser, "speed"));
    d.drag(knob, knob - vec2(0.0, 40.0));
    d.drop(knob - vec2(0.0, 40.0));
    assert!(d.get(phaser, "speed") > 1.2 * was && d.order() == ids && !d.w().board.in_hand());
    d.click(at + vec2(230.0, 402.0) * k);
    assert!(d.is_on(phaser));
    d.click(at + vec2(110.0, 250.0) * k);
    assert_eq!(d.w().board.large, Some(phaser), "a click on its own metal leaves it");
    // on to the next with the keys; that one has the board's switch
    d.plain(Key::ArrowLeft);
    d.wait(20);
    assert_eq!(d.w().board.large, Some(ids[1]));
    d.click_on("On");
    assert!(!d.is_on(ids[1]));
    d.plain(Key::Escape);
    assert_eq!(d.w().board.large, None);
    d.plain(Key::Enter);
    assert_eq!(d.w().board.large, Some(ids[1]));
    d.wait(3);
    // beside it
    d.click(pos2(END + 8.0, SIZE.y - 30.0));
    assert_eq!((d.w().board.large, d.order()), (None, ids.clone()));
    d.plain(Key::Enter);
    d.wait(3);
    d.click_on("Close");
    assert_eq!(d.w().board.large, None);
    // one that goes takes its large picture with it
    d.plain(Key::Enter);
    d.plain(Key::H);
    d.wait(3);
    assert_eq!((d.w().board.large, d.order().len()), (None, 2));
}

#[test]
fn the_button_over_a_pedal_shows_it_large() {
    let (mut d, ids) = Desk::playing("zoom", &["fuzzeh70", "drivepc79"]);
    let metal = d.on(ids[1], 110.0, 250.0);
    d.point(metal);
    d.wait(2);
    d.click_on("Zoom");
    assert_eq!((d.w().board.large, d.order()), (Some(ids[1]), ids));
}

#[test]
fn no_cards_text_runs_into_the_next() {
    let mut d = Desk::playing("cards", &[]).0;
    d.plain(Key::A);
    d.wait(60);
    for k in pedals::ALL {
        let text = d.ctx.fonts(|f| f.layout(k.based_on(), FontId::proportional(12.0), INK, CARD.x + 2.0));
        assert!(text.size().y < 192.0 - 118.0 - 22.0, "{}: {}", k.id, text.size().y);
    }
}

#[test]
fn everything_on_the_board_can_be_done_with_the_keys() {
    let (mut d, ids) = Desk::playing("keys", &["fuzzeh70", "drivepc79", "chorusr82"]);
    d.plain(Key::ArrowLeft);
    d.plain(Key::ArrowLeft);
    assert_eq!(d.w().board.selected, Some(ids[1]));
    d.plain(Key::Space);
    assert!(!d.is_on(ids[1]));
    d.key(Key::ArrowLeft, Modifiers::SHIFT);
    assert_eq!(d.order(), [ids[0], ids[2], ids[1]]);
    d.plain(Key::Num2);
    assert!(!d.is_on(ids[2]), "the second one from the guitar");
    d.plain(Key::H);
    assert_eq!(d.order(), [ids[0], ids[2]]);
    assert_eq!(d.w().board.selected, Some(ids[2]));
    d.plain(Key::M);
    assert_eq!(d.w().rig.silence, Some(Silence::Asked));
    d.plain(Key::M);
    assert_eq!(d.w().rig.silence, None);
    let s = d.w().board.scale();
    d.plain(Key::Minus);
    assert!(d.w().board.scale() < 0.9 * s);
    d.plain(Key::Num0);
    assert_eq!(d.w().board.asked, None);
    // files: no name yet, so it asks for one
    d.key(Key::S, Modifiers::COMMAND);
    assert!(matches!(d.w().page, Some(Page::Name(_))));
    d.wait(2);
    d.key(Key::A, Modifiers::COMMAND);
    d.frame(vec![Event::Text("Blues / slow".into())]);
    d.plain(Key::Enter);
    assert_eq!((d.w().page.clone(), d.w().rig.settings.board.clone()), (None, Some("Blues / slow".into())));
    assert_eq!(d.order().len(), 2, "what is typed doesn't work the board");
}

#[test]
fn another_board_opens_without_losing_this_one() {
    let (mut d, ids) = Desk::playing("files", &["fuzzeh70", "drivepc79"]);
    d.w().rig.save_board("One");
    d.w().rig.step_on(ids[0]);
    std::thread::sleep(Duration::from_millis(1100)); // the board is compared with its file once a second
    d.wait(3);
    d.click_on("One (changed)");
    d.click_on("New, empty board");
    assert_eq!(d.w().page, Some(Page::Leave(None)));
    d.click_on("Save, then open");
    assert!(d.order().is_empty() && d.find("Nothing is on the board").is_some());
    d.click_on("Board without a name");
    d.click_on("One");
    d.wait(5);
    let on = d.order();
    assert_eq!(on.len(), 2);
    assert!(!d.is_on(on[0]) && d.is_on(on[1]), "as it was saved");
    d.click_on("One  ⏷");
    d.click_on("Delete \"One\"");
    d.click_on("Delete");
    assert!(d.w().rig.boards().is_empty() && d.order().len() == 2);
}

#[test]
fn the_guitars_channel_is_found_by_playing() {
    let (mut d, _) = Desk::playing("mixer", &["fuzzeh70"]);
    d.w().rig.choose(Some("mixer".into()), Some("mixer".into()));
    d.click_on("Sound settings");
    d.w().page = Some(Page::Sound);
    d.world.play(4410, &mut |c, k| if c == 4 { 0.3 * (k as f32 * 0.03).sin() } else { 0.0 });
    d.wait(1);
    let loud: Vec<usize> = (0..14).filter(|c| d.window.as_ref().unwrap().input[*c].db > -40.0).collect();
    assert_eq!(loud, [4]);
    d.click_on("5, Channel 5");
    assert_eq!(d.w().rig.channel(), 4);
    assert!(d.find("Left and right").is_some() && d.find("A mixer: choose").is_none());
    assert!(d.texts.iter().any(|t| t.0.contains("fader down")));
    d.click_on("Done");
    d.w().rig.sound(true);
    d.w().rig.choose_channel(12);
    d.wait(2);
    assert!(d.texts.iter().any(|t| t.0.contains("the mixer's own output")));
    d.click_on("Choose the guitar's channel");
    assert_eq!(d.w().page, Some(Page::Sound));
}

#[test]
fn every_reason_for_silence_is_said() {
    let (mut d, ids) = Desk::playing("notes", &["fuzzeh70"]);
    for (s, word) in [
        (Silence::Microphone, "microphone"), (Silence::Howled, "coming back"), (Silence::NoChannel(21), "no input 21"), (Silence::Gone("Box".into()), "Box is gone"),
        (Silence::Refused, "doesn't let"), (Silence::Unasked, "isn't connected"), (Silence::Trouble("x".into()), "can't start: x"), (Silence::OwnMix, "own output"),
    ] {
        d.w().rig.silence = Some(s);
        d.wait(1);
        assert!(d.texts.iter().any(|t| t.0.contains(word)), "{word}");
    }
    d.w().rig.silence = None;
    d.w().page = Some(Page::Refused);
    std::thread::sleep(Duration::from_millis(350)); // it looks three times a second
    d.wait(2);
    assert!(d.find("macOS keeps the guitar out").is_none(), "it goes as soon as the input is allowed");
    let _ = ids;
}

#[test]
fn it_draws_at_every_size() {
    let all: Vec<&str> = pedals::ALL.iter().map(|k| k.id).collect();
    let (mut d, ids) = Desk::playing("sizes", &all);
    d.w().rig.hide(ids[3]);
    d.plain(Key::A);
    for w in [760.0, 900.0, 1180.0, 1900.0, 3000.0] {
        for h in [480.0, 700.0, 1600.0] {
            d.size = vec2(w, h);
            d.wait(3);
            assert!(d.find("Sound settings").is_some_and(|p| p.x < w), "{w} by {h}");
        }
    }
}

#[test]
fn a_knob_in_the_hand_stays_as_it_is_whatever_key_is_pressed() {
    let (mut d, ids) = Desk::playing("held", &["phasemx74", "fuzzeh70"]);
    let knob = d.on(ids[0], 230.0, 100.0);
    d.drag(knob, knob - vec2(0.0, 30.0));
    let was = d.get(ids[0], "speed");
    for k in [Key::Enter, Key::A, Key::Plus, Key::ArrowLeft, Key::H] { d.plain(k) }
    assert_eq!((d.get(ids[0], "speed"), d.w().board.large, d.w().drawer, d.order()), (was, None, false, ids.clone()));
    d.drop(knob - vec2(0.0, 30.0));
    d.plain(Key::Enter);
    d.wait(3);
    let (at, k) = d.large(ids[0]);
    let knob = at + vec2(230.0, 100.0) * k;
    d.drag(knob, knob + vec2(0.0, 30.0));
    let was = d.get(ids[0], "speed");
    for k in [Key::Escape, Key::Enter, Key::ArrowLeft] { d.plain(k) }
    assert_eq!((d.get(ids[0], "speed"), d.w().board.large), (was, Some(ids[0])));
    d.plain(Key::Space);
    assert!(!d.is_on(ids[0]), "its switch works");
}

#[test]
fn no_pedal_is_smaller_large_than_on_the_board() {
    for (name, size) in [("least", LEAST), ("low", vec2(1100.0, 600.0))] {
        let mut d = Desk::playing(name, &[]).0;
        d.size = size;
        for kind in pedals::ALL {
            let id = d.w().rig.add(kind, 0).unwrap();
            d.wait(3);
            let on = kind.size * d.w().board.scale();
            // from the open drawer too, which makes room
            d.w().drawer = true;
            d.wait(2);
            d.w().board.enlarge(id);
            d.wait(3);
            let k = d.large(id).1;
            assert!(!d.w().drawer && k > 0.999 * on, "{}: {k} and {on}", kind.id);
            d.w().board.large = None;
            d.w().rig.hide(id);
            d.wait(1);
        }
    }
}

#[test]
fn a_double_click_opens_a_pedal_once() {
    let (mut d, ids) = Desk::playing("double", &["phasemx74", "fuzzeh70", "flangeeh78", "drivepc79"]);
    for id in [ids[0], ids[3]] {
        let metal = d.on(id, 110.0, 250.0);
        d.click(metal);
        d.click(metal);
        d.wait(30);
        assert_eq!(d.w().board.large, Some(id));
        d.plain(Key::Escape);
    }
}

#[test]
fn a_pedal_that_failed_can_be_moved_and_starts_again_where_it_is() {
    let (mut d, ids) = Desk::playing("failed", &["phasemx74", "fuzzeh70", "drivepc79"]);
    let fail = |d: &mut Desk, id| d.w().rig.items.iter_mut().find(|i| i.id == id).unwrap().broken = true;
    fail(&mut d, ids[0]);
    let (from, to) = (d.on(ids[0], 110.0, 250.0), d.on(ids[2], 110.0, 250.0));
    d.drag(from, to);
    d.drop(to);
    assert_eq!(d.order()[2], ids[0]);
    assert!(d.w().rig.item(ids[0]).unwrap().broken && d.w().board.large.is_none());
    // a click on the board starts it again, and opens nothing
    let metal = d.on(ids[0], 110.0, 250.0);
    d.click(metal);
    let now = d.order()[2];
    assert!(now != ids[0] && d.w().board.large.is_none());
    // shown large it stays so
    d.w().board.enlarge(now);
    fail(&mut d, now);
    d.wait(3);
    let (at, k) = d.large(now);
    d.click(at + vec2(110.0, 250.0) * k);
    let anew = d.order()[2];
    assert!(anew != now && !d.w().rig.item(anew).unwrap().broken);
    assert_eq!((d.w().board.large, d.w().board.selected), (Some(anew), Some(anew)));
}

#[test]
fn what_is_added_while_a_pedal_is_large_is_seen_and_has_the_keys() {
    let (mut d, ids) = Desk::playing("added", &["phasemx74", "fuzzeh70"]);
    d.w().board.enlarge(ids[0]);
    d.wait(3);
    d.plain(Key::A);
    d.wait(40);
    assert_eq!((d.w().board.large, d.w().drawer), (None, true));
    d.click_on("Wah-Du82");
    let new = *d.order().last().unwrap();
    d.plain(Key::Enter);
    d.wait(3);
    assert_eq!((d.w().board.large, d.w().drawer), (Some(new), false));
    d.plain(Key::H);
    assert_eq!(d.order(), ids);
}

#[test]
fn a_click_that_closes_a_menu_opens_no_pedal() {
    let (mut d, ids) = Desk::playing("menu", &["phasemx74", "fuzzeh70", "drivepc79"]);
    let (one, other) = (d.on(ids[0], 110.0, 250.0), d.on(ids[2], 110.0, 250.0));
    d.point(one);
    for pressed in [true, false] { d.frame(vec![Event::PointerButton { pos: one, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE }]) }
    d.wait(3);
    assert!(d.find("Show it large").is_some());
    d.click(other);
    d.wait(3);
    assert!(d.find("Show it large").is_none() && d.w().board.large.is_none());
    d.click_on("Board without a name");
    d.wait(3);
    assert!(d.find("New, empty board").is_some());
    d.click(other);
    d.wait(3);
    assert_eq!((d.find("New, empty board"), d.w().board.large), (None, None));
    d.click(other);
    assert_eq!(d.w().board.large, Some(ids[2]));
}

#[test]
fn a_switch_is_learnt_for_a_pedal_that_is_large_too() {
    let (mut d, ids) = Desk::playing("learn", &["phasemx74"]);
    d.w().rig.learning = Some(ids[0]);
    d.w().board.enlarge(ids[0]);
    d.wait(3);
    let seen = d.texts.iter().filter(|t| t.0.starts_with("Press a switch")).count();
    assert_eq!(seen, 2, "on the board and over it");
    d.plain(Key::Escape);
    assert_eq!((d.w().rig.learning, d.w().board.large), (None, Some(ids[0])));
}

#[test]
fn the_keys_work_again_however_a_knob_was_let_go() {
    let (mut d, ids) = Desk::playing("let-go", &["phasemx74", "fuzzeh70", "phasemx74"]);
    let fail = |d: &mut Desk, id, is| d.w().rig.items.iter_mut().find(|i| i.id == id).unwrap().broken = is;
    let up = |pos| Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE };
    let down = |pos| Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE };
    // undo waits for it
    let knob = d.on(ids[2], 230.0, 100.0);
    d.drag(knob, knob);
    assert!(d.w().board.held());
    d.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(d.order(), ids);
    // it leaves the board all the same
    d.w().rig.undo();
    d.wait(2);
    d.drop(knob);
    assert!(!d.w().board.held());
    // it fails meanwhile
    let knob = d.on(ids[0], 230.0, 100.0);
    d.drag(knob, knob - vec2(0.0, 30.0));
    fail(&mut d, ids[0], true);
    d.drop(knob - vec2(0.0, 30.0));
    assert!(!d.w().board.held());
    fail(&mut d, ids[0], false);
    // the button goes up outside the window
    for large in [false, true] {
        if large { d.w().board.enlarge(ids[0]) }
        d.wait(3);
        let knob = if large { let (at, k) = d.large(ids[0]); at + vec2(230.0, 100.0) * k } else { d.on(ids[0], 230.0, 100.0) };
        d.drag(knob, knob - vec2(0.0, 20.0));
        let was = d.get(ids[0], "speed");
        d.frame(vec![up(pos2(-20.0, -20.0)), Event::PointerGone]);
        d.wait(3);
        assert!(!d.w().board.held());
        d.point(knob + vec2(0.0, 60.0));
        d.wait(2);
        assert_eq!(d.get(ids[0], "speed"), was, "large: {large}");
    }
    d.plain(Key::Escape);
    assert_eq!(d.w().board.large, None);
    // a pedal taken by its metal and flicked out of the window within one frame isn't clicked when the mouse is back
    let metal = d.on(ids[0], 110.0, 250.0);
    d.point(metal);
    d.press(metal, true);
    d.frame(vec![Event::PointerMoved(pos2(-20.0, -20.0)), up(pos2(-20.0, -20.0)), Event::PointerGone]);
    d.wait(3);
    d.point(metal);
    d.wait(3);
    assert_eq!(d.w().board.large, None);
    // nor is it picked up by the next press, on another pedal
    let order = d.order();
    d.frame(vec![Event::PointerMoved(metal), down(metal)]);
    d.frame(vec![Event::PointerMoved(pos2(-20.0, -20.0)), up(pos2(-20.0, -20.0)), Event::PointerGone]);
    d.wait(3);
    let other = d.on(ids[1], 12.0, 120.0);
    d.frame(vec![Event::PointerMoved(other), down(other)]);
    d.wait(3);
    d.drop(other);
    assert_eq!(d.order(), order);
}

#[test]
fn a_slow_double_click_and_one_that_closes_a_menu_leave_the_pedal_large() {
    let (mut d, ids) = Desk::playing("slow", &["phasemx74", "fuzzeh70", "flangeeh78", "drivepc79"]);
    let metal = d.on(ids[0], 110.0, 250.0);
    d.click(metal);
    d.wait(20);
    d.click(metal);
    d.wait(30);
    assert_eq!(d.w().board.large, Some(ids[0]));
    d.click_on("Board without a name");
    d.wait(3);
    d.click(metal);
    d.wait(3);
    assert!(d.find("New, empty board").is_none());
    assert_eq!(d.w().board.large, Some(ids[0]));
    d.click(metal);
    assert_eq!(d.w().board.large, None);
}

#[test]
fn a_pedal_that_starts_anew_goes_on_waiting_for_its_switch() {
    let (mut d, ids) = Desk::playing("waits", &["phasemx74"]);
    d.w().rig.learning = Some(ids[0]);
    d.w().rig.items[0].broken = true;
    d.w().rig.step_on(ids[0]);
    let now = d.order()[0];
    assert!(now != ids[0] && d.w().rig.learning == Some(now));
}

#[test]
fn the_keys_close_the_large_view_after_a_double_click_and_open_none_under_a_menu() {
    let (mut d, ids) = Desk::playing("tab", &["phasemx74", "fuzzeh70"]);
    let metal = d.on(ids[0], 110.0, 250.0);
    d.click(metal);
    d.click(metal);
    d.wait(40);
    assert_eq!(d.w().board.large, Some(ids[0]));
    let close = d.find("Close").unwrap();
    let there = |d: &Desk| d.ctx.memory(|m| m.focused()).and_then(|f| d.ctx.read_response(f)).is_some_and(|r| r.rect.width() < 100.0 && r.rect.contains(close));
    for _ in 0..200 { if !there(&d) { d.plain(Key::Tab) } }
    assert!(there(&d));
    d.plain(Key::Enter);
    assert_eq!(d.w().board.large, None);
    for pressed in [true, false] { d.frame(vec![Event::PointerButton { pos: metal, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE }]) }
    d.wait(3);
    d.plain(Key::Enter);
    assert!(d.w().board.large.is_none() && d.find("Show it large").is_some());
}
