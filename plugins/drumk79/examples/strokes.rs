//! Every drum once, as wav files in volts at the mixer, for scripts/drumk79_compare.py: `cargo run --example strokes -- DIR [RATE] [printed]`.

use drumk79::kit::{DRUMS, Drum, Kit, Sound, mixer_seconds};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (to, sr) = (&args[0], args.get(1).map_or(96000.0, |r| r.parse().unwrap()));
    std::fs::create_dir_all(to).unwrap();
    for (name, d, conga) in [
        ("bass", Drum::Bass, false), ("snare", Drum::Snare, false), ("tom_low", Drum::Low, false), ("tom_high", Drum::High, false),
        ("conga_low", Drum::Low, true), ("conga_high", Drum::High, true), ("rim", Drum::Rim, false), ("claves", Drum::Claves, false),
        ("bell", Drum::Bell, false), ("hat", Drum::Closed, false), ("hat_open", Drum::Open, false), ("cymbal", Drum::Cymbal, false),
    ] {
        if std::env::var("ONLY").is_ok_and(|o| !o.split(',').any(|o| o == name)) { continue }
        let mut kit = Kit::new(sr);
        let sound = Sound { conga: [conga; 2], ..Default::default() };
        let mut awake = [false; DRUMS];
        awake[d as usize] = true;
        let n = (0.7 * sr) as usize;
        // sixteen strokes one after the other, with the same rest between
        let mut x = Vec::new();
        let (mut z, k) = (0.0, 1.0 / (0.5 + mixer_seconds(&sound.balance) * sr));
        for _ in 0..16 {
            kit.rest(d);
            kit.hit(d, 0.06, &sound);
            for _ in 0..n {
                let y = kit.next(&sound, &awake)[d as usize];
                z += (y - z) * k;
                x.push(z - y);
            }
        }
        let mut f = std::io::BufWriter::new(std::fs::File::create(format!("{to}/{name}.wav")).unwrap());
        let len = 4 * x.len() as u32;
        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + len).to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt \x10\0\0\0\x03\0\x01\0").unwrap();
        for v in [sr as u32, 4 * sr as u32] { f.write_all(&v.to_le_bytes()).unwrap() }
        f.write_all(b"\x04\0\x20\0data").unwrap();
        f.write_all(&len.to_le_bytes()).unwrap();
        for v in x { f.write_all(&v.to_le_bytes()).unwrap() }
    }
}
