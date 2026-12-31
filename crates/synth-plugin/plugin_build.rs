//! Build script of every effect, and a part of every synth's: its name and version, for Windows.
#[path = "version.rs"]
mod version;

fn main() {
    println!("cargo:rerun-if-changed=../../crates/synth-plugin/plugin_build.rs");
    plugin();
}

/// `bundle.env` has the plug-in's name.
pub fn plugin() {
    println!("cargo:rerun-if-changed=bundle.env");
    println!("cargo:rerun-if-changed=../../crates/synth-plugin/version.rs");
    let env = std::fs::read_to_string("bundle.env").unwrap();
    let name = env.lines().find_map(|l| l.strip_prefix("NAME=")).unwrap();
    version::link("cdylib", name, &format!("{name}.vst3"));
}
