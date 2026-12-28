//! The Unix socket behind `remote`: one thread waits for clients, and one more serves each.

use super::Target;
use serde_json::{Map, Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::{fs, net::Shutdown};

const MAX_LINE: u64 = 64 * 1024;
const MAX_CLIENTS: usize = 8;

pub struct Server {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    clients: Arc<Mutex<Vec<(UnixStream, JoinHandle<()>)>>>,
    accept: Option<JoinHandle<()>>,
}

impl Server {
    /// None if the socket can't be made, for example in a sandboxed host: the synth then works without it.
    pub fn start(t: Target) -> Option<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(1);
        let dir = PathBuf::from(std::env::var_os("HOME")?).join("Library/Caches/vintage-synths");
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).ok()?;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).ok()?;
        let path = dir.join(format!("{}-{}-{}.sock", t.name, std::process::id(), COUNT.fetch_add(1, Relaxed)));
        let _ = fs::remove_file(&path); // a crashed process may have had our number
        let listener = UnixListener::bind(&path).ok()?;
        let (stop, clients) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(Vec::new())));
        let accept = {
            let (stop, clients, t) = (stop.clone(), clients.clone(), Arc::new(t));
            std::thread::Builder::new().name("synth-remote".into()).spawn(move || {
                for c in listener.incoming() {
                    if stop.load(Relaxed) { return }
                    let Ok(c) = c else { continue };
                    let Ok(mut list) = clients.lock() else { return };
                    list.retain(|(_, h): &(UnixStream, JoinHandle<()>)| !h.is_finished());
                    if list.len() >= MAX_CLIENTS { continue }
                    let (Ok(ours), t) = (c.try_clone(), t.clone()) else { continue };
                    if let Ok(h) = std::thread::Builder::new().name("synth-client".into()).spawn(move || serve(c, &t)) {
                        list.push((ours, h));
                    }
                }
            })
        };
        Some(Self { path, stop, clients, accept: Some(accept.ok()?) })
    }
}

impl Drop for Server {
    /// Ends every thread: the host may unload this code next.
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        let woken = UnixStream::connect(&self.path).is_ok();
        let _ = fs::remove_file(&self.path);
        // if the socket file is gone the thread can't be woken, and waiting for it would hang the host
        if let (true, Some(a)) = (woken, self.accept.take()) { let _ = a.join(); }
        if let Ok(mut list) = self.clients.lock() {
            for (c, h) in list.drain(..) {
                let _ = c.shutdown(Shutdown::Both);
                let _ = h.join();
            }
        }
    }
}

fn serve(c: UnixStream, t: &Target) {
    let Ok(mut out) = c.try_clone() else { return };
    let mut lines = BufReader::new(c);
    let mut held = Vec::new();
    loop {
        let mut line = String::new();
        match (&mut lines).take(MAX_LINE).read_line(&mut line) {
            Ok(n) if n > 0 && line.ends_with('\n') => {}
            Ok(0) => break,
            _ => {
                let _ = writeln!(out, "{}", json!({"ok": false, "error": "a request is one line of UTF-8 under 64 KB"}));
                break;
            }
        }
        let answer = match serde_json::from_str(&line).map_err(|e| e.to_string()).and_then(|q: Value| t.answer(&q, &mut held)) {
            Ok(mut m) => {
                m.insert("ok".into(), true.into());
                m
            }
            Err(e) => Map::from_iter([("ok".to_string(), false.into()), ("error".to_string(), e.into())]),
        };
        if writeln!(out, "{}", Value::Object(answer)).is_err() { break }
    }
    held.iter().for_each(|n| { t.notes.queue.push((*n, 0.0)).ok(); });
    let _ = out.shutdown(Shutdown::Both); // `Server` has a copy, which would keep it open
}
