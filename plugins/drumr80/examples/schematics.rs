//! Draws Drum-R80's circuits into notes/: `cargo run -p drumr80 --example schematics`.

fn main() {
    let notes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../notes");
    for (file, title, block) in drumr80::schematics() {
        let sheet = synth_schematic::Sheet::new(&block);
        for fault in sheet.faults() { eprintln!("{file}: {fault}") }
        std::fs::write(notes.join(file).with_extension("html"), synth_schematic::page(title, &sheet)).unwrap();
        println!("notes/{file}.html, {} parts", sheet.parts.len());
    }
}
