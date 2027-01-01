# Echo-R77

A tape echo: what you play goes onto a moving loop of tape, and three heads behind each other play it back. It also has a chorus and a spring reverb. It is based on the Roland RE-301 Chorus Echo of 1977.

![Echo-R77's panel: a black box with a VU meter, a window on the tape with its heads and their times in milliseconds, and below them a grey plate with knobs for input, chorus, echo, reverb and tone](../../demo/echor77.png)

[demo/echor77-settings.m4a](../../demo/echor77-settings.m4a) has a plucked string as it is, with one repeat after 317 ms, with about six repeats 288 ms apart, and with all three heads; then three chords as they are, with the chorus, and with chorus, echo and spring together.
[demo/echor77-runaway.m4a](../../demo/echor77-runaway.m4a) is the string's echo as it runs away by itself: REPEAT TIME goes up and down meanwhile, and at the end INTENSITY lets it die.
Not tried in Logic yet.

## Controls

- **INPUT LEVEL:** how hard the tape is driven. Aim for 0 on the meter in the loud parts. Above it the red lamp lights and the tape bends the sound, more with each repeat.
- **DIRECT:** your own sound beside the echo. Turn it off on a send.

**ECHO:**

- **MODE:** which heads play. 1, 2 and 3 are single heads; 4 is heads 1 and 2, 5 is 2 and 3, 6 is all three. The window shows when each one plays.
- **REPEAT TIME:** the delay of head 3, 210 to 720 ms. Head 2 always plays after 3/8 of that and head 1 after 3/16. Type a number for an exact time. While you turn the knob the motor needs 2 to 4 seconds to get there, and the echoes bend in pitch.
- **SYNC:** sets the time from the song's tempo instead. The note is for the last head that plays. A note too long or too short for the tape is halved or doubled until it fits.
- **VOLUME:** how loud the echoes are. It doesn't change how many there are.
- **INTENSITY:** how much of each echo is recorded again. From some point between 34 and 65 %, sooner with two or three heads and round 500 ms, the echo no longer dies but grows by itself, up to what the tape can hold. Turn it down to stop it. **It gets loud:** with MODE at 6 and VOLUME full its peaks reach 4 dB above full scale, so turn VOLUME down first.
- **SINGLE DELAY:** one repeat only, whatever INTENSITY says.
- **SOUND ON SOUND:** a fourth head plays the tape once more just before it is erased. So what you played comes back once, after a whole round of the loop: 10 to 34 seconds later.
- **WEAR:** 0 is a new tape on a machine in good order. Its pitch still wavers, by up to 6.5 cents, mostly because the original's motor is made to sway a little. Up, the pitch wavers more, the tape hisses, and the splice makes a dropout once in each round.
- **ECHO** turns the heads off.

**The rest:**

- **CHORUS and its INTENSITY:** the original's knob sets how fast the chorus moves, from once in half a minute to nearly once a second. With the chorus and SINGLE DELAY on, the tape's speed sways too.
- **REVERB VOLUME:** a spring, fed by your sound by way of the chorus, and by the echoes as loud as VOLUME has them.
- **BASS and TREBLE** change the echoes, the chorus and the reverb, not the direct sound.
- **OUTPUTS:** A+B is the same on both sides. A / B gives the original's two sockets: the direct sound and the reverb on the left, the echo on the right, and the chorus on both but turned over on one, so it is wide.

## Settings to start from

| For | MODE | REPEAT TIME | INTENSITY | SINGLE DELAY | VOLUME |
|---|---|---|---|---|---|
| One repeat after 0.317 s and nothing more | 3 | 317 ms | any | on | 50 % |
| About six repeats, 0.288 s apart, of a sound round 600 Hz | 3 | 288 ms | 45 %; less for a bright sound, which goes on for about 12 | off | 50 % |
| A rhythm from three heads | 6 | 480 ms | 30 % | off | 50 % |
| A short slap | 2 | 320 ms, which is 120 ms at head 2 | any | on | 40 % |
| An echo that runs away | 3 | 300 ms | 75 %, then down | off | 45 % |

## Things to know

- **It is one machine with one input, so left and right are added together.** To keep a stereo track wide, put Echo-R77 on a send with DIRECT off. What is opposite on left and right cancels out: of such a sound nothing is left, not even the direct sound.
- **The same song gives the same sound each time.** The tape's wavering starts from the same place whenever playback starts.
- **A short time sounds brighter than a long one,** as the tape runs faster.
- **Repeats don't simply get darker.** Bass dies first. At 210 ms the highest tones last longest, at 500 ms those round 2 kHz, which at INTENSITY 45 % hardly die.
- It takes 5 to 8 % of one core of an M5 Pro, 11 to 18 at a sample rate of 192 kHz, and next to nothing a few seconds after the last sound has died. With WEAR up, or INTENSITY so high that an echo may have no end, it never rests.

## What differs from the original

The amplifiers are calculated from the parts in Roland's service notes. The heads' losses are fitted to a measurement of an RE-201, the model before it with the same heads. No recording of a real RE-301 with its dry sound was found, so it hasn't been compared with one.

- The times in ms, SYNC, LEVEL in dB, WEAR and the OUTPUTS switch are ours.
- How much a well-kept original wavers and when its tape overloads isn't in the notes: we assumed common values.
- It doesn't hiss or hum unless you turn WEAR up, and then only the tape does.

[Where each value is from, and how well it fits](../../notes/echo-r77.md).
