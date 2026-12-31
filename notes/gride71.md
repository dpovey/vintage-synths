# Grid-E71's circuits

For whoever changes Grid-E71's sound. How to play it is in [its manual](../plugins/gride71/README.md), how its pins and loops work in [matrix.md](matrix.md), and where its numbers come from in
[the findings](findings.md#grid-e71-based-on-the-ems-synthi-a).

EMS's drawings for the VCS3 are in [YuSynth's scan](http://yusynth.net/VCS3/EMS-VCS3-schema.pdf). The Synthi A has the same circuits in a case of its own.

| Module | Page of the scan | Here |
|---|---|---|
| Filter: the sound's way | 6 | from its parts |
| Filter: how knob and column set its frequency | 6 | a formula, and C31 |
| Oscillators 1, 2 and 3: the waves | 1, 2, 3 | from their parts |
| Oscillators: how knob and column set their frequency | 1, 2, 3 | a formula |
| Noise | 4 | white noise, and its tone network from its parts |
| Envelope shaper: the sound's way | 5 | from its parts, and the capacitor at its input, which takes out what is below some 5 Hz |
| Envelope shaper: its times | 5 | formulas, checked against its parts |
| Ring modulator | 7 | from its parts |
| Reverberation | 9 | its gains from the parts, the springs a formula |
| Output channels | 10 | from their parts, and the capacitors at their inputs, 4 Hz |

## The oscillators, part by part

Each makes a ramp between the two voltages at which a switch turns over. One transistor folds it: it turns the ramp over until it has no volts left, and from there on its collector goes along with its base.
In oscillators 2 and 3 SHAPE moves that place, and another transistor makes the square of the same voltage. In oscillator 1 a row of diodes rounds the folded ramp to a sine, and SHAPE pushes it off the middle.

Two small capacitors come after the ramp: C62, 1 nF across the sine's diodes, and C66, 330 pF in the amplifier before the fold in oscillators 2 and 3, which is left out. So a test solves the circuits once, for 65 places of SHAPE and every height of the ramp, and the plug-in plays from the table that it writes, `plugins/gride71/src/oscillators_table.rs`. C62 is solved for every sample.
An independent simulation of the whole oscillators in ngspice (`scripts/vcs3_oscillator_circuit.py`) gives the same first three harmonics and steady voltage to 0.05 V at 262 Hz and, for oscillator 3, at 20 Hz ([F-820](findings.md#grid-e71-based-on-the-ems-synthi-a)).

Volts at the level knobs, from that simulation, lowest / highest / mean:

| SHAPE | 1: sine | 2: triangle | 2: square | 3: triangle | 3: square |
|---|---|---|---|---|---|
| 0 | 1.2 / 1.9 / 1.7 | −4.7 / 1.9 / −1.9 | stays down | −4.7 / 2.2 / −1.6 | stays down |
| 2.5 | −0.5 / 1.8 / 1.1 | −3.4 / 3.0 / 0.3 | up for 22 % | −2.9 / 3.0 / 0.5 | up for 27 % |
| 5 | −1.6 / 1.6 / 0.0 | −1.1 / 3.0 / 1.0 | up for 52 % | −1.3 / 3.0 / 1.0 | up for 57 % |
| 7.5 | −1.9 / 0.7 / −1.1 | −3.4 / 3.0 / 0.3 | up for 81 % | −3.7 / 3.0 / 0.1 | up for 88 % |
| 10 | −2.0 / −1.1 / −1.8 | −5.3 / 2.1 / −2.0 | stays up | −5.4 / 1.6 / −2.4 | stays up |

Oscillator 1's saw goes from −2.0 to 3.0 V and both squares from −2.6 to 2.3 V.

- **Most waves have their middle off 0 V,** above or below it depending on SHAPE; the sine only has it there at SHAPE 5. EMS's [service manual](https://medias.audiofanzine.com/files/ems-synthi-aks-service-manual-481665.pdf) says so of oscillators 2 and 3 too. So an oscillator that moves a frequency also shifts it, up or down. The envelope shaper, the channels and the ring modulator have capacitors at their inputs that keep steady voltages out.
- **The triangle rises slowly at SHAPE 0 and falls slowly at 10,** and gets taller towards both. The square is narrow at the left. Within about 1 of either end it is gone.
- **The sine gets quieter towards both ends,** to a quarter of its swing or less, since the diodes hold it.
- **The two outputs of oscillator 1, and of oscillator 2, share a row,** each through a resistor, so each weakens the other. Alone at full level the sine gives 1.8 V peak to peak there, the saw 2.2, the square 2.4 and the triangle 2.0. Oscillator 3's have a row each, and give 4.8 and 4.2 V.
- **High sines are a little softer:** C62 takes 1 dB off the first harmonic at 5 kHz.

**Assumed, because the sheet doesn't say:** current gains of 200; PR17 at 3.5 kΩ, where the sine is purest at SHAPE 5; and that R227, 27 kΩ, has a resistor across it that makes it 18.3 kΩ, where oscillator 2's triangle is even at SHAPE 5. [Hinton](http://www.hinton-instruments.co.uk/ems/essential.html) names R227 among the resistors to pad for that. Without one, the triangle would be even elsewhere on the dial. Oscillator 3 plays as it is drawn, even at SHAPE 4.7; EMS allows half a division.
**Left out:** C66, and the time that the ramp takes to fall, so high notes of oscillators 2 and 3 differ a little from the circuit's. At 5 kHz the triangle's first harmonic is up to 0.4 dB stronger, and at SHAPE 5 its second is 0.03 V for 0.10. The ramp falls at once here. In ngspice that takes 0.5 µs in oscillators 1 and 2, and some 20 µs in oscillator 3.

## The noise

A transistor's junction in breakdown makes it, and three transistors amplify it. Their feedback keeps that flat: in ngspice (`scripts/vcs3_noise_circuit.py`) within 1 dB from 30 Hz to 16 kHz, or 6 dB down there with the trimmer that sets the loudness near its end. So the plug-in starts with white noise, and COLOUR does the rest:
the tone network, three resistors of 2.7 kΩ, two capacitors of 47 nF and the knob, is solved from its parts by `crates/synth-dsp/src/matrix_tone.rs`, within 0.3 dB of ngspice. Desk-E71's noise generators and channels have the same one. Decibels against 1 kHz with COLOUR in the middle:

| COLOUR | 100 Hz | 1 kHz | 3 kHz | 8 kHz | 16 kHz |
|---|---|---|---|---|---|
| 0 | 1.5 | −2.9 | −13.0 | −30.6 | −38.4 |
| 2.5 | 1.0 | −1.2 | −2.8 | −3.3 | −3.4 |
| 5 | 0.1 | 0 | −0.8 | −1.6 | −1.9 |
| 7.5 | −2.1 | 0.1 | 0.1 | −0.9 | −1.2 |
| 10 | −18.9 | −3.1 | −1.2 | −1.0 | −1.0 |

**Assumed, because the sheet doesn't say:** how loud the junction is, so the loudness is the Handbook's 3 V peak to peak, taken as six times the RMS; that the level knob is 10 kΩ, as the Synthi 100's; and that C73, whose value could also be read as 4.7 nF, has 47, as its counterpart C74.

## The filter, part by part

A ladder of diodes with four equal capacitors, an amplifier of five transistors across its top, and part of what that puts out fed back past the response transistor, which RESPONSE shuts. All of it is solved together for every sample by [`Steps`](circuit-solver.md).
Desk-E71's filters 1 to 4 are the same circuit with other values, so both play `crates/synth-dsp/src/matrix_filter.rs`; `Parts` in `plugins/gride71/src/filter.rs` has the VCS3's.

An independent simulation in ngspice (`scripts/vcs3_filter_circuit.py`) gives the same volts to 0.5 % of the peak, and singing the same pitch to 0.2 % up to 1 kHz ([F-693](findings.md#grid-e71-based-on-the-ems-synthi-a)). It rests within 0.4 V of the voltages printed on the sheet, but for Q23's base, which is 0.7 V lower.
From that simulation, with a small sound and the cutoff at 1 kHz:

| RESPONSE | 0 | 1 | 2 | 3 | 4 | 4.5 | 5 | 5.2 | 5.4 | 5.5 | 5.75 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Gain at 50 Hz, dB | 21.0 | 19.8 | 18.3 | 16.5 | 14.1 | 12.5 | 10.4 | 9.4 | 8.3 | 7.7 | sings |
| Gain at the cutoff, dB | 7.9 | 8.1 | 8.5 | 9.2 | 10.5 | 11.7 | 14.1 | 15.8 | 18.6 | 20.9 | sings |

- **RESPONSE does most between 4 and 6.5.** Singing begins between 5.6 and 5.75 and is full by 6.7, at 0.59 V RMS.
- **The filter makes sounds louder,** by 21 dB at RESPONSE 0 and 8 dB just before it sings, so LEVEL belongs lower than before. With 8 V in, it stops at −5.9 and +7.4 V.
- **It doesn't sing quite at its dial:** trimmed at 262 Hz, it is 40 to 60 cents flat from 500 Hz to 5 kHz, and sharp lower down, by more than a semitone at 100 Hz and nearly five at 33 Hz. R288, a megohm from the input pair to earth, gives the ladder about 1.3 µA of its own, a tenth of what a note of 100 Hz asks for and a third at 33 Hz. At 10 kHz the plug-in is some 34 cents sharper than the simulation.
- **Its frequency follows slowly.** C31 sits behind some 900 ohms where knob and column meet, so a voltage gets two thirds of the way in 9 ms, and a tone in that column hardly moves the filter. Its value is faded on the scan and reads like 10 µF, which is what Yves Usson
  [names for this capacitor](https://electro-music.org/forum/topic-24482.html). He has seen a second drawing with it elsewhere and thinks its place a mistake; PIN Electronics describes [a switch that takes it out](https://pinelectronics.com/2012/12/19/slewunslew-filter-mod/). We follow the sheet.
- **A fast sweep from a very low frequency thumps,** as in [Desk-E71](deske71.md#the-low-pass-filters-part-by-part).

**Assumed, because the sheet doesn't say:** the response transistor carries 4.5 mA and shuts at 3 V, the middle of the sheet's "2.5–3.5"; current gains of 200 in the ladder and 400 in the amplifier's first pair; an Early voltage of 100 V; and that a pin's 2.7 kΩ weakens a sound by 2 dB at the filter's input, however many pins there are.
Another response transistor moves the place where singing begins.

## The ring modulator, part by part

A follower for each input, four transistors that A turns from one side to the other, a pair that B moves, and the output transistor, solved for every sample. Desk-E71's is the same circuit with other supplies and resting volts, so both play `crates/synth-dsp/src/matrix_ring.rs`;
`Parts` in `plugins/gride71/src/ring.rs` has the VCS3's. An independent simulation in ngspice (`scripts/vcs3_ring_circuit.py`) gives the same volts to 0.2 % of the peak, up to 8 V, and the same spectrum to 0.5 dB, up to 5 V ([F-800](findings.md#grid-e71-based-on-the-ems-synthi-a)).
From that simulation, with A at 1 kHz and B at 300 Hz, in decibels below their sum at 1.3 kHz:

| A and B at its inputs, volts at the peak | The sum, volts | A itself | B itself | 3A + B | A + 3B |
|---|---|---|---|---|---|
| 0.05 and 0.05 | 0.013 | −27 | −28 | −71 | −79 |
| 0.4 and 0.4 | 0.74 | −46 | −47 | −35 | −41 |
| 0.75 and 0.75 | 2.1 | −52 | −53 | −25 | −27 |
| 1 and 1 | 2.9 | −56 | −56 | −21 | −19 |
| 3 and 3 | 4.1 | −47 | −36 | −11 | −10 |
| 5 and 5 | 3.0 | −7 | −5 | −10 | −4 |

- **It keeps both inputs out up to some 3 V.** Desk-E71's lets B through from 2 V. Here two resistors hold the four transistors' bases at 1.1 V, where the Synthi 100 has a diode with half of that, so the pair below them has room.
- **No steady voltage gets in.** Each input has a capacitor of 2.5 µF, so it weakens what is below about 10 Hz. A pin from the stick to B doesn't turn a control voltage from A over, which the formula did.
- **It turns the sound over:** the output is −A × B. That matters where it is mixed with what went into it, or fed back.
- **Quiet sounds leave more of the inputs:** with both ten times quieter the sum is a hundred times quieter, but what the trimmers leave of A and B only ten times.

**Assumed, because the sheet doesn't say:** current gains of 200 and, in the chip and the pair, 100. The output transistor's sets the loudness: 80 gives 5 dB less, 500 gives 3 dB more. Also 6 pF at the pair's collectors, and trimmers set where the Handbook's 50 dB are left of either input at 0.75 V. A pin's 2.7 kΩ weakens a sound by 2 dB at its 10 kΩ, however many pins there are. R104 is faded on the scan; we take the 470 Ω that R109 has in the other input.

## The output channels, part by part

A follower drives a [tone network](#the-noise) like the noise's. A sixth of what comes out goes to an amplifier, which makes it as much louder as the field-effect transistor from there to 0 V conducts. That transistor's gate follows the sum of two currents, LEVEL's and the column's.
`plugins/gride71/src/channel.rs` works that out directly from the parts, with the tone network and C19 as its only memories. An independent simulation in ngspice (`scripts/vcs3_channel_circuit.py`) gives the same loudness to 3 % where it is above a hundredth of the loudest, and the same first three harmonics to 12 % of the first ([F-825](findings.md#grid-e71-based-on-the-ems-synthi-a)).
From that simulation, at 1 kHz with the output filter in the middle, how much louder the sound comes out than it goes in, behind the pin, whose 2.7 kΩ take 2 dB off before:

| LEVEL | 0 | 2.2 | 3.2 | 5 | 7.1 | 8.7 | 10 |
|---|---|---|---|---|---|---|---|
| Times | 0.005 | 0.29 | 0.69 | 2.0 | 4.2 | 6.4 | 7.8 |

| Volts in CHANNEL LEVEL, with LEVEL at 0 | −1 | 0 | 0.25 | 0.5 | 1 | 1.5 |
|---|---|---|---|---|---|---|
| Times | 0.005 | 0.005 | 0.62 | 1.4 | 3.0 | 4.6 |

- **Each volt adds as much loudness as the one before.** A volt is worth what LEVEL gives at 6, so with LEVEL up it makes fewer decibels. The formula before went by 15 dB a volt, as the Handbook has it.
- **It stops at −9.4 and +9.0 V** from where it rests, which a tone of 3 V at the peak reaches with LEVEL at 7.
- **Shut, it lets loud sounds through a little:** 3 mV of a tone of 1 V, 28 mV of one of 2 V and 0.2 V of one of 4 V, mostly bent. The transistor opens on their peaks.
- **Its rows in the matrix carry the sound behind the output filter,** as on the sheet.
- **PAN** is a potentiometer of 1 kΩ: 3 dB down in the middle, and half way to one side the other is 7 dB down.

**Assumed, because the sheet doesn't say:** that LEVEL is an audio taper, and the transistor, which shuts at 3.5 V and has 1 mS wide open. EMS's service manual has the first as 3.5 to 4 V. With the second, its test tone gives the volts it asks for with LEVEL at 5. PR4 is set as that manual says, for the least sound with LEVEL at 0. The sheet has the amplifier's bias at the minus supply, where it couldn't work; we rest it at the 1.8 V of the manual. C16 and C19 are the 22 µF of the manual's board, where the sheet has 16.
**Left out:** the time the amplifier takes to come back from its limits, so a sound that is much too loud is squarer in the circuit: twice as loud as fits, its third harmonic is 3.2 V where ours is 2.2; that a lower tone draws less from the follower, whose limit is set for 1 kHz; and that a CHANNEL LEVEL column without a pin draws no current, where ours always has a pin's 12.7 kΩ to 0 V. So without one the circuit is 4 dB quieter at LEVEL 2, more below that, and within 1 dB from 3 up.

## The envelope shaper, part by part

A capacitor of 1 µF charged by steady currents makes the trapezoid, between −0.7 and 6.8 V. Part of that sits at the gate of a field-effect transistor, which joins an amplifier's emitter to 0 V: the more it conducts, the louder the sound, of which the amplifier gets a forty-sixth.
`plugins/gride71/src/shaper.rs` works that out directly from the parts, with C50 as its only memory. An independent simulation in ngspice (`scripts/vcs3_shaper_circuit.py`) gives the same loudness to 2 %, and the same first three harmonics to 8 % of the first up to 8 V ([F-828](findings.md#grid-e71-based-on-the-ems-synthi-a)).
From that simulation, at 1 kHz, how much louder the sound comes out than it goes in, behind the pin, whose 2.7 kΩ take 2 dB off before:

| Height of the envelope | 0 | 5 % | 10 % | 25 % | 50 % | 75 % | 100 % |
|---|---|---|---|---|---|---|---|
| Times | 0.001 | 0.06 | 0.13 | 0.33 | 0.67 | 0.98 | 1.2 |

- **Loudness goes evenly with the envelope,** as the sheet's "linear modulator" says. A decay stays loud for longer and then ends sooner than the formula's, which went by decibels: half way down it is 5 dB quieter, not 30.
- **The trapezoid's row goes from +2.8 V at rest to −3.05,** through a follower.
- **After a key or the ATTACK button it stays on twice as long** as when it starts itself, because the capacitor that counts the time starts from the supply then. EMS's service manual says so too: 5 s for 2.5. A key keeps that capacitor at the supply while it is held, so ON counts from when it is let go.
- **A quarter of a volt doubles the decay's speed or halves it,** 0.255 V behind a pin.
- **It bends loud sounds:** above some 5 V at the peak the amplifier stops at −5.6 V on one side.

**Assumed, because the sheet doesn't say:** what Q48 conducts wide open, 1.5 mS, with which the sound comes out no quieter than it went in, as the manual asks; that it shuts at 2.75 V, the middle of the 2.5 to 3 written on the sheet; Q40's emitter breaking down at 6.7 V; and gains of 200. PR13 and PR7 are set as the manual says, for the least sound at rest.
For the times, R148 is 18 kΩ in the simulation, where the sheet has 12: with 12 and our Q45, which shuts at 3.75 V, it doesn't start itself again. The manual gives 10 to 18 kΩ to choose from for that.
**Left out:** C51, 16 µF at the output, so a sound that is bent, above some 5 V, leaves a steady voltage on the row: 0.7 V for 8 V in. C52, 330 pF, which makes 20 kHz 0.7 dB louder; and that the times depend on each other. In the circuit the capacitor that counts ON and OFF already moves during the slopes. Here the four times just follow each other.

## The reverberation's mixer

`scripts/vcs3_reverb_circuit.py` simulates it in ngspice: both sounds go evenly with the voltage there too, the dry sound comes out 2.8 times as loud from a source without resistance, and it is gone, 0.01, where the springs are full.

An amplifier drives the springs by a current. The dry sound goes past them through R20, and a little of it, turned over, comes along with the springs' sound through R21 and R22. A field-effect transistor sets how much louder that second way gets: shut, 1.55 times, open, 31.
So with MIX up the springs come and the dry sound is taken away, both evenly, by one transistor.

- **MIX goes from the dry sound at 2 to the springs alone at 6.2.** Its transistor takes 3.5 V to open and the knob gives it 8.3. Below 2 nothing changes, as EMS's service manual asks, and above 6.2 neither.
- **0.61 of that range for a volt in the MIX column:** 1.6 V are all of it. The manual says ±2 V.
- **A capacitor keeps steady voltages out,** C6, 3 dB down at 3.6 Hz. Its value is from the later sheet, in EMS's service manual, which also has 82 k for the knob's R27, where ours has 68 k: MIX would go up to 7.
- **A little of the springs is always there,** 26 dB below what they are when it is open.
- **The dry sound comes out 2.4 times as loud behind a pin,** up to some 2.5 V at the peak, which is the manual's 5 V peak to peak.

**Assumed, because the sheet doesn't say:** that the transistor conducts 3.7 mS wide open, so that the dry sound is just gone there, which is all that R21 and R22 can be for. The manual says to change it where MIX is wrong. And how loud the pickup is, so the springs are as loud as the dry sound for a steady noise.
**Not as drawn:** by the sheet a positive voltage, and the knob towards +12 V, would shut the transistor. The manual's specifications have +2 V for all of the springs, and the knob's arrow points up, so we keep that.
**Left out:** what the transistor and the amplifiers do to loud sounds is a formula that rounds off the dry sound and the springs' at 2.5 V each.
