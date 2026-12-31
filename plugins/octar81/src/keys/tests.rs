use super::*;

const WHOLE: Buttons = Buttons { play: Play::Whole(LOWER), how: [How::Poly1; 2], hold: [false; 2], arp: None, octaves: 1, ext: false, ext_step: 0.25 };
const SPLIT: Buttons = Buttons { play: Play::Split(60), ..WHOLE };
const DUAL: Buttons = Buttons { play: Play::Dual, ..WHOLE };

fn playing(b: &Buttons, keys: &[u8]) -> Keys {
    let mut k = Keys::new();
    keys.iter().for_each(|n| k.on(*n, 1.0, b));
    k
}
/// The keys of a half's voices.
fn of(k: &Keys, half: usize) -> Vec<u8> {
    let mut v: Vec<u8> = k.slots.iter().filter(|s| s.gate && s.half == half).map(|s| s.key).collect();
    v.sort();
    v
}
fn halves(k: &Keys) -> [Vec<u8>; 2] {
    [of(k, 0), of(k, 1)]
}
/// How many voices were struck since this was last asked.
fn struck(k: &mut Keys) -> usize {
    k.slots.iter_mut().map(|s| std::mem::take(&mut s.struck) as usize).sum()
}

#[test]
fn eight_voices_and_the_ninth_takes_the_oldest() {
    let mut k = playing(&WHOLE, &[40, 41, 42, 43, 44, 45, 46, 47]);
    assert_eq!(of(&k, LOWER), [40, 41, 42, 43, 44, 45, 46, 47]);
    k.on(48, 1.0, &WHOLE);
    assert_eq!(of(&k, LOWER), [41, 42, 43, 44, 45, 46, 47, 48]);
    k.off(44, &WHOLE);
    assert_eq!(of(&k, LOWER), [41, 42, 43, 45, 46, 47, 48]);
}

#[test]
fn poly_1_goes_round_and_poly_2_starts_at_the_first() {
    for (how, voice) in [(How::Poly1, 1), (How::Poly2, 0)] {
        let b = Buttons { how: [how; 2], ..WHOLE };
        let mut k = playing(&b, &[60]);
        k.off(60, &b);
        k.on(62, 1.0, &b);
        assert!(k.slots[voice].gate, "{how:?}");
    }
}

#[test]
fn solo_plays_the_newest_key_and_goes_back_without_a_new_start() {
    let b = Buttons { how: [How::Solo; 2], ..WHOLE };
    let mut k = playing(&b, &[60, 64]);
    assert_eq!((of(&k, LOWER), struck(&mut k)), (vec![64], 1));
    k.off(64, &b);
    assert_eq!((of(&k, LOWER), struck(&mut k)), (vec![60], 0));
    k.on(67, 1.0, &b);
    assert_eq!((of(&k, LOWER), struck(&mut k)), (vec![67], 1));
    // a key underneath
    k.off(60, &b);
    k.off(67, &b);
    assert!(of(&k, LOWER).is_empty());
}

#[test]
fn unison_shares_all_voices_out() {
    let b = Buttons { how: [How::Unison; 2], ..WHOLE };
    let mut k = playing(&b, &[60]);
    assert_eq!(of(&k, LOWER), [60; 8]);
    k.on(64, 1.0, &b);
    assert_eq!(of(&k, LOWER), [60, 60, 60, 60, 64, 64, 64, 64]);
    // four voices for a half
    let b = Buttons { how: [How::Unison, How::Poly1], ..SPLIT };
    assert_eq!(halves(&playing(&b, &[48, 60, 64])), [vec![48; 4], vec![60, 64]]);
}

#[test]
fn a_split_and_dual_give_each_half_four_voices() {
    let mut k = playing(&SPLIT, &[40, 45, 59, 60, 64]);
    assert_eq!(halves(&k), [vec![40, 45, 59], vec![60, 64]]);
    assert!(k.slots.iter().enumerate().all(|(i, s)| !s.gate || s.half == i / 4 && !s.alone));
    [47, 50].iter().for_each(|n| k.on(*n, 1.0, &SPLIT));
    assert_eq!(halves(&k), [vec![45, 47, 50, 59], vec![60, 64]]);
    let mut k = playing(&DUAL, &[40, 60, 64, 67, 72]);
    assert_eq!(halves(&k), [vec![60, 64, 67, 72], vec![60, 64, 67, 72]]);
    k.off(60, &DUAL);
    assert_eq!(halves(&k), [vec![64, 67, 72], vec![64, 67, 72]]);
}

#[test]
fn hold_is_each_halfs_own_and_the_pedal_is_for_both() {
    let b = Buttons { hold: [true, false], ..SPLIT };
    let mut k = playing(&b, &[48, 72]);
    [48, 72].iter().for_each(|n| k.off(*n, &b));
    assert_eq!(halves(&k), [vec![48], vec![]]);
    k.settle(&SPLIT);
    assert_eq!(k.sounding(), 0);
    let mut k = playing(&SPLIT, &[48, 72]);
    k.pedal(true, &SPLIT);
    [48, 72].iter().for_each(|n| k.off(*n, &SPLIT));
    assert_eq!(halves(&k), [vec![48], vec![72]]);
    k.pedal(false, &SPLIT);
    assert_eq!(k.sounding(), 0);
}

#[test]
fn a_change_of_mode_keeps_the_keys_that_are_down() {
    let mut k = playing(&WHOLE, &[48, 55, 64, 67]);
    let other = Buttons { play: Play::Whole(UPPER), ..WHOLE };
    let unison = Buttons { how: [How::Unison; 2], ..WHOLE };
    for (b, want) in [
        (SPLIT, [vec![48, 55], vec![64, 67]]), (DUAL, [vec![48, 55, 64, 67], vec![48, 55, 64, 67]]), (other, [vec![], vec![48, 55, 64, 67]]),
        (WHOLE, [vec![48, 55, 64, 67], vec![]]), (unison, [vec![48, 48, 55, 55, 64, 64, 67, 67], vec![]]), (WHOLE, [vec![48, 55, 64, 67], vec![]]),
    ] {
        k.settle(&b);
        assert_eq!(halves(&k), want, "{b:?}");
        struck(&mut k);
        k.settle(&b);
        assert_eq!(struck(&mut k), 0);
    }
    [48, 55, 64, 67].iter().for_each(|n| k.off(*n, &WHOLE));
    assert_eq!(k.sounding(), 0);
    // what the pedal holds goes over too, and ends with it
    let mut k = playing(&WHOLE, &[48, 64]);
    k.pedal(true, &WHOLE);
    [48, 64].iter().for_each(|n| k.off(*n, &WHOLE));
    k.settle(&SPLIT);
    assert_eq!(halves(&k), [vec![48], vec![64]]);
    k.pedal(false, &SPLIT);
    assert_eq!(k.sounding(), 0);
}

#[test]
fn the_split_point_moves_past_a_key_and_the_others_go_on() {
    let mut k = playing(&SPLIT, &[48, 57, 64]);
    struck(&mut k);
    let b = Buttons { play: Play::Split(55), ..SPLIT };
    k.settle(&b);
    assert_eq!((halves(&k), struck(&mut k)), ([vec![48], vec![57, 64]], 1));
    k.off(57, &b);
    assert_eq!(halves(&k), [vec![48], vec![64]]);
    // a solo half plays its keys anew
    let b = Buttons { how: [How::Solo, How::Poly1], ..SPLIT };
    let mut k = playing(&b, &[48, 57, 64]);
    let b = Buttons { play: Play::Split(55), ..b };
    k.settle(&b);
    assert_eq!(halves(&k), [vec![48], vec![57, 64]]);
    [48, 57, 64].iter().for_each(|n| k.off(*n, &b));
    assert_eq!(k.sounding(), 0);
}

/// The next notes of an arpeggio at ten steps a note.
fn arpeggio(k: &mut Keys, n: usize) -> Vec<u8> {
    let mut all = vec![];
    for _ in 0..10 * n {
        k.tick(0.1001, 48000.0);
        if struck(k) > 0 { all.push(k.slots.iter().find(|s| s.gate && s.half == LOWER).map_or(0, |s| s.key)) }
    }
    all
}

#[test]
fn the_arpeggio_plays_the_lower_half_of_a_split() {
    let b = Buttons { arp: Some(Climb::Up), octaves: 2, ..SPLIT };
    let mut k = playing(&b, &[48, 52, 64, 67]);
    assert_eq!(halves(&k), [vec![48], vec![64, 67]]);
    struck(&mut k);
    assert_eq!(arpeggio(&mut k, 5), [52, 60, 64, 48, 52]);
    assert_eq!(of(&k, UPPER), [64, 67]);
    // both halves of a dual, together
    let b = Buttons { play: Play::Dual, ..b };
    let mut k = playing(&b, &[48, 52]);
    struck(&mut k);
    arpeggio(&mut k, 1);
    assert_eq!(halves(&k), [vec![52], vec![52]]);
    [48, 52].iter().for_each(|n| k.off(*n, &b));
    assert_eq!(k.sounding(), 0);
}

#[test]
fn an_arpeggio_starts_over_held_keys_goes_on_with_hold_and_gives_them_back() {
    let b = Buttons { arp: Some(Climb::Up), ..WHOLE };
    let mut k = playing(&WHOLE, &[48, 52, 55]);
    k.settle(&b);
    assert_eq!(of(&k, LOWER), [48]);
    let held = Buttons { hold: [true; 2], ..b };
    k.settle(&held);
    [48, 52, 55].iter().for_each(|n| k.off(*n, &held));
    struck(&mut k);
    assert_eq!(arpeggio(&mut k, 3), [52, 55, 48]);
    // the chord sounds as a chord when the arpeggio is switched off, and ends when HOLD is
    let chord = Buttons { arp: None, ..held };
    k.settle(&chord);
    assert_eq!(of(&k, LOWER), [48, 52, 55]);
    k.settle(&WHOLE);
    assert_eq!(k.sounding(), 0);
    // and off while HOLD is let go
    let mut k = playing(&held, &[48, 52]);
    [48, 52].iter().for_each(|n| k.off(*n, &held));
    k.settle(&b);
    assert_eq!(k.sounding(), 0);
}

#[test]
fn nothing_is_left_behind_whatever_is_pressed() {
    let mut noise = synth_dsp::Noise::new(77);
    let mut pick = move |n: usize| ((0.5 + 0.5 * noise.next()) * n as f32) as usize % n;
    for _ in 0..300 {
        let mut k = Keys::new();
        let mut b = WHOLE;
        let mut down = vec![];
        for _ in 0..60 {
            match pick(9) {
                0..=2 => {
                    let n = 40 + pick(40) as u8;
                    if !down.contains(&n) { k.on(n, 1.0, &b); down.push(n) }
                }
                3 | 4 => if !down.is_empty() { let n = down.remove(pick(down.len())); k.off(n, &b) },
                5 => b.play = [Play::Whole(0), Play::Whole(1), Play::Split(50), Play::Split(66), Play::Dual][pick(5)],
                6 => b.how[pick(2)] = [How::Solo, How::Unison, How::Poly1, How::Poly2][pick(4)],
                7 => match pick(3) { 0 => k.pedal(pick(2) == 0, &b), n => b.hold[n - 1] = pick(2) == 0 },
                _ => (b.arp, b.octaves) = ([None, Some(Climb::Up), Some(Climb::Random), Some(Climb::UpDown)][pick(4)], 1 + pick(4)),
            }
            k.settle(&b);
            for _ in 0..20 { k.tick(0.09, 48000.0) }
            // a key that is down sounds unless its half has no voice left for it, so something does
            assert!(down.is_empty() || k.sounding() != 0, "{b:?} {down:?}");
            for s in &k.slots { assert!(!s.gate || b.play.keys(s.half) != 0, "{b:?}") }
        }
        k.pedal(false, &b);
        b.hold = [false; 2];
        k.settle(&b);
        down.iter().for_each(|n| k.off(*n, &b));
        assert_eq!(k.sounding(), 0, "{b:?} {down:?}");
    }
}

#[test]
fn outside_a_split_either_hold_button_holds_all() {
    for play in [Play::Whole(LOWER), Play::Whole(UPPER), Play::Dual] {
        for hold in [[true, false], [false, true]] {
            let b = Buttons { play, hold, ..WHOLE };
            let mut k = playing(&b, &[48, 72]);
            let sounded = halves(&k);
            [48, 72].iter().for_each(|n| k.off(*n, &b));
            assert_eq!(halves(&k), sounded, "{b:?}");
            k.settle(&Buttons { hold: [false; 2], ..b });
            assert_eq!(k.sounding(), 0);
        }
    }
    // in a split the upper half has its own again
    let b = Buttons { hold: [true, false], ..WHOLE };
    let mut k = playing(&b, &[48, 72]);
    [48, 72].iter().for_each(|n| k.off(*n, &b));
    k.settle(&Buttons { play: Play::Split(60), ..b });
    assert_eq!(halves(&k), [vec![48], vec![]]);
}

#[test]
fn a_change_of_mode_keeps_the_order_of_the_keys() {
    let solo = Buttons { how: [How::Solo; 2], ..WHOLE };
    let mut k = playing(&WHOLE, &[64, 48]);
    k.settle(&solo);
    assert_eq!(of(&k, LOWER), [48]);
    k.off(48, &solo);
    assert_eq!(of(&k, LOWER), [64]);
    let mut k = playing(&WHOLE, &[55, 48, 52]);
    k.settle(&Buttons { arp: Some(Climb::Up), ..WHOLE });
    assert_eq!(of(&k, LOWER), [55]);
    struck(&mut k);
    assert_eq!(arpeggio(&mut k, 3), [48, 52, 55]);
}

#[test]
fn a_key_that_lost_its_voice_gets_one_that_a_split_frees() {
    let mut k = playing(&DUAL, &[74, 40, 44, 47, 52]);
    assert_eq!(of(&k, UPPER), [40, 44, 47, 52]);
    let b = Buttons { play: Play::Split(66), ..DUAL };
    k.settle(&b);
    assert_eq!(halves(&k), [vec![40, 44, 47, 52], vec![74]]);
    [74, 40, 44, 47, 52].iter().for_each(|n| k.off(*n, &b));
    assert_eq!(k.sounding(), 0);
    // but none is taken from the keys that sound
    let mut k = playing(&SPLIT, &[60, 64, 67, 71, 74, 48]);
    struck(&mut k);
    k.settle(&Buttons { play: Play::Split(48), ..SPLIT });
    assert_eq!(halves(&k), [vec![], vec![48, 67, 71, 74]]);
    assert_eq!(struck(&mut k), 1);
}

#[test]
fn each_note_of_an_arpeggio_is_as_loud_as_its_key() {
    let b = Buttons { arp: Some(Climb::Up), octaves: 2, ..WHOLE };
    let mut k = Keys::new();
    k.on(48, 1.0, &b);
    k.on(55, 0.1, &b);
    let mut got = vec![];
    for _ in 0..50 {
        k.tick(0.1001, 48000.0);
        if struck(&mut k) > 0 { got.push(k.slots.iter().find(|s| s.gate).map(|s| (s.key, s.velocity)).unwrap()) }
    }
    assert_eq!(got[1..5], [(55, 0.1), (60, 1.0), (67, 0.1), (48, 1.0)]);
}

#[test]
fn at_ext_the_arpeggio_goes_by_the_song() {
    let own = Buttons { arp: Some(Climb::Up), ext_step: 0.25, ..WHOLE };
    for (ext, step, some) in [(true, 0.0, true), (false, 0.0, false), (true, 1e-3, true)] {
        let mut k = playing(&Buttons { ext, ..own }, &[48, 52]);
        struck(&mut k);
        k.follow(&Transport { tempo: 120.0, beat: None });
        // two seconds at 120 beats a minute, four notes a beat
        let n: usize = (0..96_100).map(|_| { k.tick(step, 48000.0); struck(&mut k) }).sum();
        assert_eq!(n, if some { 16 } else { 0 }, "{ext} {step}");
    }
}
