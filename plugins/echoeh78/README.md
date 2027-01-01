# Echo-Eh78

An echo with a warm, dark sound, and a chorus and vibrato that move the echoes' pitch. It is based on the Electro-Harmonix Deluxe Memory Man, model EH-7850, of 1978: the sound goes through models of two delay chips in a row.

![Echo-Eh78's panel: a wide blue steel box with six knobs in a row, a red overload lamp, two small switches and a foot switch](../../demo/echoeh78.png)

[demo/echoeh78-guitar.m4a](../../demo/echoeh78-guitar.m4a) is an electric guitar, 8 seconds each: chords without the echo and with it; then a lead without it and with it, into an overdriven amplifier.
[demo/echoeh78-settings.m4a](../../demo/echoeh78-settings.m4a) has a plucked string as it is, with a few echoes 350 ms apart, with many 120 ms apart, and with the chorus on echoes 480 ms apart; then three chords as they are, with the vibrato alone, and with the chorus on a short echo.
[demo/echoeh78-runaway.m4a](../../demo/echoeh78-runaway.m4a) is the string's echo as it runs away by itself while DELAY goes up and down; at the end FEEDBACK lets it die.
Nobody has compared it by ear with a real one, and it hasn't been tried in Logic yet.

## Controls

- **LEVEL:** how hard the first amplifier and the echo are driven, -13 to +20 dB. It changes the dry sound too. Turn it until OVERLOAD blinks on the loudest notes; at 0 dB that takes peaks between about -15 and -7 dBFS. Further up everything distorts.
- **BLEND:** the dry sound at the left, the echoes at the right. In the middle the first echo is a little louder than the dry sound.
- **FEEDBACK:** how many echoes. From about 90 % they no longer die but grow by themselves, up to what the circuit can hold. Turn it down to stop them.
- **DELAY:** 40 to 520 ms. Type a number for an exact time. The echoes that are still on their way bend in pitch while you turn it.
- **SYNC:** sets the time from the song's tempo instead. A note that is too long or too short is halved or doubled until it fits.
- **DEPTH:** how far the echoes' pitch moves. **CHORUS** is slow, once in 1.4 seconds; **VIBRATO** is quick, 4.3 times a second. CHORUS moves the pitch further the longer the delay is. VIBRATO doesn't: one of its rounds takes 232 ms, so the first echo's pitch moves most with DELAY near 116 or 350 ms and hardly at all near 232 or 464.
- **OUTPUTS:** MIX is the same on both sides. DRY / MIX gives the original's two sockets: the dry sound on the left, and what BLEND has on the right.
- **ON** is the foot switch. Off, you hear the dry sound alone, and still through LEVEL. The echoes go on unheard.

## Settings to start from

| For | DELAY | FEEDBACK | BLEND | DEPTH |
|---|---|---|---|---|
| A few echoes | 350 ms | 65 % | 50 % | 0 |
| A wash of quick ones | 120 ms | 85 % | 45 % | 0 |
| A chorus | 40 to 60 ms | 0 | 50 % | 80 %, CHORUS |
| A vibrato | 40 ms | 0 | 100 % | 80 %, VIBRATO |
| An echo that runs away | 300 ms | 100 %, then down | 35 % | 0 |

## Things to know

- **A runaway is loud:** with BLEND all the way up its peaks reach +4 dBFS. Keep BLEND or your track's fader down. **It needs a sound to start:** in silence it stays silent, even with FEEDBACK at 100 %; any note starts it, and at short delays so does a track's faint noise. A real one starts from its own hiss, which ours doesn't have.
- **It is one machine with one input, so left and right are added together.** To keep a stereo track wide, put it on a send with BLEND at 100 %.
- **Longer delays sound darker,** as the chips then take fewer samples of the sound. At 520 ms nothing above 3.9 kHz gets through cleanly.
- **The first note after a silence** comes back with a harder attack: the chip that keeps the noise down needs a moment to follow, as in the original.

## What differs from the original

The sound goes through the original's circuit, calculated from its parts.

- The times in milliseconds, SYNC and LEVEL in dB are ours. On the original, more DEPTH also shortens the delay a little; here DELAY stays the middle of the swing. So with DEPTH up and DELAY near its top the clock goes slower than the original's can, and those echoes are a little darker.
- It doesn't hiss, and none of the chips' clock is in the sound.
- The circuit drawn is that of 1978 with its clock amplifier (a CD4049), which the maker left out after 15 December of that year. Later issues differ.
- It uses 3 to 4 % of one core of an M5 Pro while something plays, up to 7 % for loud noise, and next to nothing at rest.

[Where each value is from, and how well it fits](../../notes/echo-eh78.md).
