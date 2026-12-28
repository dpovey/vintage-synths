//! Puts a sound through the reverb every synth has, with none of the dry: room IN.wav OUT.wav DECAY_S SECONDS_MORE. 48 kHz, 16-bit stereo.
use synth_dsp::fx::{Slot, reverb};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [from, to, decay, more] = &a[..] else { panic!("room IN.wav OUT.wav DECAY_S SECONDS_MORE") };
    let wav = std::fs::read(from).expect("the sound");
    let mut sides = [vec![], vec![]];
    for f in wav[44..].chunks_exact(4) { for c in 0..2 { sides[c].push(i16::from_le_bytes([f[2 * c], f[2 * c + 1]]) as f32 / 32768.0) } }
    let n = sides[0].len() + (more.parse::<f32>().expect("seconds") * 48000.0) as usize;
    sides.iter_mut().for_each(|s| s.resize(n, 0.0));
    let [l, r] = &mut sides;
    Slot::new(&reverb::INFO, 48000.0).process(true, &[decay.parse().expect("seconds"), 0.6, 1.0], l, r);
    let mut out = wav[..44].to_vec();
    out[4..8].copy_from_slice(&(36 + 4 * n as u32).to_le_bytes());
    out[40..44].copy_from_slice(&(4 * n as u32).to_le_bytes());
    for i in 0..n { for s in &sides { out.extend(((s[i].clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()) } }
    std::fs::write(to, out).expect("written");
}
