# Can the pedalboard's guard cut a howl through a limiter sooner?

For whoever decides about the guard in [Vintage Pedalboard](../pedalboard/README.md), or changes it. How it works today is in [pedalboard.md](pedalboard.md), under "Against howling". Nothing in the program has changed.

## Advice

**Change four things in the guard, for every board:** dips of 12 dB instead of 5, one dip a question instead of up to three, a silence every second time instead of every third, and half the patience while it believes a player. A howl is then loud for about half as long with a limiter outside or through Comp-Fa59, and for a third less through Comp-Te62.
It costs a player about twice as many short silences:

| Playing | Silences an hour now | With the advice |
|---|---|---|
| mixed, with rests, chords and phrases: mean of six boards | 12 | 24 |
| the same with no pedal | 24 | 44 |
| the same through Comp-Te62 | 18 | 36 |
| loud and without a rest: mean of six other boards | 32 | 53 |
| of that, tremolo on a held note, which pays most | 41 | 87 |

Who plays without rests pays most, and so does everybody in the first two minutes after the guard starts. It never turned anybody off, in 9.6 hours of mixed playing and 15 of the loud kind.

- **12 dB needs the one dip.** At 5 dB nearly every question is settled by its first dip. At 12 dB some need a second or, nearly always, a third as well, all within 1.5 s: 24 of 345 questions, and all five in the recorded chords. One dip alone gives up nothing but some of the gain with Comp-Fa59.
- **If more silences aren't wanted,** take 12 dB with one dip and leave the rest. With mixed playing the guard then asks and falls silent as often as now, only deeper; with loud playing without rests it falls silent 38 times an hour instead of 32. A howl with a limiter outside is loud for 3.9 s instead of 5.0.
- **Not only where the board holds a limiter.** The guard can't see one outside, where a howl lasts longest but for Comp-Fa59, and other pedals gain too.
- **Comp-Fa59 stays off the board for now.** With any of the changes at least one of its loops, always the same, was still on after 40 s, both with and without a held note before it. The tables count that as two of 18.

**Before it is built in:** somebody has to hear a 12 dB dip while playing. Four of the guard's 16 tests expect today's numbers or more than one dip, and need the new ones.

## Why it takes long

Followed look by look, in steps of 20 ms (F-2062):

| Where the limiter is | What happens |
|---|---|
| outside, on the way back, as in a mixer | It evens out a dip of 5 dB, so the guard believes that somebody plays. Only the silence every third time finds the howl. |
| Comp-Fa59 on the board, a loop that only just keeps itself going | The dip makes it fall by 20 dB. That is too much to count as "it followed", and too little for "it died down", which begins at 25. |
| Comp-Fa59 on the board, other loops | The limiter lets go so slowly that the howl swells and dies away, every 10 s in one loop. None of the guard's signs lasts long enough to start a question. |
| Comp-Te62 on the board, after a held note | The guard still believes the player of that note, and waits for 6 s. |
| Comp-Ad72 or Comp-Ur70 on the board | No delay: 2.3 s of loud sound at most. |

A limiter on the board doesn't hide a dip by itself, because the guard dips after the last pedal and compares the input with what it has sent.

## What was tried

The same 140 loops for each variant, at 48 kHz, with noise at −70 dB as the only guitar. "Loud" is over half of what the volume allows. Each cell has the seconds of loud sound, on average and at most, and how many loops were still on after 40 s.

| Guard | Comp-Fa59 (18) | Comp-Te62 (18) | Comp-Ad72, Comp-Ur70 (36) | limiter outside (40) | other boards (28) |
|---|---|---|---|---|---|
| as it is | 11.9, 23.2, **5 on** | 3.1, 6.5 | 0.9, 2.3 | 5.0, 14.6 | 2.3, 8.4 |
| dips of 12 dB | 7.1, 14.2, 2 on | 3.2, 6.5 | 0.9, 2.3 | 3.9, 13.7 | 2.2, 6.6 |
| dips of 12 dB, one a question | 8.6, 23.5, 3 on | 3.2, 6.5 | 0.9, 2.3 | 3.9, 12.7 | 2.2, 6.6 |
| dips twice as long | 10.1, 25.0, 3 on | 3.3, 7.4 | 0.9, 2.3 | 4.6, 13.1 | 1.7, 6.0 |
| a silence every second time | 8.7, 18.9, 2 on | 3.0, 6.2 | 0.9, 2.2 | 3.3, 9.8 | 2.2, 6.7 |
| a silence at once, no dips | 6.7, 11.4, 2 on | 3.1, 6.2 | 0.9, 2.2 | 2.3, 6.6 | 2.0, 6.7 |
| "died down" from 15 dB | 10.0, 23.2, 5 on | 3.2, 7.0 | 0.9, 2.4 | 4.6, 12.7 | 2.3, 8.4 |
| "it followed" taken more easily | 10.3, 23.2, 5 on | 3.1, 6.5 | 0.9, 2.3 | 4.7, 12.7 | 2.2, 6.8 |
| half the patience with a believed player | 9.1, 20.6, 3 on | 2.0, 4.0 | 0.7, 1.4 | 3.6, 11.6 | 1.7, 8.2 |
| belief ends when it gets 6 dB louder | 11.8, 23.2, 5 on | 2.2, 4.0 | 0.6, 1.4 | 5.0, 14.6 | 1.2, 4.8 |
| suspicious if loud a quarter of the time | 10.8, 20.3, 4 on | 3.1, 6.8 | 0.9, 2.3 | 5.0, 14.6 | 2.3, 8.4 |
| 12 dB, every second time | 6.9, 12.1, 2 on | 3.1, 6.2 | 0.9, 2.2 | 2.8, 8.8 | 2.1, 6.7 |
| 12 dB, every second time, half the patience | 5.7, 12.1, 2 on | 2.2, 4.2 | 0.7, 1.3 | 2.2, 7.6 | 1.7, 6.6 |
| **the same, with one dip a question** | 6.1, 15.4, 2 on | 2.2, 4.2 | 0.7, 1.3 | 2.2, 6.6 | 1.7, 6.6 |
| 12 dB, every second time, half the patience, a quarter | 4.9, 8.1, 2 on | 2.1, 4.2 | 0.7, 1.3 | 2.2, 7.6 | 1.7, 6.6 |
| silence at once, half the patience, a quarter | 4.7, 8.1, 2 on | 2.0, 4.6 | 0.7, 1.5 | 1.9, 5.8 | 1.6, 6.7 |

Four more mixtures are left out: one cut other boards sooner, for 45 silences an hour, and the rest gave nothing more.

**The pedalboard's own test** has Comp-Fa59 in one loop of this kind and allows 10 s. As the guard is, that takes 14.3 s, and 9.1 after a held note. With the advice, or with 12 dB, every second time and half the patience, it takes 4.4 and 2.7, and the test would pass. It doesn't try the loop that stays on.

**That loop** comes back four times as strong after 200 samples. It is in the table twice, with and without a held note before it. It had been loud for 8 s of the 40, and would go on.

**Listening to what goes into the limiter** gains nothing on the board: the guard already hears the input before the first pedal. What goes into a limiter outside is our own output, which it also knows.

## What it costs a player

Every variant heard the same playing. Ten ways of it: long notes and a magnetic bow, each with and without rests; feedback and phrases with rests; swells; steady chords; and the two recorded guitars of this repository, 8 s each, over and over. Six boards: no pedal, Comp-Te62, Comp-Ad72, Comp-Ur70, Comp-Fa59, and Fuzz-Eh70 into Comp-Te62.

Each of the 60 pairs ran for three times 4 minutes, 12 hours in all. The steady chords and the recordings were the same all three times, so 9.6 hours of it differ. The figures an hour give each way of playing the same weight. Harder playing comes [further down](#loud-playing-without-rests).

| Guard | Turned off | Questions with dips, an hour | Silences, an hour | Silent, seconds an hour | Longest silence |
|---|---|---|---|---|---|
| as it is | never | 30 | 12 | 2.0 | 1.1 s |
| dips of 12 dB | never | 30 | 12 | 2.0 | 1.1 s |
| dips of 12 dB, one a question | never | 30 | 12 | 2.1 | 1.1 s |
| dips twice as long | never | 29 | 12 | 1.9 | 1.1 s |
| a silence every second time | never | 23 | 19 | 3.2 | 1.0 s |
| a silence at once | never | 0 | 42 | 6.6 | 1.2 s |
| half the patience | never | 37 | 15 | 2.4 | 1.1 s |
| belief ends when 6 dB louder | never | 55 | 24 | 3.9 | 1.8 s |
| suspicious if loud a quarter of the time | never | 36 | 15 | 3.0 | 1.6 s |
| 12 dB, every second time | never | 23 | 19 | 3.2 | 1.0 s |
| 12 dB, every second time, half the patience | never | 28 | 24 | 4.0 | 1.3 s |
| **the same, with one dip a question** | never | 28 | 24 | 4.0 | 1.3 s |
| 12 dB, every second time, half the patience, a quarter | never | 33 | 28 | 4.9 | 1.0 s |
| silence at once, half the patience, a quarter | never | 0 | 61 | 11.4 | 4.0 s |

"Died down" from 15 dB and "it followed" taken more easily cost the same as the guard as it is.

### Dips in a question

A question whose first dip leaves it in doubt goes on with a second and a third. So one question can be heard three times. Each line has the questions that took more than one dip, of all questions, without the repeats:

| Guard | recorded chords | phrases with rests | all other playing | Dips, an hour |
|---|---|---|---|---|
| as it is, 5 dB | 0 of 5 | 0 of 4 | 2 of 335 | 30 |
| dips of 12 dB | 5 of 5 | 2 of 4 | 17 of 336 | 35 |
| 12 dB, every second time, half the patience | 4 of 5 | 1 of 3 | 12 of 323 | 33 |
| the same, with one dip a question | none | none | none | 28 |

Real chords come off worst, but five questions on one recording of 8 s are a small sample: they show that it happens, not how often. The steady chords and the recorded lead were never asked with these boards. Where a player's level moves, a deeper dip more often leaves the guard in doubt; with one dip it then believes the player, and the silence that follows every second time has to find a howl.

### Silences

- **Long sustain pays most.** A magnetic bow gets 62 silences an hour with the advice and 29 now, long notes 18 and 9. Steady chords and the recorded lead get none either way.
- **Most silences last 0.14 s.** They grow when the player mutes the strings just then.
- **Never in 9.6 hours** still allows one in three hours or so (95 %), and one in about half an hour with any single pedal. It may allow more, for all six boards heard the same 1.6 hours of notes. F-1906 found none in 459 minutes either, for the guard as it is, and the 15 hours below had none.

### Loud playing without rests

F-1906 counted 0.8 silences a minute, about 48 an hour, for the same guard that has 12 in the table above. Both are right. Its playing was chosen to look like a howl, and it ran for 2 to 4 minutes at a time:

- **No rests.** Magnetic bow, tremolo, feedback notes, tapping, slides, swells and palm mutes; some with hum, a second guitar, a pad or drums in the mix. Four of the ten mixed ways have rests, and the steady chords and the recorded lead are never asked.
- **Other boards:** no pedal, Comp-Te62 and Fuzz-Ty75 all the way up, Fuzz-Se73, Echo-Eh78 with long repeats, and Comp-Ad72 into Drive-Ib79.
- **Short runs.** The guard asks most in the first two minutes, so a short run counts high.

Its 90 runs were played again, and 88 had the same number of silences. Then each ran for 10 minutes, 15 hours for each guard:

| Guard | Silences in the 1st minute | in the 2nd | after that, an hour | over the 10 minutes, an hour | Questions, an hour | Silent, seconds an hour |
|---|---|---|---|---|---|---|
| as it is | 1.1 | 0.5 | 28 | 32 | 62 | 5.2 |
| dips of 12 dB, one a question | 1.4 | 0.6 | 33 | 38 | 65 | 6.8 |
| a silence every second time | 1.8 | 0.6 | 38 | 45 | 48 | 7.1 |
| half the patience | 1.4 | 0.3 | 29 | 34 | 66 | 5.5 |
| **the advice, all four** | 2.5 | 0.7 | 42 | 53 | 55 | 9.0 |

- **By board:** with the advice from 15 an hour (Fuzz-Se73, now 10) to 76 (Comp-Te62 all the way up, now 47). No pedal has 45, now 30.
- **By playing:** from 19 (tremolo on chords, now 11) to 87 (tremolo on a held note, now 41). A feedback note into a full input has 71, now 65.
- **Nobody was turned off,** and no silence was longer than 0.7 s.

## Limits

- Loops in a made-up device: no real room, mixer or loudspeaker, and nobody playing while it howls. The cases under "What doesn't hold" in [pedalboard.md](pedalboard.md) were not tried again.
- Each pedal at its usual setting. Comp-Fa59 was put on the board only for the trials.
- How a deeper dip sounds is not judged here.

**To repeat it:** the branch `guard-limiters-trial` has the variants, the loops, the players and the scripts that make these tables, in `pedalboard/trials/`.
