//! The Unix socket behind `remote`: one thread waits for clients, and one more serves each.

use super::Target;
use serde_json::{Map, Value, json};
use std::io::ErrorKind::{ConnectionAborted, Interrupted, WouldBlock};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;
use std::{fs, net::Shutdown};

/// Room for the longest patch file in hexadecimal digits, or for a sampler the longest recording: 16 MB, three minutes of a CD's mono.
const fn longest_line(sampler: bool) -> u64 {
    2 * if sampler { 16 << 20 } else { synth_panel::LONGEST } + 1024
}
const MAX_CLIENTS: usize = 8;

pub struct Server {
    path: PathBuf,
    /// Shutting it down ends the thread that waits for clients.
    stop: UnixStream,
    clients: Arc<Mutex<Vec<(UnixStream, JoinHandle<()>)>>>,
    accept: Option<JoinHandle<()>>,
}

impl Server {
    /// None if the socket can't be made, for example in a sandboxed host: the synth then works without it.
    pub fn start(t: Target) -> Option<Self> {
        Self::start_in(&PathBuf::from(std::env::var_os("HOME")?).join("Library/Caches/vintage-synths"), t)
    }

    fn start_in(dir: &Path, t: Target) -> Option<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(1);
        fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).ok()?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).ok()?;
        let (stop, stopped) = UnixStream::pair().ok()?;
        let path = loop {
            let path = dir.join(format!("{}-{}-{}.sock", t.name, std::process::id(), COUNT.fetch_add(1, Relaxed)));
            // the same synth in another format, in the same host, counts for itself
            if UnixStream::connect(&path).is_err() { break path }
        };
        let _ = fs::remove_file(&path); // a crashed process may have had our number
        let listener = UnixListener::bind(&path).ok()?;
        // from here on, dropping it removes the file
        let mut server = Self { path, stop, clients: Arc::default(), accept: None };
        listener.set_nonblocking(true).ok()?;
        let (clients, t) = (server.clients.clone(), Arc::new(t));
        server.accept = Some(
            std::thread::Builder::new().name("synth-remote".into()).spawn(move || {
                let mut failed = false;
                while !wait(&stopped, if failed { None } else { Some(&listener) }) {
                    let c = listener.accept();
                    // the handle for a client may come back, so try again, but not at once
                    failed = matches!(&c, Err(e) if !matches!(e.kind(), WouldBlock | Interrupted | ConnectionAborted));
                    let Ok((c, _)) = c else { continue };
                    let Ok(mut list) = clients.lock() else { return };
                    list.retain(|(_, h): &(UnixStream, JoinHandle<()>)| !h.is_finished());
                    if list.len() >= MAX_CLIENTS || c.set_nonblocking(false).is_err() { continue }
                    let (Ok(ours), t) = (c.try_clone(), t.clone()) else { continue };
                    if let Ok(h) = std::thread::Builder::new().name("synth-client".into()).spawn(move || serve(c, &t)) {
                        list.push((ours, h));
                    }
                }
            }).ok()?
        );
        Some(server)
    }
}

/// Waits for a client, or without a listener for half a second. True when it is time to end.
fn wait(stopped: &UnixStream, listener: Option<&UnixListener>) -> bool {
    let on = |fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
    // a negative handle is passed over
    let mut fds = [on(stopped.as_raw_fd()), on(listener.map_or(-1, |l| l.as_raw_fd()))];
    // Safety: `fds` is valid for its length
    let n = unsafe { libc::poll(fds.as_mut_ptr(), 2, if listener.is_some() { -1 } else { 500 }) };
    if n < 0 { std::thread::sleep(Duration::from_millis(100)) }
    n > 0 && fds[0].revents != 0
}

impl Drop for Server {
    /// Ends every thread: the host may unload this code next.
    fn drop(&mut self) {
        // not only closed: a child process of the host may have a copy
        let _ = self.stop.shutdown(Shutdown::Both);
        if let Some(a) = self.accept.take() { let _ = a.join(); }
        let _ = fs::remove_file(&self.path);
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
    let longest = longest_line(t.shared.bank.is_some());
    loop {
        let mut line = String::new();
        match (&mut lines).take(longest).read_line(&mut line) {
            Ok(n) if n > 0 && line.ends_with('\n') => {}
            Ok(0) => break,
            _ => {
                let _ = writeln!(out, "{}", json!({"ok": false, "error": format!("a request is one line of UTF-8 under {} MB", longest >> 20)}));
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
    t.notes.add(&[], &held, &[]);
    let _ = out.shutdown(Shutdown::Both); // `Server` has a copy, which would keep it open
}

#[cfg(test)]
mod tests;
