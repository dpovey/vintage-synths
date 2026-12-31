//! Draws the filter's circuit into notes/: `cargo run -p octar81 --example schematic`.

fn main() {
    let to = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../notes/octar81-filter-schematic.html");
    std::fs::write(to, octar81::drawing::page()).unwrap();
    println!("notes/octar81-filter-schematic.html");
}
