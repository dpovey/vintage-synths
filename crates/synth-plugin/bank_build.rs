//! Build script of every synth: gathers `patches/<synth>/<bank>/*.json` into one JSON list the plug-in carries.
#[path = "plugin_build.rs"]
#[allow(dead_code)]
mod plugin_build;
use std::{env, fs, path::Path};

fn main() {
    plugin_build::plugin();
    let dir = Path::new("../../patches").join(env::var("CARGO_PKG_NAME").unwrap());
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-changed=../../crates/synth-plugin/bank_build.rs");
    let mut all = Vec::new();
    let names = |d: &Path| {
        let mut v: Vec<_> = fs::read_dir(d).unwrap().map(|e| e.unwrap().path()).collect();
        v.sort();
        v
    };
    for bank in names(&dir).into_iter().filter(|p| p.is_dir()) {
        println!("cargo:rerun-if-changed={}", bank.display());
        for f in names(&bank).into_iter().filter(|p| p.extension().is_some_and(|x| x == "json")) {
            println!("cargo:rerun-if-changed={}", f.display());
            let (bank, text) = (bank.file_name().unwrap().to_string_lossy(), fs::read_to_string(&f).unwrap());
            all.push(format!("{{\"bank\":\"{bank}\",\"patch\":{text}}}"));
        }
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("bank.json"), format!("[{}]", all.join(","))).unwrap();
}
