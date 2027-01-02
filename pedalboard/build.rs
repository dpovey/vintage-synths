//! Puts the icon, the name and the version in the Windows program. `scripts/icon.py` makes the icon's file.
#[path = "../crates/synth-plugin/version.rs"]
mod version;

fn main() {
    println!("cargo:rerun-if-changed=icon/icon.res");
    println!("cargo:rerun-if-changed=../crates/synth-plugin/version.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-arg-bins={}/icon/icon.res", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    }
    version::link("bins", "Vintage Pedalboard", "Vintage Pedalboard.exe");
}
