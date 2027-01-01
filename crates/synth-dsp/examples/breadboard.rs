//! What a circuit costs that can be changed while it sounds: how long one takes to build and try out, and its share of one core while it plays, by the code that was written
//! for the stock circuit and by lists. `cargo run --release -p synth-dsp --example breadboard`, on a quiet machine.
use std::{hint::black_box, time::Instant};
use synth_dsp::{
    Noise,
    breadboard::{Board, Player, read_changes},
    fx::rat,
};

const HOST: f64 = 48_000.0;
const BLOCK: usize = 256;
/// DISTORTION and FILTER in the middle.
const HALF: [f64; 2] = [0.15, 0.15];
const CHANGES: [(&str, &str); 9] = [
    ("stock", ""),
    ("C8 10 nF", "C8 = 10n"),
    ("red LEDs", "D1 = red-LED\nD2 = red-LED"),
    ("germanium", "D1 = 1N34A\nD2 = 1N34A"),
    ("no diodes", "D1 out\nD2 out"),
    ("R5 out", "R5 out"),
    ("a capacitor more", "X1 + capacitor 47n clipped ground"),
    ("a diode more", "D1.2 > x\nX1 + diode 1N914 x ground"),
    ("C7 cut off", "C7.2 > nowhere"),
];

fn board(steps: usize, by_code: bool) -> (Board<2>, Player<2>) {
    let (board, player, _) = Board::new(rat::parts(), vec![], &HALF, HOST * steps as f64, by_code.then_some(rat::WRITTEN), false).unwrap();
    (board, player)
}
/// Shares of a core: a quarter of the blocks take less, half do, and nearly all. The machine does other work too, so each block's own time counts.
fn cost(player: &mut Player<2>, steps: usize, x: &[f64]) -> [f64; 3] {
    let mut times: Vec<f64> = x.chunks_exact(BLOCK).map(|x| {
        let start = Instant::now();
        player.begin();
        let mut last = 0.0;
        for &x in x {
            // a line between two samples is as good as the pedal's filter, for this
            for k in 1..=steps { black_box(player.process([last + (x - last) * k as f64 / steps as f64; 2])); }
            last = x;
        }
        100.0 * start.elapsed().as_secs_f64() * HOST / BLOCK as f64
    }).collect();
    times.sort_by(f64::total_cmp);
    [0.25, 0.5, 0.99].map(|q| times[(times.len() as f64 * q) as usize])
}

fn main() {
    let n = HOST as usize;
    let chord: Vec<f64> = (0..n).map(|i| [110.0, 164.8, 220.0, 277.2].iter().map(|hz| ((hz * i as f64 / HOST).fract() - 0.5) * 0.2).sum()).collect();
    let mut hiss = Noise::new(3);
    let noise: Vec<f64> = (0..n).map(|_| hiss.next() as f64).collect();
    let only_builds = std::env::args().any(|a| a == "builds");
    println!("% of a core for a stereo pair, at a quarter of the blocks, half and 99 %");
    for (what, changes) in CHANGES.into_iter().filter(|_| !only_builds) {
        for (how, by_code, steps) in [("code, 8 steps", true, 8), ("lists, 8 steps", false, 8), ("lists, 4 steps", false, 4)] {
            let (mut board, mut player) = board(steps, by_code);
            let report = board.set(read_changes(changes, board.stock()).0).unwrap();
            if by_code && !report.written { continue }
            cost(&mut player, steps, &chord[..n / 4]);
            let all = [&vec![0.0; n / 2], &chord, &noise].map(|x| cost(&mut player, steps, x).map(|c| format!("{c:5.1}")).join(" "));
            println!("{what:18} {how:15} rest {} | chord {} | loud noise {} | {:.0} sums a step, {:.1} rounds", all[0], all[1], all[2], report.sums, report.rounds);
        }
    }
    println!("\nms to build and try out, at a quarter of 40 builds, half and nearly all; and without the trial");
    for (what, changes) in CHANGES {
        // at so low a rate the trial is next to nothing: what is left are the lists, the resting points and the search for slow oscillations
        let [all, bare] = [HOST * 8.0, 4000.0].map(|rate| {
            let (mut board, _player, _) = Board::<2>::new(rat::parts(), vec![], &HALF, rate, Some(rat::WRITTEN), false).unwrap();
            let changes = read_changes(changes, board.stock()).0;
            let mut times: Vec<f64> = (0..40).map(|_| { let start = Instant::now(); black_box(board.set(changes.clone())).ok(); 1e3 * start.elapsed().as_secs_f64() }).collect();
            times.sort_by(f64::total_cmp);
            [10, 20, 38].map(|i| times[i])
        });
        println!("{what:18} {:5.1} {:5.1} {:5.1}; {:5.1}", all[0], all[1], all[2], bare[0]);
    }
    // while one circuit fades into the other both are solved, and the first block also takes over the volts
    let (mut board, mut player) = board(8, true);
    cost(&mut player, 8, &chord[..n / 4]);
    let mut taken = vec![];
    for i in 0..40 {
        board.set(read_changes(["C8 = 10n", ""][i % 2], board.stock()).0).unwrap();
        let start = Instant::now();
        player.begin();
        taken.push(1e6 * start.elapsed().as_secs_f64());
        cost(&mut player, 8, &chord[i * 1000..i * 1000 + 1200 / BLOCK * BLOCK]);
        for _ in 0..8000 { player.process([0.0; 2]); }
        player.begin();
    }
    taken.sort_by(f64::total_cmp);
    println!("\ntaking over: {:.1} us, at most {:.1}", taken[20], taken[39]);
}
