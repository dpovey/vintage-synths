# Can the pedalboard's guard cut a howl through a limiter sooner?

For whoever decides about the guard in [Vintage Pedalboard](../pedalboard/README.md), or changes it. How it works today is in [pedalboard.md](pedalboard.md), under "Against howling". Nothing in the program has changed.

## Advice

**Change three numbers in the guard, for every board:** dips of 12 dB instead of 5, a silence every second time instead of every third, and half the patience while it believes a player. A howl is then loud for about half as long with a limiter outside or through Comp-Fa59, and for a third less through Comp-Te62.
It costs a player 24 short silences an hour instead of 12. In 12 hours of made-up and recorded playing it never turned anybody off.

- **If more silences aren't wanted,** take the 12 dB alone. It costs none, and brings most of the gain for Comp-Fa59.
- **Not only where the board holds a limiter.** The guard can't see one outside, where a howl lasts longest but for Comp-Fa59, and other pedals gain too.
- **Comp-Fa59 stays off the board for now.** With any of the changes two of its 18 loops were still on after 40 s.

**Before it is built in:** somebody has to hear a 12 dB dip while playing. The guard's own tests expect 5 dB and a silence every third time, and need the new numbers.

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
| dips twice as long | 10.1, 25.0, 3 on | 3.3, 7.4 | 0.9, 2.3 | 4.6, 13.1 | 1.7, 6.0 |
| a silence every second time | 8.7, 18.9, 2 on | 3.0, 6.2 | 0.9, 2.2 | 3.3, 9.8 | 2.2, 6.7 |
| a silence at once, no dips | 6.7, 11.4, 2 on | 3.1, 6.2 | 0.9, 2.2 | 2.3, 6.6 | 2.0, 6.7 |
| "died down" from 15 dB | 10.0, 23.2, 5 on | 3.2, 7.0 | 0.9, 2.4 | 4.6, 12.7 | 2.3, 8.4 |
| "it followed" taken more easily | 10.3, 23.2, 5 on | 3.1, 6.5 | 0.9, 2.3 | 4.7, 12.7 | 2.2, 6.8 |
| half the patience with a believed player | 9.1, 20.6, 3 on | 2.0, 4.0 | 0.7, 1.4 | 3.6, 11.6 | 1.7, 8.2 |
| belief ends when it gets 6 dB louder | 11.8, 23.2, 5 on | 2.2, 4.0 | 0.6, 1.4 | 5.0, 14.6 | 1.2, 4.8 |
| suspicious if loud a quarter of the time | 10.8, 20.3, 4 on | 3.1, 6.8 | 0.9, 2.3 | 5.0, 14.6 | 2.3, 8.4 |
| 12 dB, every second time | 6.9, 12.1, 2 on | 3.1, 6.2 | 0.9, 2.2 | 2.8, 8.8 | 2.1, 6.7 |
| **12 dB, every second time, half the patience** | 5.7, 12.1, 2 on | 2.2, 4.2 | 0.7, 1.3 | 2.2, 7.6 | 1.7, 6.6 |
| the same, and loud a quarter of the time | 4.9, 8.1, 2 on | 2.1, 4.2 | 0.7, 1.3 | 2.2, 7.6 | 1.7, 6.6 |
| silence at once, half the patience, a quarter | 4.7, 8.1, 2 on | 2.0, 4.6 | 0.7, 1.5 | 1.9, 5.8 | 1.6, 6.7 |

Four more mixtures are left out: one cut other boards sooner, for 45 silences an hour, and the rest gave nothing more.

**The pedalboard's own test** has Comp-Fa59 in one loop of this kind and allows 10 s. As the guard is, that takes 14.3 s, and 9.1 after a held note. With the advice it takes 4.4 and 2.7, and the test would pass. It doesn't try the two loops that stay on.

**Those two** come back four times as strong after 200 samples. They had been loud for 8 s of the 40, and would go on.

**Listening to what goes into the limiter** gains nothing on the board: the guard already hears the input before the first pedal. What goes into a limiter outside is our own output, which it also knows.

## What it costs a player

Twelve hours, heard by every variant alike: two each with no pedal, Comp-Te62, Comp-Ad72, Comp-Ur70, Comp-Fa59, and Fuzz-Eh70 into Comp-Te62. Ten ways of playing: long notes and a magnetic bow, each with and without rests; feedback and phrases with rests; swells; chords; and the two recorded guitars of this repository.

| Guard | Turned off | Questions with dips, an hour | Silences, an hour | Silent, seconds an hour | Longest silence |
|---|---|---|---|---|---|
| as it is | never | 30 | 12 | 2.0 | 1.1 s |
| dips of 12 dB | never | 30 | 12 | 2.0 | 1.1 s |
| dips twice as long | never | 29 | 12 | 1.9 | 1.1 s |
| a silence every second time | never | 23 | 19 | 3.2 | 1.0 s |
| a silence at once | never | 0 | 42 | 6.6 | 1.2 s |
| half the patience | never | 37 | 15 | 2.4 | 1.1 s |
| belief ends when 6 dB louder | never | 55 | 24 | 3.9 | 1.8 s |
| suspicious if loud a quarter of the time | never | 36 | 15 | 3.0 | 1.6 s |
| 12 dB, every second time | never | 23 | 19 | 3.2 | 1.0 s |
| **12 dB, every second time, half the patience** | never | 28 | 24 | 4.0 | 1.3 s |
| the same, and loud a quarter of the time | never | 33 | 28 | 4.9 | 1.0 s |
| silence at once, half the patience, a quarter | never | 0 | 61 | 11.4 | 4.0 s |

"Died down" from 15 dB and "it followed" taken more easily cost the same as the guard as it is.

- **Long sustain pays most.** A magnetic bow gets 62 silences an hour with the advice and 29 now, long notes 18 and 9. Steady chords and the recorded lead get none either way.
- **Most silences last 0.14 s.** They grow when the player mutes the strings just then.
- **Never in 12 hours** still allows one in four hours or so (95 %), and one in less than an hour with any single pedal. F-1906 found none in 459 minutes either, for the guard as it is.

## Limits

- Loops in a made-up device: no real room, mixer or loudspeaker, and nobody playing while it howls. The cases under "What doesn't hold" in [pedalboard.md](pedalboard.md) were not tried again.
- Each pedal at its usual setting. Comp-Fa59 was put on the board only for the trials.
- How a deeper dip sounds is not judged here.

**To repeat it:** the branch `guard-limiters-trial` has the variants, the loops, the players and the script that makes these tables, in `pedalboard/trials/`.
