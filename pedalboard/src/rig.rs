//! Everything but the window: the board, the sound and its devices, MIDI, and keeping it all between runs. Main thread, all of it.

use crate::chain::{self, Back, Link, MOST, Number, Order, Pedal};
use crate::io::{self, Allowed, Delay, Device, Player, Stream, Strip, StripMut, System};
use crate::levels::{self, Found, Level};
use crate::pedals::{self, Kind};
use crate::store::{Board, Saved, Settings, Store};
use atomic_refcell::{AtomicRefCell, AtomicRefMut};
use crossbeam_queue::ArrayQueue;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use synth_host::clap::{Face, Synth};
use synth_host::midi::{Listener, Midi};
use synth_plugin::outboard::Drawn;

/// The volume at every start, in dB: nobody is to be startled.
pub const QUIET: f32 = -12.0;
/// A pedal that fails is started again by itself, but not twice within this time.
const AGAIN: Duration = Duration::from_secs(10);
/// What a player who is asked to play hard is given to begin, and how long the loudest is then looked for.
const BEGIN: Duration = Duration::from_secs(15);
const HARD: Duration = Duration::from_secs(5);
/// A device that hasn't called for so long won't; one that leaves the orders lying for so long while they pile up won't either.
const STALLED: Duration = Duration::from_secs(3);
/// A stream that is lost so soon after its start may never run.
const SOON: Duration = Duration::from_secs(2);
const FULL: Duration = Duration::from_millis(500);
/// The longest that a change of device waits for the sound to fade out.
const FADED: Duration = Duration::from_millis(500);
pub const BLOCKS: [u32; 6] = [32, 64, 128, 256, 512, 1024];

/// A pedal, on the board or off it.
pub struct Item {
    pub id: u32,
    pub kind: &'static Kind,
    pub midi: Option<[u8; 2]>,
    /// Gave something absurd, and is out of the sound.
    pub broken: bool,
    /// When it took the place of one that broke, without being asked.
    renewed: Option<Instant>,
    /// When the player was last told that it had cut out.
    told: Option<Instant>,
    /// Its panel. Before the plug-in, for that is how they have to go.
    pub drawn: Box<dyn Drawn>,
    pub face: Face,
    /// The board's own switch, used if the panel has none.
    on: bool,
    /// Here when the audio thread hasn't got it.
    home: Option<Synth>,
}

impl Item {
    pub fn has_footswitch(&self) -> bool {
        self.drawn.get("on").is_some()
    }
    pub fn is_on(&self) -> bool {
        !self.broken && self.drawn.get("on").map_or(self.on, |v| v > 0.5)
    }
}

/// Which pedals are on the board, in the order of the sound, and which are off it, the last one first, with the place each comes back to.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Places {
    pub on: Vec<u32>,
    pub hidden: Vec<(u32, usize)>,
}

/// Why there is no sound though a stream could run, or why there is no stream.
#[derive(Clone, PartialEq, Debug)]
pub enum Silence {
    /// The player turned it off.
    Asked,
    First,
    /// The input is the computer's own microphone.
    Microphone,
    /// The input carries what the device itself plays.
    OwnMix,
    Howled,
    /// The input that was chosen isn't there: its number, counted from 1.
    NoChannel(u32),
    Gone(String),
    Refused,
    Unasked,
    Trouble(String),
}

/// What MIDI brings: for the pedals, and for the board's switches.
struct Ears {
    link: Arc<Link>,
    steps: ArrayQueue<[u8; 3]>,
}
impl Listener for Ears {
    fn send(&self, m: [u8; 3]) {
        let _ = self.link.midi.push(m);
        let _ = self.steps.push(m);
    }
    fn release(&self) {}
}

/// Calls the player in time when no device does, so that the board goes on working.
struct Clock(Arc<AtomicBool>, Option<JoinHandle<()>>);
impl Clock {
    fn start(mut call: io::Call) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let thread = std::thread::Builder::new().name("silent-board".into()).spawn(move || {
            let step = Duration::from_secs_f64(256.0 / 48000.0);
            let mut next = Instant::now();
            while !stopped.load(Relaxed) {
                call(&[] as &[Strip], &mut [] as &mut [StripMut], 256);
                next = (next + step).max(Instant::now() - 4 * step); // after a sleep, don't race to catch up
                std::thread::sleep(next.saturating_duration_since(Instant::now()));
            }
        });
        Self(stop, thread.ok())
    }
}
impl Drop for Clock {
    fn drop(&mut self) {
        self.0.store(true, Relaxed);
        if let Some(t) = self.1.take() { let _ = t.join(); }
    }
}

pub const APART: &str = "The system doesn't say that it keeps these two devices in step. If the sound comes late, choose one device for both.";

pub struct Rig {
    store: Store,
    system: Box<dyn System>,
    pub settings: Settings,
    kept: Settings,
    pub link: Arc<Link>,
    player: Arc<AtomicRefCell<Player>>,
    // the two that call the player are dropped before the pedals
    stream: Option<Box<dyn Stream>>,
    clock: Option<Clock>,
    pub devices: Vec<Device>,
    /// None: the board is heard.
    pub silence: Option<Silence>,
    /// Why the player has to turn it on again, also after a device was away: `Asked` or `Howled`.
    off: Option<Silence>,
    tried: Instant,
    /// How often in a row it couldn't be opened, or was lost as soon as it ran: it is tried less and less often.
    failed: u32,
    /// The program ended while the chosen driver was loaded: it isn't loaded again before the player says so.
    wary: bool,
    /// Another device or block was chosen, and waits since then for the sound to have faded out.
    opening: Option<Instant>,
    /// `Link::calls` when it last changed, and when that was.
    called: (u32, Instant),

    pub items: Vec<Item>,
    pub order: Places,
    past: Vec<Places>,
    next: Vec<Places>,
    /// What the audio thread has, or will have once it has done all it was sent.
    sent: Vec<u32>,
    last_id: u32,
    /// A new pedal in the player's hand, not yet on the board.
    hand: Option<u32>,

    ears: Arc<Ears>,
    pub midi: Midi,
    /// The next MIDI message is to step on this pedal.
    pub learning: Option<u32>,

    /// Things to tell the player, each once.
    pub news: Vec<String>,
    /// Pedals that were made anew: what each was, and what it is now. The board takes them from here.
    pub renewed: Vec<(u32, u32)>,
    /// The two devices that this was last said of: the system doesn't keep them in step.
    apart: Option<(String, String)>,
    /// It can't be written.
    pub unsaved: Option<String>,
    saved: Option<Board>,
    /// The board as it was last saved under its name, or opened.
    named: Option<Board>,
    looked: Instant,
    /// Whether it may look for MIDI devices.
    pub hears_midi: bool,
    /// Measuring how loud the guitar is: since when it has been played, and the loudest. The board isn't heard meanwhile.
    pub measuring: Option<(Option<Instant>, f32)>,
    /// When that began, and what came of it, for the player to take or not.
    began: Option<Instant>,
    pub found: Option<Found>,
}

impl Rig {
    pub fn new(store: Store, system: Box<dyn System>) -> Self {
        let (mut settings, wrong) = store.settings();
        for l in settings.levels.values_mut() { *l = std::mem::take(l).named_now() }
        let link = Arc::<Link>::default();
        let ears = Arc::new(Ears { link: link.clone(), steps: ArrayQueue::new(256) });
        let mut r = Self {
            store, system, kept: settings.clone(), settings, link, player: Arc::default(), stream: None, clock: None, devices: Vec::new(), silence: Some(Silence::First), off: None,
            tried: Instant::now(), failed: 0, wary: false, opening: None, called: (0, Instant::now()), items: Vec::new(), order: Places::default(), past: Vec::new(), next: Vec::new(), sent: Vec::new(), last_id: 0, hand: None,
            midi: Midi::named("Vintage Pedalboard", ears.clone()), ears, learning: None, news: wrong.into_iter().collect(), renewed: Vec::new(), apart: None, unsaved: None, saved: None, named: None,
            looked: Instant::now(), hears_midi: true, measuring: None, began: None, found: None,
        };
        r.set_volume(QUIET);
        let (board, wrong) = r.store.now();
        r.news.extend(wrong);
        if let Some(b) = board { r.lay(&b) }
        if let Some(n) = r.settings.board.clone() {
            let (named, wrong) = r.store.board(&n);
            r.news.extend(wrong);
            r.named = named;
        }
        r.wary = r.settings.loading.is_some() && r.settings.loading == r.settings.input;
        r.open();
        r
    }

    // --- pedals

    fn make(&mut self, kind: &'static Kind, saved: Option<&Saved>) -> u32 {
        self.last_id += 1;
        let synth = Synth::new(&kind.effect.linked);
        // Safety: that made it
        let (face, drawn) = (synth.face(), unsafe { (kind.effect.face)(synth.plugin()) });
        if let Some(s) = saved && !s.state.is_null() && !face.load(&framed(&s.state)) {
            self.news.push(format!("The settings of {} can't be read, so it has its usual ones.", kind.name()));
        }
        self.items.push(Item { id: self.last_id, kind, midi: saved.and_then(|s| s.midi), broken: false, renewed: None, told: None, drawn, face, on: saved.is_none_or(|s| s.on), home: Some(synth) });
        self.last_id
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }
    fn item_mut(&mut self, id: u32) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    /// Changes which pedals are on the board and their order, so that it can be undone.
    pub fn change(&mut self, to: Places) {
        if to == self.order { return }
        self.past.push(std::mem::replace(&mut self.order, to));
        self.next.clear();
        self.follow();
    }

    /// A new pedal at this place. None if the board is full.
    pub fn add(&mut self, kind: &'static Kind, at: usize) -> Option<u32> {
        if self.order.on.len() >= MOST { return None }
        let id = self.make(kind, None);
        let mut o = self.order.clone();
        o.on.insert(at.min(o.on.len()), id);
        self.change(o);
        Some(id)
    }

    /// A new pedal to hold over the board. `put` lays it down, `let_go` throws it away.
    pub fn take_up(&mut self, kind: &'static Kind) -> u32 {
        let id = self.make(kind, None);
        self.hand = Some(id);
        id
    }
    pub fn let_go(&mut self) {
        self.hand = None;
    }

    /// The board in this order, which may have one more than now: one that was off it, or the one in the hand.
    pub fn put(&mut self, on: Vec<u32>) {
        self.hand = None;
        if on.len() > MOST { return }
        let mut o = self.order.clone();
        o.hidden.retain(|h| !on.contains(&h.0));
        o.on = on;
        self.change(o);
    }

    pub fn hide(&mut self, id: u32) {
        let mut o = self.order.clone();
        let Some(at) = o.on.iter().position(|&i| i == id) else { return };
        o.on.remove(at);
        o.hidden.insert(0, (id, at));
        self.change(o);
    }

    /// Back on the board, where it was or at this place.
    pub fn show(&mut self, id: u32, at: Option<usize>) {
        if self.order.on.len() >= MOST { return }
        let mut o = self.order.clone();
        let Some(i) = o.hidden.iter().position(|h| h.0 == id) else { return };
        let (_, was) = o.hidden.remove(i);
        o.on.insert(at.unwrap_or(was).min(o.on.len()), id);
        self.change(o);
    }

    /// For good: out of the drawer too.
    pub fn forget(&mut self, id: u32) {
        let mut o = self.order.clone();
        o.hidden.retain(|h| h.0 != id);
        self.change(o);
    }

    /// Towards the amplifier, or with -1 towards the guitar.
    pub fn shift(&mut self, id: u32, by: isize) {
        let mut o = self.order.clone();
        let Some(i) = o.on.iter().position(|&i| i == id) else { return };
        let Some(to) = i.checked_add_signed(by).filter(|&t| t < o.on.len()) else { return };
        o.on.remove(i);
        o.on.insert(to, id);
        self.change(o);
    }

    pub fn can_undo(&self) -> (bool, bool) {
        (!self.past.is_empty(), !self.next.is_empty())
    }
    pub fn undo(&mut self) {
        let Some(o) = self.past.pop() else { return };
        self.next.push(std::mem::replace(&mut self.order, o));
        self.follow();
    }
    pub fn redo(&mut self) {
        let Some(o) = self.next.pop() else { return };
        self.past.push(std::mem::replace(&mut self.order, o));
        self.follow();
    }

    /// Steps on its footswitch. One that broke is made anew.
    pub fn step_on(&mut self, id: u32) {
        let Some(i) = self.item(id) else { return };
        if i.broken { self.renew(id); return }
        match i.drawn.get("on") {
            Some(v) => i.drawn.set("on", if v > 0.5 { 0.0 } else { 1.0 }),
            None => {
                let on = !i.on;
                if let Some(i) = self.item_mut(id) { i.on = on }
                // if it isn't there now, it goes with its switch as it is
                if self.sent.contains(&id) { self.send(Order::Switch(id, on)) }
            }
        }
    }

    /// Another of its kind with the same settings, in its place.
    fn renew(&mut self, id: u32) -> Option<&mut Item> {
        let (kind, saved) = self.item(id).map(|i| (i.kind, save(i, None)))?;
        let new = self.make(kind, Some(&saved));
        self.renewed.push((id, new));
        if self.learning == Some(id) { self.learning = Some(new) }
        let swap = |i: &mut u32| if *i == id { *i = new };
        for o in [&mut self.order].into_iter().chain(&mut self.past).chain(&mut self.next) {
            o.on.iter_mut().for_each(swap);
            o.hidden.iter_mut().for_each(|h| swap(&mut h.0));
        }
        self.follow();
        self.item_mut(new)
    }

    fn send(&mut self, mut o: Order) {
        // the audio thread, or the clock in its place, makes room within a few blocks
        let since = Instant::now();
        while let Err(back) = self.link.orders.push(o) {
            o = back;
            if self.stream.is_some() && since.elapsed() > FULL {
                self.stall();
                chain::tune(&mut o, self.player_rate());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Sends the audio thread what it lacks to have the board's order.
    fn follow(&mut self) {
        let want = self.order.on.clone();
        for id in self.sent.clone() {
            if !want.contains(&id) {
                self.sent.retain(|&s| s != id);
                self.send(Order::Take(id));
            }
        }
        // the one move that does it, if there is one
        let there: Vec<u32> = want.iter().copied().filter(|i| self.sent.contains(i)).collect();
        while self.sent != there {
            let moved = self.sent.iter().copied().find(|m| self.sent.iter().filter(|i| *i != m).eq(there.iter().filter(|i| *i != m)));
            let id = moved.unwrap_or_else(|| *there.iter().zip(&self.sent).find(|(a, b)| a != b).unwrap().0);
            let to = there.iter().position(|&i| i == id).unwrap();
            self.sent.retain(|&s| s != id);
            self.sent.insert(to, id);
            self.send(Order::Move(id, to));
        }
        for (at, id) in want.iter().enumerate() {
            if self.sent.contains(id) { continue }
            let Some(i) = self.item_mut(*id) else { continue };
            // one that is still on its way back goes again when it has come
            let Some(mut synth) = i.home.take() else { continue };
            let (on, rings) = (i.on, i.kind.rings);
            i.broken = false; // it starts from the beginning
            synth.activate(self.player_rate());
            let to = want[..at].iter().filter(|w| self.sent.contains(w)).count();
            self.sent.insert(to, *id);
            self.send(Order::Add(Pedal::new(*id, synth, on, rings), to));
        }
    }

    /// Takes in what the audio thread gives back, and drops the pedals that nothing can bring back.
    fn collect(&mut self) {
        let mut came = false;
        while let Some(b) = self.link.back.pop() {
            for p in match b { Back::One(p) => vec![p], Back::All(list) => list } {
                came = true;
                self.home(p);
            }
        }
        while let Some(id) = self.link.broken.pop() {
            let Some(i) = self.item_mut(id) else { continue };
            i.broken = true;
            let (name, again) = (i.kind.name(), i.renewed.is_some_and(|t| t.elapsed() < AGAIN));
            if again {
                self.news.push(format!("{name} keeps failing and is out of the sound. Step on it to start it again."));
            } else {
                self.news.push(format!("{name} failed and has started again."));
                if let Some(i) = self.renew(id) { i.renewed = Some(Instant::now()) }
            }
        }
        while let Some(id) = self.link.cut.pop() {
            let Some(i) = self.item_mut(id).filter(|i| i.told.is_none_or(|t| t.elapsed() > AGAIN)) else { continue };
            i.told = Some(Instant::now());
            let name = i.kind.name();
            self.news.push(format!("{name} cut out for a moment and has started anew."));
        }
        if came { self.follow() }
        let (order, past, next, sent, hand) = (&self.order, &self.past, &self.next, &self.sent, self.hand);
        let used = |id: u32| sent.contains(&id) || hand == Some(id) || [order].into_iter().chain(past).chain(next).any(|o| o.on.contains(&id) || o.hidden.iter().any(|h| h.0 == id));
        self.items.retain(|i| i.home.is_none() || used(i.id));
    }

    fn home(&mut self, mut p: Pedal) {
        p.synth.deactivate();
        if let Some(i) = self.item_mut(p.id) { i.home = Some(p.synth) }
    }

    // --- boards

    fn lay(&mut self, b: &Board) {
        let mut o = Places::default();
        for s in &b.pedals {
            let Some(kind) = pedals::find(&s.effect) else {
                self.news.push(format!("The board has a pedal that this program doesn't know, \"{}\". It is left out.", s.effect));
                continue;
            };
            if s.hidden.is_none() && o.on.len() >= MOST { continue }
            let id = self.make(kind, Some(s));
            match s.hidden { Some(at) => o.hidden.push((id, at)), None => o.on.push(id) }
        }
        (self.past, self.next) = (Vec::new(), Vec::new());
        self.order = o;
        let rate = self.player_rate();
        let mut list = Vec::with_capacity(MOST);
        for id in self.order.on.clone() {
            let Some(i) = self.item_mut(id) else { continue };
            let Some(mut synth) = i.home.take() else { continue };
            synth.activate(rate);
            list.push(Pedal::new(id, synth, i.on, i.kind.rings));
        }
        self.sent = self.order.on.clone();
        self.send(Order::Open(list));
    }

    /// The board as a file has it.
    pub fn board(&self) -> Board {
        let on = self.order.on.iter().map(|&id| (id, None));
        Board { pedals: on.chain(self.order.hidden.iter().map(|&(id, at)| (id, Some(at)))).filter_map(|(id, at)| Some(save(self.item(id)?, at))).collect() }
    }

    pub fn boards(&self) -> Vec<String> {
        self.store.boards()
    }

    /// The board that saving under this name would replace.
    pub fn same_board(&self, name: &str) -> Option<String> {
        self.store.same(name)
    }

    pub fn open_board(&mut self, name: &str) {
        let (b, wrong) = self.store.board(name);
        self.news.extend(wrong);
        let Some(b) = b else { return };
        self.lay(&b);
        self.settings.board = Some(name.into());
        self.named = Some(self.board());
        self.keep();
    }

    pub fn new_board(&mut self) {
        self.lay(&Board::default());
        (self.settings.board, self.named) = (None, None);
        self.keep();
    }

    pub fn save_board(&mut self, name: &str) {
        let b = self.board();
        match self.store.keep_board(name, &b) {
            Ok(()) => {
                self.settings.board = Some(name.into());
                self.named = Some(b);
            }
            Err(e) => self.news.push(format!("The board can't be saved: {e}")),
        }
        self.keep();
    }

    pub fn forget_board(&mut self, name: &str) {
        if let Err(e) = self.store.forget_board(name) { self.news.push(format!("The board can't be deleted: {e}")) }
        if self.settings.board.as_deref() == Some(name) { (self.settings.board, self.named) = (None, None) }
    }

    /// The open board is not as it was saved.
    pub fn changed(&self) -> bool {
        // what `keep` last saw
        self.settings.board.is_some() && self.named.is_some() && self.saved.is_some() && self.named != self.saved
    }

    /// Writes what has changed since the last time.
    fn keep(&mut self) {
        let now = self.board();
        let mut done = Ok(());
        if self.saved.as_ref() != Some(&now) {
            done = self.store.keep_now(&now);
            if done.is_ok() { self.saved = Some(now) }
        }
        if done.is_ok() && self.settings != self.kept {
            done = self.store.keep_settings(&self.settings);
            if done.is_ok() { self.kept = self.settings.clone() }
        }
        self.unsaved = done.err().map(|e| format!("The board can't be saved: {e}"));
    }

    // --- sound

    fn player_rate(&self) -> f64 {
        self.stream.as_ref().map_or(48000.0, |s| s.rate())
    }

    /// With nothing that calls it. A device may still be in its last call.
    fn player(&self) -> AtomicRefMut<'_, Player> {
        loop {
            if let Ok(p) = self.player.try_borrow_mut() { return p }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    pub fn device(&self, id: &Option<String>) -> Option<&Device> {
        self.devices.iter().find(|d| Some(&d.id) == id.as_ref())
    }
    /// The output to go with a newly chosen input: the same interface's, unless the player has the sound go elsewhere than where the guitar came in, to something that is there.
    pub fn partner(&self, input: &Device, was: &Option<String>, output: &Option<String>) -> Option<String> {
        if input.whole { return Some(input.id.clone()) }
        let unit = |id: &Option<String>| self.device(id).map(|d| d.unit.as_str());
        let free = self.device(output).is_none() || was == output || unit(was).is_some() && unit(was) == unit(output);
        let of = || self.devices.iter().find(|d| d.id == input.id && !d.outputs.is_empty()).or_else(|| self.devices.iter().find(|d| d.unit == input.unit && !d.outputs.is_empty()));
        if free { of().map(|d| d.id.clone()).or_else(|| output.clone().filter(|_| !self.device(output).is_some_and(|d| d.whole))) } else { output.clone() }
    }
    /// The input to go with a newly chosen output: the one there was, unless one of the two goes with nothing else.
    pub fn source(&self, output: &Device, input: &Option<String>) -> Option<String> {
        if output.whole { return Some(output.id.clone()) }
        if !self.device(input).is_some_and(|d| d.whole) { return input.clone() }
        let with = |d: &&Device| !d.whole && !d.inputs.is_empty();
        self.devices.iter().filter(with).find(|d| d.id == output.id).or_else(|| self.devices.iter().filter(with).find(|d| d.unit == output.unit)).map(|d| d.id.clone())
    }
    /// The input's number, counted from 0.
    pub fn channel(&self) -> u32 {
        self.settings.input.as_ref().and_then(|i| self.settings.channels.get(i)).copied().unwrap_or(0)
    }
    pub fn pair(&self) -> [u32; 2] {
        let d = self.device(&self.settings.output);
        // as long as nothing was chosen, one channel is both sides
        self.settings.output.as_ref().and_then(|o| self.settings.pairs.get(o)).copied().unwrap_or(if d.is_some_and(|d| d.outputs.len() == 1) { [0, 0] } else { [0, 1] })
    }
    pub fn level(&self) -> Level {
        self.told_level().unwrap_or_default()
    }
    /// What the player chose, or the device's name gives away.
    pub fn told_level(&self) -> Option<Level> {
        let known = || self.device(&self.settings.input).and_then(Level::of);
        self.settings.input.as_ref().and_then(|i| self.settings.levels.get(i)).cloned().or_else(known)
    }

    /// The board is heard, or not, as everything here says.
    fn speak(&self) {
        self.link.sound.store(self.silence.is_none() && self.measuring.is_none() && self.opening.is_none(), Release);
    }

    /// The guard may have acted since the last look.
    fn hear_of_howling(&mut self) {
        if self.link.howled.swap(false, AcqRel) {
            self.silence = Some(Silence::Howled);
            self.speak();
        }
    }

    /// What goes out may now come back another way, or louder: the guard is to believe nobody any more.
    fn doubt(&self) {
        self.link.changed.fetch_add(1, Release);
    }

    /// The guard has to know how late its own sound can come back. A device may say more once it runs.
    fn tell_delay(&self) {
        if let Some(d) = self.stream.as_ref().map(|s| s.delay()) { self.link.delay.store(d.input + d.output + d.blocks, Relaxed) }
    }

    /// Nothing that was played is still on its way out of the device.
    fn faded(&self) -> bool {
        self.stream.as_ref().is_none_or(|s| { let d = s.delay(); s.lost() || self.link.silent.load(Acquire) >= d.output + d.blocks })
    }

    /// `open`, as soon as the sound has faded out.
    fn reopen(&mut self) {
        (self.failed, self.wary) = (0, false);
        if self.faded() { return self.open() }
        self.opening = Some(Instant::now());
        self.speak();
    }

    /// The board goes on without a device, in time with a clock.
    fn on_the_clock(&mut self) {
        self.player().chain.start(48000.0, &self.link);
        self.clock = Some(Clock::start(io::call(self.player.clone(), self.link.clone())));
    }

    /// Whether only the player may turn the sound on again is kept for when it can be.
    fn keep_off(&mut self) {
        if let Some(s @ (Silence::Asked | Silence::Howled)) = self.silence.take() { self.off = Some(s) }
    }

    /// The device says nothing, but doesn't call any more.
    fn stall(&mut self) {
        let name = self.device(&self.settings.output).map_or("the device".into(), |d| d.name.clone());
        self.give_up(format!("{name} has stopped answering"));
    }

    /// The board goes on without the device, which is tried again later.
    fn give_up(&mut self, why: String) {
        (self.stream, self.clock, self.opening) = (None, None, None);
        self.hear_of_howling();
        self.keep_off();
        self.silence = Some(Silence::Trouble(why));
        self.tried = Instant::now();
        self.speak();
        self.on_the_clock();
    }

    /// Opens what the settings say, or says why not. The board is silent until `sound` is right again.
    pub fn open(&mut self) {
        (self.stream, self.clock, self.opening) = (None, None, None);
        self.hear_of_howling();
        (self.tried, self.called.1) = (Instant::now(), Instant::now());
        self.keep_off();
        self.link.sound.store(false, Release);
        self.devices = self.system.devices();
        for d in &self.devices { self.settings.names.insert(d.id.clone(), d.name.clone()); }
        let chosen = [&self.settings.input, &self.settings.output].map(|id| (id.clone(), self.device(id).cloned()));
        self.link.trim.set(10.0_f32.powf(self.level().trim() / 20.0));
        let (channel, pair) = (self.channel(), self.pair());
        self.link.input.store(channel, Relaxed);
        for (to, n) in self.link.outputs.iter().zip(pair) { to.store(n, Relaxed) }

        let why = match (self.allowed(), &chosen) {
            (Allowed::No, _) => Some(Silence::Refused),
            (_, [(None, _), _] | [_, (None, _)]) => Some(Silence::First),
            (Allowed::Unasked, _) => Some(Silence::Unasked),
            (_, [(Some(id), None), _] | [_, (Some(id), None)]) => Some(Silence::Gone(self.settings.names.get(id).unwrap_or(id).clone())),
            (_, [(Some(_), Some(d)), _]) if self.wary => Some(Silence::Trouble(format!("the program ended the last time it loaded {}, so it hasn't loaded it again", d.name))),
            (_, [(Some(i), _), (Some(o), _)]) => match self.stream(i, o) {
                Err(e) => Some(Silence::Trouble(e)),
                Ok(()) => None,
            },
        };
        if self.stream.is_none() { self.on_the_clock() }
        // opening may have taken long
        (self.tried, self.called.1) = (Instant::now(), Instant::now());
        if matches!(why, Some(Silence::Trouble(_))) { self.failed += 1 } else if self.stream.is_none() { self.failed = 0 }
        // opening may have shown what channels it has
        let input = self.device(&self.settings.input).cloned();
        self.silence = why.or_else(|| {
            let d = input.as_ref()?;
            if channel as usize >= d.inputs.len() { Some(Silence::NoChannel(channel + 1)) }
            else if !self.settings.started { Some(Silence::First) }
            else if d.built_in { Some(Silence::Microphone) }
            else if levels::own_mix(d, channel as usize) { Some(Silence::OwnMix) }
            else { self.off.clone() }
        });
        self.speak();
    }

    /// Whether it tries by itself to open what couldn't be opened. Not a driver for long: it is in the list without its interface too, holds the window up while
    /// it loads, and may show a message each time.
    pub fn tries(&self) -> bool {
        !self.device(&self.settings.input).is_some_and(|d| d.whole) || !self.wary && self.failed < 2
    }
    pub fn try_again(&mut self) {
        self.reopen();
    }

    fn stream(&mut self, input: &str, output: &str) -> Result<(), String> {
        // somebody else's program is about to become a part of this one
        if self.device(&self.settings.input).is_some_and(|d| d.whole) {
            self.settings.loading = Some(input.into());
            self.keep();
        }
        self.start(input, output)
    }

    fn start(&mut self, input: &str, output: &str) -> Result<(), String> {
        let mut s = self.system.open(input, output, self.block(), io::call(self.player.clone(), self.link.clone()))?;
        if !(8000.0..=400_000.0).contains(&s.rate()) { return Err(format!("its sample rate is {} Hz", s.rate())) }
        if self.devices.iter().any(|d| d.id == output && d.whole) {
            // now it has told its channels. Its block may be one that was chosen in its own window
            self.devices = self.system.devices();
            self.settings.blocks.insert(output.into(), s.frames());
            for (to, n) in self.link.outputs.iter().zip(self.pair()) { to.store(n, Relaxed) }
        }
        self.player().chain.start(s.rate(), &self.link);
        s.start()?;
        if !s.in_step() && self.apart.as_ref().is_none_or(|(i, o)| (&**i, &**o) != (input, output)) {
            self.apart = Some((input.into(), output.into()));
            self.news.push(APART.into());
        }
        self.stream = Some(s);
        self.tell_delay();
        Ok(())
    }

    /// The player's own switch. Turned on, it means it: also with the computer's microphone.
    pub fn sound(&mut self, on: bool) {
        if !on {
            self.silence.get_or_insert(Silence::Asked);
            self.speak();
        } else if self.can_sound() {
            self.settings.started = true;
            (self.silence, self.off) = (None, None);
            self.link.howled.store(false, Relaxed);
            self.link.opened.fetch_add(1, Release);
            self.speak();
        }
    }

    /// Whether the switch would do anything.
    pub fn can_sound(&self) -> bool {
        self.stream.is_some() && !matches!(self.silence, Some(Silence::NoChannel(_)))
    }

    /// In dB, and the loudest that can come out; the lowest is silence.
    pub fn set_volume(&mut self, db: f32) {
        let to = if db <= -60.0 { 0.0 } else { 10.0_f32.powf(db.min(0.0) / 20.0) };
        if to > self.link.volume.get() { self.doubt() }
        self.link.volume.set(to);
    }
    pub fn volume(&self) -> f32 {
        20.0 * self.link.volume.get().max(0.001).log10()
    }

    pub fn choose(&mut self, input: Option<String>, output: Option<String>) {
        let (other_in, other_out) = (input != self.settings.input, output != self.settings.output);
        (self.settings.input, self.settings.output) = (input, output);
        self.stop_measuring();
        // another input or output is for the player to hear when ready, and nobody knows how loud another output is
        if (other_in || other_out) && self.settings.started { self.silence = Some(Silence::Asked) }
        if other_out { self.set_volume(self.volume().min(QUIET)) }
        self.reopen();
    }
    /// The block that the player wants.
    pub fn block(&self) -> u32 {
        self.settings.output.as_ref().and_then(|o| self.settings.blocks.get(o)).copied().unwrap_or(self.settings.frames)
    }
    pub fn choose_frames(&mut self, frames: u32) {
        match self.device(&self.settings.output).filter(|d| d.whole).map(|d| d.id.clone()) {
            Some(id) => { self.settings.blocks.insert(id, frames); }
            None => self.settings.frames = frames,
        }
        self.reopen();
    }
    /// The audio thread fades out, takes it, and fades in.
    pub fn choose_channel(&mut self, n: u32) {
        let Some(i) = self.settings.input.clone() else { return };
        self.settings.channels.insert(i, n);
        self.stop_measuring();
        // another channel may be the mixer's own
        let mix = self.device(&self.settings.input).map(|d| ((n as usize) < d.inputs.len(), levels::own_mix(d, n as usize)));
        match mix {
            Some((false, _)) => self.silence = Some(Silence::NoChannel(n + 1)),
            Some((_, true)) => self.silence = Some(Silence::OwnMix),
            _ if matches!(self.silence, Some(Silence::NoChannel(_) | Silence::OwnMix)) => self.silence = Some(Silence::Asked),
            _ => {}
        }
        self.speak();
        self.link.input.store(n, Relaxed);
        self.doubt();
    }
    pub fn choose_pair(&mut self, pair: [u32; 2]) {
        let Some(o) = self.settings.output.clone() else { return };
        self.settings.pairs.insert(o, pair);
        for (to, n) in self.link.outputs.iter().zip(pair) { to.store(n, Relaxed) }
        self.doubt();
    }
    pub fn choose_level(&mut self, l: Level) {
        let Some(i) = self.settings.input.clone() else { return };
        self.link.trim.set(10.0_f32.powf(l.trim() / 20.0));
        self.settings.levels.insert(i, l);
        self.doubt();
    }

    /// Whether the driver has settings of its own to show, such as its block.
    pub fn has_panel(&self) -> bool {
        self.stream.as_ref().is_some_and(|s| s.has_panel())
    }
    pub fn show_panel(&self) {
        if let Some(s) = &self.stream { s.show_panel() }
    }

    /// The system has no say over a driver that goes past it.
    pub fn allowed(&self) -> Allowed {
        if self.device(&self.settings.input).is_some_and(|d| d.whole) { Allowed::Yes } else { self.system.allowed() }
    }
    pub fn ask(&self) {
        self.system.ask()
    }
    pub fn show_setting(&self) {
        self.system.show_setting()
    }

    /// From the string to the speaker: what the devices say, the blocks, and what the pedals add, in samples, and the rate. None without a stream.
    pub fn delay(&self) -> Option<(Delay, u32, f64)> {
        let s = self.stream.as_ref()?;
        let pedals = self.order.on.iter().filter_map(|&id| self.item(id)).filter(|i| i.is_on()).map(|i| i.face.latency()).sum();
        Some((s.delay(), pedals, s.rate()))
    }
    pub fn late(&self) -> u32 {
        self.stream.as_ref().map_or(0, |s| s.late())
    }
    pub fn frames(&self) -> Option<u32> {
        self.stream.as_ref().map(|s| s.frames())
    }

    /// The loudest at the guitar's input since the last call, as a share of full scale: for the meter and for `measuring`.
    pub fn guitar(&mut self) -> f32 {
        let level = self.link.inputs.get(self.channel() as usize).map_or(0.0, Number::take);
        let Some((since, loudest)) = &mut self.measuring else { return level };
        let began = *self.began.get_or_insert_with(Instant::now);
        // hum and noise don't begin it
        if level >= levels::SOFTEST { since.get_or_insert_with(Instant::now); }
        *loudest = loudest.max(level);
        if since.map_or(began.elapsed() > BEGIN, |s| s.elapsed() > HARD) {
            let found = Found::of(*loudest);
            self.stop_measuring();
            self.found = Some(found);
        }
        self.speak();
        level
    }

    /// Listens to how hard the guitar is played, with the sound off.
    pub fn measure(&mut self) {
        self.stop_measuring();
        // not what was played before
        if let Some(i) = self.link.inputs.get(self.channel() as usize) { i.take(); }
        self.measuring = Some((None, 0.0));
        self.speak();
    }
    pub fn stop_measuring(&mut self) {
        (self.measuring, self.began, self.found) = (None, None, None);
        self.speak();
    }
    /// Uses the level that was found. If that makes it much louder, the volume goes back to where it starts.
    pub fn take_found(&mut self) {
        let found = self.found.take();
        if let Some(Found::Level(l, _)) = found {
            if l.trim() > self.level().trim() + 6.0 { self.set_volume(self.volume().min(QUIET)) }
            self.choose_level(l);
        }
    }

    // --- MIDI

    /// Whether this message presses something: a note, or a controller that goes up.
    fn press(m: [u8; 3]) -> Option<[u8; 2]> {
        match m[0] & 0xF0 {
            0x90 if m[2] > 0 => Some([0x90, m[1]]),
            0xB0 if m[2] >= 64 => Some([0xB0, m[1]]),
            0xC0 => Some([0xC0, m[1]]),
            _ => None,
        }
    }

    fn midi_steps(&mut self) {
        while let Some(m) = self.ears.steps.pop() {
            let Some(p) = Self::press(m) else { continue };
            if let Some(id) = self.learning.take() {
                for i in &mut self.items { if i.midi == Some(p) { i.midi = None } }
                if let Some(i) = self.item_mut(id) { i.midi = Some(p) }
                continue;
            }
            for id in self.order.on.clone() {
                if self.item(id).is_some_and(|i| i.midi == Some(p)) { self.step_on(id) }
            }
        }
    }

    pub fn unlearn(&mut self, id: u32) {
        if let Some(i) = self.item_mut(id) { i.midi = None }
    }

    pub fn listen(&mut self, name: &str, on: bool) {
        self.settings.midi_off.retain(|k| k != name);
        if !on { self.settings.midi_off.push(name.into()) }
        self.midi.scan(&self.settings.midi_off);
    }

    /// Call it often.
    pub fn tick(&mut self) {
        for i in &self.items { i.face.tick() }
        self.collect();
        self.midi_steps();
        self.hear_of_howling();
        self.speak();
        self.tell_delay();
        let calls = self.link.calls.load(Relaxed);
        if self.stream.is_none() || calls != self.called.0 { self.called = (calls, Instant::now()) }
        if self.opening.is_some_and(|t| t.elapsed() > FADED || self.faded()) { self.open() }
        else if self.called.1.elapsed() > STALLED { self.stall() }
        let waited = self.tried.elapsed() > Duration::from_secs(1 << self.failed.saturating_sub(1).min(5));
        let runs = self.tried.elapsed() > SOON;
        if self.stream.is_some() && runs { self.failed = 0 }
        // it has had time to fall over. One that did is remembered until the player says something
        if runs && !self.wary { self.settings.loading = None }
        if self.stream.as_ref().is_some_and(|s| s.lost()) {
            if !runs { self.failed += 1 }
            if self.failed < 3 { self.open() } else { self.give_up("the device stops as soon as it starts".into()) }
        }
        else if waited && self.stream.is_none() && self.settings.input.is_some() && self.tries() {
            // whatever was missing may be back
            self.tried = Instant::now();
            let now = self.system.devices();
            let there = |id: &Option<String>| now.iter().any(|d| Some(&d.id) == id.as_ref());
            let answered = matches!(self.silence, Some(Silence::Refused | Silence::Unasked)) && self.allowed() == Allowed::Yes;
            if answered || matches!(self.silence, Some(Silence::Gone(_) | Silence::Trouble(_))) && there(&self.settings.input) && there(&self.settings.output) { self.open() }
        }
        if self.looked.elapsed() > Duration::from_secs(1) {
            self.looked = Instant::now();
            if self.system.changed() {
                self.devices = self.system.devices();
                // it may be the interface that the driver missed, unless the driver made it come and go by trying
                if self.stream.is_none() && runs && !self.tries() { self.failed = 1 }
            }
            if self.hears_midi { self.midi.scan(&self.settings.midi_off) }
            self.keep();
        }
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        // not with a click
        self.link.sound.store(false, Release);
        let since = Instant::now();
        while !self.faded() && since.elapsed() < Duration::from_millis(80) { std::thread::sleep(Duration::from_millis(2)) }
        (self.stream, self.clock) = (None, None);
        if !self.wary { self.settings.loading = None }
        let all = self.player().chain.empty();
        for p in all { self.home(p) }
        while let Some(o) = self.link.orders.pop() {
            match o {
                Order::Add(p, _) => self.home(p),
                Order::Open(list) => list.into_iter().for_each(|p| self.home(p)),
                _ => {}
            }
        }
        while let Some(b) = self.link.back.pop() {
            for p in match b { Back::One(p) => vec![p], Back::All(list) => list } { self.home(p) }
        }
        self.keep();
    }
}

/// As nih-plug saves it: the length, then JSON.
fn framed(state: &serde_json::Value) -> Vec<u8> {
    let json = serde_json::to_vec(state).unwrap_or_default();
    [&(json.len() as u64).to_le_bytes()[..], &json].concat()
}

fn save(i: &Item, hidden: Option<usize>) -> Saved {
    let state = i.face.save();
    let state = state.get(8..).and_then(|j| serde_json::from_slice(j).ok()).unwrap_or_default();
    Saved { effect: i.kind.kept().into(), on: i.on, midi: i.midi, hidden, state }
}

#[cfg(test)]
mod tests;
