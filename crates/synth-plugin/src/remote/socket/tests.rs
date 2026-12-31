use super::super::{Key, Notes};
use super::*;
use synth_panel::Library;
use synth_surface::cables::{Board, Jack};
use nih_plug::prelude::Params;
use std::collections::BTreeSet;
use std::os::fd::FromRawFd;
use std::sync::Weak;
use std::time::Instant;

const JACKS: &[Jack] = &[Jack { id: "a", name: "A", out: true, board: 0 }, Jack { id: "b", name: "B", out: true, board: 0 }, Jack { id: "x", name: "X", out: false, board: 0 }, Jack { id: "y", name: "Y", out: false, board: 0 }];

struct Rig {
    dir: PathBuf,
    server: Option<Server>,
    notes: Arc<Notes>,
    /// Gone when no thread holds the parameters any more.
    params: Weak<crate::effects::FxParams>,
}

impl Rig {
    fn new() -> Self {
        Self::with(Board::new(JACKS))
    }
    fn with(board: Board) -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("vs-{}-{}", std::process::id(), N.fetch_add(1, Relaxed)));
        let params = Arc::new(crate::effects::FxParams::default());
        let (ids, ptrs) = params.param_map().into_iter().map(|m| (m.0, m.1)).unzip::<_, _, Vec<_>, Vec<_>>();
        let notes = Arc::new(Notes::default());
        let weak = Arc::downgrade(&params);
        let target = Target {
            name: "Test", ids: Arc::new(ids), ptrs, _params: params, preset: Arc::default(), library: Arc::new(Library::new(Vec::new(), None, Arc::default())), shared: Arc::default(), notes: notes.clone(),
            cables: Arc::new(board), sounds: &[],
        };
        Self { server: Some(Server::start_in(&dir, target).unwrap()), dir, notes, params: weak }
    }
    fn connect(&self) -> Client {
        let c = UnixStream::connect(&self.server.as_ref().unwrap().path).unwrap();
        c.set_read_timeout(Some(HANGS)).unwrap();
        Client(BufReader::new(c))
    }
    /// What the audio thread does in a block.
    fn block(&self, keys: &mut BTreeSet<u8>) {
        if self.notes.audio_thread() { keys.clear() }
        self.notes.take(|n, k| match k {
            Key::On(_) => drop(keys.insert(n)),
            Key::Off => drop(keys.remove(&n)),
            Key::Press(_) => {}
        });
    }
}
impl Drop for Rig {
    fn drop(&mut self) {
        self.server = None;
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Longer than any delay on a busy computer: only what never comes takes this long.
const HANGS: Duration = Duration::from_secs(120);

struct Client(BufReader<UnixStream>);
impl Client {
    fn ask(&mut self, q: &Value) -> Value {
        writeln!(self.0.get_mut(), "{q}").unwrap();
        let mut a = String::new();
        self.0.read_line(&mut a).unwrap();
        serde_json::from_str(&a).unwrap()
    }
}

fn soon(what: &str, mut ok: impl FnMut() -> bool) {
    let t = Instant::now();
    while !ok() {
        assert!(t.elapsed() < HANGS, "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn closing_ends_every_thread() {
    // also when something has removed the socket's file, and with a client that says nothing. A host waits for it, so it has to be quick; a busy computer can hold up
    // one go, but not each of twenty
    for remove in [false, true] {
        let mut quickest = Duration::MAX;
        for _ in 0..20 {
            let mut r = Rig::new();
            let mut c = r.connect();
            assert_eq!(c.ask(&json!({"cmd": "info"}))["synth"], "Test");
            if remove { fs::remove_file(&r.server.as_ref().unwrap().path).unwrap() }
            let t = Instant::now();
            r.server = None;
            quickest = quickest.min(t.elapsed());
            assert!(r.params.upgrade().is_none(), "a thread is still running, file removed: {remove}");
            if quickest < Duration::from_secs(1) { break }
        }
        assert!(quickest < Duration::from_secs(1), "{quickest:?}, file removed: {remove}");
    }
}

#[test]
fn every_note_ends_when_the_queue_is_full() {
    let (r, mut keys) = (Rig::new(), BTreeSet::new());
    r.block(&mut keys);
    let all: Vec<u8> = (0..128).collect();
    // twice 128 notes fill the queue before the audio thread looks again
    let mut c = r.connect();
    for _ in 0..2 { assert_eq!(c.ask(&json!({"cmd": "notes", "on": all}))["ok"], true) }
    assert_eq!(c.ask(&json!({"cmd": "notes", "on": [60]}))["ok"], false, "there is no room");
    assert_eq!(c.ask(&json!({"cmd": "notes", "off": [1, 2]}))["ok"], true, "a note can always end");
    r.block(&mut keys);
    assert!(!keys.contains(&1) && !keys.contains(&2) && keys.contains(&3), "{keys:?}");
    // and again, with the client going away
    r.notes.audio_thread();
    for _ in 0..2 { assert_eq!(c.ask(&json!({"cmd": "notes", "on": all}))["ok"], true) }
    drop(c);
    soon("notes are left hanging", || { r.block(&mut keys); keys.is_empty() });
    // the way is clear again
    let mut c = r.connect();
    assert_eq!(c.ask(&json!({"cmd": "notes", "on": [60]}))["ok"], true);
    r.block(&mut keys);
    assert_eq!(keys, BTreeSet::from([60]));
}

#[test]
fn keys_can_be_pressed_harder() {
    let r = Rig::new();
    let mut c = r.connect();
    r.notes.audio_thread();
    assert_eq!(c.ask(&json!({"cmd": "notes", "on": [[60, 0.5]], "press": [[60, 0.25], [64, 7]], "off": [64]}))["ok"], true);
    for bad in [json!([60]), json!([[60]]), json!([[128, 0.5]])] {
        assert_eq!(c.ask(&json!({"cmd": "notes", "press": bad}))["ok"], false, "{bad}");
    }
    let mut got = Vec::new();
    r.notes.take(|n, k| got.push((n, k)));
    assert_eq!(got, [(60, Key::On(0.5)), (60, Key::Press(0.25)), (64, Key::Press(1.0)), (64, Key::Off)]);
}

#[test]
fn cables_are_listed_plugged_and_taken_out_and_a_mistake_changes_nothing() {
    let r = Rig::new();
    let mut c = r.connect();
    let mut ask = |q: Value| {
        let a = c.ask(&q);
        (a["ok"].as_bool().unwrap(), a)
    };
    let now = |a: &(bool, Value)| a.1["cables"].clone();
    let a = ask(json!({"cmd": "cables"}));
    assert_eq!((now(&a), a.1["jacks"][2].clone()), (json!([]), json!({"id": "x", "name": "X", "out": false, "board": 0})));
    assert_eq!(now(&ask(json!({"cmd": "cables", "plug": ["a > x", "b>y"]}))), json!(["a > x", "b > y"]));
    assert_eq!(now(&ask(json!({"cmd": "cables", "unplug": ["x"], "plug": ["a > y"]}))), json!(["a > y"]));
    ask(json!({"cmd": "cables", "unplug": ["b > y"]}));
    assert_eq!(now(&ask(json!({"cmd": "cables"}))), json!(["a > y"]), "that cable isn't in");
    assert_eq!(now(&ask(json!({"cmd": "cables", "unplug": ["a > y"]}))), json!([]));
    ask(json!({"cmd": "cables", "plug": ["a > y"]}));
    for bad in [
        json!({"plug": ["b > x", "a > nowhere"]}), json!({"plug": ["x > a"]}), json!({"plug": "b > x"}), json!({"plug": [1]}),
        json!({"unplug": ["y", "z"]}), json!({"unplug": ["a"]}), json!({"unplug": {}}),
    ] {
        let mut q = bad.clone();
        q["cmd"] = "cables".into();
        assert!(!ask(q).0, "{bad}");
    }
    assert!(!ask(json!({"cmd": "patch", "name": "Bad", "values": {}, "cables": ["a > b"]})).0);
    assert_eq!(now(&ask(json!({"cmd": "cables"}))), json!(["a > y"]));
    assert!(ask(json!({"cmd": "patch", "name": "New", "values": {}, "cables": ["b > x"]})).0);
    assert_eq!(now(&ask(json!({"cmd": "cables"}))), json!(["b > x"]));
    assert!(ask(json!({"cmd": "patch", "name": "None", "values": {}})).0);
    assert_eq!(now(&ask(json!({"cmd": "cables"}))), json!([]), "a patch without cables takes them out");
}

#[test]
fn a_matrix_has_pins_of_three_kinds_and_a_sequence_goes_in_and_out() {
    let r = Rig::with(Board::matrix(JACKS));
    let mut c = r.connect();
    let mut cables = |q: Value| c.ask(&q);
    assert_eq!(cables(json!({"cmd": "cables", "plug": ["a > x", "b > x red", "b > y green"]}))["cables"], json!(["a > x", "b > x red", "b > y green"]));
    assert_eq!(cables(json!({"cmd": "cables", "unplug": ["a > x"]}))["cables"], json!(["b > x red", "b > y green"]));
    assert_eq!(cables(json!({"cmd": "cables", "unplug": ["x"]}))["cables"], json!(["b > y green"]));
    assert_eq!(cables(json!({"cmd": "cables", "plug": ["a > x blue"]}))["ok"], false);
    assert_eq!(cables(json!({"cmd": "sequence", "notes": "20: 60 0 10"}))["notes"], "20: 60 0 10");
    assert_eq!(cables(json!({"cmd": "sequence", "notes": "20: 60"}))["ok"], false);
    for bad in [json!("x"), json!(["20: 60 0 10"]), json!(1)] {
        assert_eq!(cables(json!({"cmd": "patch", "name": "One", "values": {}, "sequence": bad}))["ok"], false);
        assert_eq!(cables(json!({"cmd": "sequence", "notes": bad}))["ok"], false);
    }
    assert_eq!(cables(json!({"cmd": "patch", "name": "One", "values": {}}))["ok"], true);
    assert_eq!(cables(json!({"cmd": "sequence"}))["notes"], "20: 60 0 10", "a patch without a sequence leaves it alone");
    assert_eq!(cables(json!({"cmd": "patch", "name": "Two", "values": {}, "sequence": "30: 61 0 10"}))["ok"], true);
    assert_eq!(cables(json!({"cmd": "sequence"}))["notes"], "30: 61 0 10");
}

fn cpu() -> Duration {
    let mut u: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
    let d = |t: libc::timeval| Duration::new(t.tv_sec as u64, t.tv_usec as u32 * 1000);
    d(u.ru_utime) + d(u.ru_stime)
}

/// Run by the test below in a process of its own, because it measures the whole process and breaks its file handles.
#[test]
#[ignore]
fn failing_accept_child() {
    let r = Rig::new();
    let idle = |what: &str| {
        let before = cpu();
        std::thread::sleep(Duration::from_millis(500));
        let used = cpu() - before;
        assert!(used < Duration::from_millis(50), "{what}: {used:?} of processor time in half a second");
    };
    // no file handles left: a client is turned away, and the next one is served
    let mut limit: libc::rlimit = unsafe { std::mem::zeroed() };
    unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) };
    limit.rlim_cur = 64;
    assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) }, 0);
    let mut taken = Vec::new();
    while let Ok(f) = fs::File::open("/dev/null") { taken.push(f) }
    taken.pop();
    let c = UnixStream::connect(&r.server.as_ref().unwrap().path);
    idle("no handles");
    drop((taken, c));
    assert_eq!(r.connect().ask(&json!({"cmd": "info"}))["ok"], true);
    // an error that stays: the handle is no socket any more
    let null = fs::File::open("/dev/null").unwrap();
    let listener = (3..64).find(|fd| {
        let s = std::mem::ManuallyDrop::new(unsafe { UnixStream::from_raw_fd(*fd) });
        s.local_addr().is_ok_and(|a| a.as_pathname() == Some(&r.server.as_ref().unwrap().path)) && s.peer_addr().is_err()
    }).unwrap();
    assert_eq!(unsafe { libc::dup2(null.as_raw_fd(), listener) }, listener);
    idle("a dead listener");
}

#[test]
fn a_failing_accept_takes_no_processor_time() {
    let name = "remote::socket::tests::failing_accept_child";
    let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["--ignored", "--exact", name]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && text.contains("1 passed"), "{text}");
}
