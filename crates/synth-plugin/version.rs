//! For build scripts: the details that Windows shows for a file under Properties, such as the product and its version.
//! SignPath signs only files that have them (notes/packaging.md). `scripts/icon.py` writes the app's icon in the same format.
use std::{env, fs, path::Path};

/// Links them into the file that is being built, if that is for Windows. `what` is "cdylib" or "bins", `file` the file's own name.
pub fn link(what: &str, name: &str, file: &str) {
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let to = Path::new(&env::var("OUT_DIR").unwrap()).join("version.res");
    fs::write(&to, resource(&version, name, file, what == "cdylib")).unwrap();
    println!("cargo:rustc-link-arg-{what}={}", to.display());
}

/// A .res file: an empty resource, then a VERSIONINFO.
fn resource(version: &str, name: &str, file: &str, library: bool) -> Vec<u8> {
    let n: Vec<u32> = version.split('.').map(|x| x.parse().unwrap()).collect();
    let (high, low) = (n[0] << 16 | n[1], n[2] << 16);
    // signature, its own version, the file's and the product's, mask, flags, Windows NT, program or library, subtype, date
    let fixed = [0xFEEF_04BD, 0x1_0000, high, low, high, low, 0x3F, 0, 0x4_0004, if library { 2 } else { 1 }, 0, 0, 0];
    let strings = [
        ("CompanyName", "Dpvy"),
        ("FileDescription", name),
        ("FileVersion", version),
        ("LegalCopyright", "Copyright Dean Povey. MIT licence."),
        ("OriginalFilename", file),
        ("ProductName", "Vintage Synths"),
        ("ProductVersion", version),
    ];
    let strings = strings.map(|(key, text)| block(key, 1, &wide(text), &[]));
    // US English, Unicode
    let table = block("StringFileInfo", 1, &[], &[block("040904B0", 1, &[], &strings)]);
    let languages = block("VarFileInfo", 1, &[], &[block("Translation", 0, &[0x09, 0x04, 0xB0, 0x04], &[])]);
    let fixed: Vec<u8> = fixed.into_iter().flat_map(u32::to_le_bytes).collect();
    let info = block("VS_VERSION_INFO", 0, &fixed, &[table, languages]);
    let mut out = entry(0, 0, &[]);
    out.extend(entry(16, 1, &info));
    out
}

fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn pad(v: &mut Vec<u8>) {
    v.resize(v.len().next_multiple_of(4), 0);
}

/// Its length, its value's (for text in characters), whether it is text, its name, the value and what is inside, each from a multiple of 4.
fn block(key: &str, text: u16, value: &[u8], inside: &[Vec<u8>]) -> Vec<u8> {
    let length = if text == 1 { value.len() / 2 } else { value.len() };
    let mut b = [[0; 2], (length as u16).to_le_bytes(), text.to_le_bytes()].concat();
    b.extend(wide(key));
    pad(&mut b);
    b.extend(value);
    for i in inside {
        pad(&mut b);
        b.extend(i);
    }
    let all = (b.len() as u16).to_le_bytes();
    b[..2].copy_from_slice(&all);
    b
}

fn entry(kind: u16, name: u16, data: &[u8]) -> Vec<u8> {
    let mut e = [(data.len() as u32).to_le_bytes(), 32u32.to_le_bytes()].concat();
    for x in [0xFFFF, kind, 0xFFFF, name, 0, 0, 0x1030, 0x409, 0, 0, 0, 0] {
        e.extend(x.to_le_bytes());
    }
    e.extend(data);
    pad(&mut e);
    e
}
