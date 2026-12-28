//! Puts the icon in the Windows program. `scripts/icon.py` makes the file.

fn main() {
    println!("cargo:rerun-if-changed=icon/icon.res");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-arg-bins={}/icon/icon.res", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    }
}
