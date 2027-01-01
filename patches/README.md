# Patch library

One JSON file per patch, in `<synth>/<bank>/`. They are built into the synth and listed when you click its display,
one column per bank. To try a file without rebuilding: `scripts/synth patch FILE.json`.

[Listen to them](../demo): each synth has a recording of all its patches in turn, `demo/<synth>-presets.m4a`, with the house patches in the order of
their file names and then the song patches.

## Song patches

### Poly-S78

| Song | Patch | Settings come from |
|---|---|---|
| Let's Go, The Cars | Let's Go Sync | the factory sheet for the preset used |
| Everybody Wants to Rule the World, Tears for Fears: chords | Rule the World Chords | a published recipe |
| The same chords, closer to the record | Rule the World Chords II | the recipe, then measurements of the record |
| Everybody Wants to Rule the World: repeated note from 1:05 | Rule the World Pulse | a published recipe |
| Everything in Its Right Place, Radiohead | Right Place Keys | a published recipe |
| Burning Down the House, Talking Heads | House Fire Lead | descriptions; the amounts are ours |
| In the Air Tonight, Phil Collins | Night Air Pad | our guess |
| Bette Davis Eyes, Kim Carnes | Film Star Eyes | our guess |

### Mono-M70

| Song | Patch | Settings come from |
|---|---|---|
| Flash Light, Parliament: bass | Flash Fun Bass | a published recipe, for another synth |
| Cars, Gary Numan: riff | Motorway Riff | a published analysis by ear; some amounts are ours |
| Shine On You Crazy Diamond, Pink Floyd: solo of Part III | Crazy Shine Lead | descriptions; the filter is ours |
| Autobahn, Kraftwerk: bass | Long Road Bass | our guess |

### Poly-R82

| Song | Patch | Settings come from |
|---|---|---|
| Time After Time, Cyndi Lauper: pad | Time After Time Pad | the factory sheet for the preset used (patch 61) |
| Last Christmas, Wham!: strings | Last Christmas Strings | a published recipe |
| Last Christmas: bell | Last Christmas Bell | a published recipe |
| Take On Me, a-ha: lead | Take On Me Lead | our guess; the Juno-60 itself is documented |
| Take On Me: the plucked half of the lead | Take On Pluck | a description; the settings are ours, compared with the record |

### Duo-A78

| Song | Patch | Settings come from |
|---|---|---|
| Chameleon, Herbie Hancock: bass | Colour Change Bass | a published recipe, for the reissue with its other filter |
| Astradyne, Ultravox: solo | Star Dyne Solo | descriptions; the amounts are ours |
| Fade to Grey, Visage: slide in the introduction | Grey Swoop | the player's description; the amounts are ours |
| Gimme! Gimme! Gimme!, ABBA: lead line | After Midnight Lead | our guess |
| Doctor Who theme (1980), Peter Howell: opening melody, as on the record | Vortex Melody | measurements of the title music and of Howell playing it |
| The same, as he demonstrated it in 1982 | Vortex Melody Bright | measurements of Howell playing it |

### Quad-R78

| Song | Patch | Settings come from |
|---|---|---|
| Rio, Duran Duran: arpeggio | Rio Arpeggio | descriptions; the amounts are ours |
| I Sing Rain, Gary Numan: arpeggio | Rain Arpeggio | a description; the amounts are ours |
| Doctor Who theme (1980), Peter Howell: arpeggios in the middle eight | Vortex Arpeggio | descriptions; every setting is ours |
| The same: chords under the middle eight | Vortex Chords | our guess |

Its house bank includes the original's ten presets, from the factory sheet: Bass, Clav, Force, Piano, Sax, Strings, Synth, Trombone,
Trumpet and Voice. The rest are ours.

### Mono-R82

| Song | Patch | Settings come from |
|---|---|---|
| Sweet Dreams (Are Made of This), Eurythmics: the sequence | Dream Sequence | our guess; the SH-101 itself is documented |

### Octa-Ob80

| Song | Patch | Settings come from |
|---|---|---|
| Jump, Van Halen: chords | Leap Day Brass | published recipes, for other synths; which Oberheim it was is disputed |
| 1999, Prince: chords of the introduction | Party Year Stabs | a published recipe, for a software synth |
| Subdivisions, Rush: opening chords | Suburban Grid | a published recipe, for another synth; the record has the older OB-X |
| Delirious, Prince: high lead | Dizzy Organ | a player's description; the settings are ours |
| Strange Little Girl, The Stranglers: keyboard behind the voice | Runaway Strings | our guess |
| Sweet Dreams (Are Made of This), Eurythmics: the line between the sequence | Dream Between | the player's description; the settings are ours |

Its house bank is ours: the original's factory programs are not included, and none was converted. These seven play two patches:

| Patch | Keys | What it is |
|---|---|---|
| Engine Room | split at C2 | A low machine with random steps in its filter, and a hollow organ |
| Fog Lamp | double | A struck chime an octave up, and a slow pad |
| Harbour Brass | double | A brass section, and its weight an octave down |
| Night Bus | split at F#2 | A dark bass, and soft pulses |
| Spark and Ember | double | A synced attack that is gone at once, and a warm chord |
| Strings and a Signal | split at C3 | Strings, and a gliding lead that alone answers the levers |
| Two Weathers | double | A bright patch on the left, a dark one on the right |

None is a song patch: no source we found says that a record uses the original's split or double.

### Octa-R81

| Song | Patch | Settings come from |
|---|---|---|
| Axel F, Harold Faltermeyer: lead | Detective Lead | our guess; he names the Jupiter-8 himself |
| Radio Ga Ga, Queen: bass | Wireless Bass | our guess; Roland names the Jupiter-8's arpeggiator, though the producer is quoted as saying it was an Oberheim |
| Relax, Frankie Goes to Hollywood: chords | Ease Off Chords | our guess; a magazine names the Jupiter-8 |

The original's factory patches are not included. These four of the house bank play two patches:

| Patch | Keys | What it is |
|---|---|---|
| Clockwork Garden | split at C3 | A chord that runs by itself, and a lead that glides |
| Frost and Thaw | dual | A struck bell, and strings that come after it |
| Pier and Promenade | split at C3 | A bass, and brass |
| Two Lanterns | dual | A pad on the left, a brighter one on the right |

### Talk-E77

| Song | Patch | Settings come from |
|---|---|---|
| Doctor Who theme (1980), Peter Howell: the phrase that answers the melody | Vortex Answer | our guess; only the vocoder's maker is documented |

Its patches leave alone what differs between the two plug-ins: Talk-E77 follows the keys, and Talk-E77 Insert drones. Borrowed Voice needs a sound in the
side chain.

### Talk-E76

No song patches. Through the Wall needs a sound in the side chain, so it is for Talk-E76 Insert. A patch keeps its pins as one number for each column, `pin1` to `pin22`: 1 for the first row, 2 for the
second, 4 for the third and so on, added up.

### Twin-Y77

| Song | Patch | Settings come from |
|---|---|---|
| Doctor Who theme (1980), Peter Howell: bass line | Vortex Bass | descriptions of who played it; every setting is our guess |
| Billie Jean, Michael Jackson: chords | Not My Lover | a published recipe, for another software version |
| Africa, Toto: opening riff | Rains Riff | a published recipe, for another software version |
| Wonderful Christmastime, Paul McCartney: chords | Party Echoes | a published recipe, for another software version; which synth the record has is disputed |
| Blade Runner, Vangelis: brass of the main titles | Offworld Brass | a published recipe, for another synth; the touch is ours |
| Mr. Crowley, Ozzy Osbourne: opening | Seance Organ | a published recipe, for another software version |

### Mono-K78

| Song | Patch | Settings come from |
|---|---|---|
| Open Eye Signal, Jon Hopkins: main riff | Wide Awake Signal | our guess; the synth is documented |
| Flat Beat, Mr. Oizo: bass | Yellow Nodder | a published recipe, for a software synth |
| Bunker Soldiers, OMD: bass | Sandbag Bass | our guess; one magazine names the synth |
| Lovely Head, Goldfrapp: the high voice | Alpine Whistle | our guess; on the record it is a voice sent through the synth, says a fan site |
| Da Funk, Daft Punk: lead | Homework Excuse | a published recipe, for a software synth; that an MS-20 was used is disputed |

### Bass-R81

The stored patterns are ours, not the songs': hold a key to hear one.

| Song | Patch | Settings come from |
|---|---|---|
| Rip It Up, Orange Juice: bass | Tear Along Here | our guess; the synth is documented |
| Acid Tracks, Phuture | Fifteen Minute Tape | the player's description; the settings are ours |
| Everybody Needs a 303, Fatboy Slim | Everybody Kneads | a published recipe, for a software synth |
| Da Funk, Daft Punk: bass line from halfway | The Other Half | a description of a remake; the settings are ours |
| Higher State of Consciousness, Josh Wink | Upper Storey | our guess; the synth is documented |
| Synthesizing: Ten Ragas to a Disco Beat, Charanjit Singh: bass | Disco Drone | our guess; the synth is documented |

### Digi-Y83

| Song | Patch | Settings come from |
|---|---|---|
| Take On Me, a-ha: bass | Take On Bass | the name of the factory voice; the settings are ours |
| Take My Breath Away, Berlin: bass | Breath Away Bass | the name of the factory voice; the settings are ours |
| What's Love Got to Do with It, Tina Turner: harmonica solo | Throwaway Harp | descriptions; the settings are ours |
| The same: flute-like opening | Uneven Whistle | the name of the factory voice; the settings are ours |
| Falling (Twin Peaks theme): electric piano | Northwest Tines | the name of the factory voice; the settings are ours |
| Versace on the Floor, Bruno Mars: electric piano | Marble Floor | a description; the settings are ours |
| Axel F, Harold Faltermeyer: marimba | Detroit Marimba | the synth is only believed to be the one used; the settings are ours |
| Who Wants to Live Forever, Queen: opening | Live Orchestra | the name of the factory voice and its algorithm; the settings are ours |
| Everybody Wants to Rule the World, Tears for Fears: opening bells | Rule the World Bells | measurements of the record; the amounts are ours |

The original's factory voices are not included, and none of ours was converted from one. If you have them as a file, Digi-Y83 loads it.
The numbers at the front of these files give each voice its button. There are 32, so a voice after that is in the display's list only.

### Hybrid-R87

| Song | Patch | Settings come from |
|---|---|---|
| Orinoco Flow, Enya: plucked strings | Sail Past Pizzicato | the name of the factory patch; the settings are ours |
| Man in the Mirror, Michael Jackson: keyboard under the verses | Mirror Bells | the name of the factory patch; the settings are ours |
| Hazy Shade of Winter, The Bangles: introduction | Winter Sun Haze | the name of the factory patch and its chiming attack; the settings are ours |
| Faith, George Michael: church organ of the introduction | Good Faith Pipes | the name of the patch, from a Roland card; the settings are ours |
| Bad Love, Eric Clapton: introduction | Better Love Chorale | the name of the factory patch and a description; the settings are ours |

The original's factory patches are not included, and none of ours was converted from one. If you have them as a file, Hybrid-R87 loads it, with
[sampled sounds of ours](../plugins/hybridr87/README.md) in place of Roland's.

### Table-P82

The synth is documented for each part, by a player, the producer or an analysis of the recording, except the choir at the end. No source gives its settings in full, so all of them are ours, and so are the wavetables.

| Song | Patch | Settings come from |
|---|---|---|
| See You, Depeche Mode: choir | See Again Choir | the player's description; the settings are ours |
| The same: bell | See Again Bells | the player's description; the settings are ours |
| Windpower, Thomas Dolby: bass line | Turbine Bass | the player's description of a table with a rhythm in it; the settings are ours |
| Red Lenses, Rush | Rouge Lenses | our guess |
| Take On Me, a-ha: a layer of the lead | Taken On Trust | our guess |
| The same: the glassy half of the lead | Take On Bell | a description; the settings are ours, compared with the record |
| The same: opening chords | Take On Glass | a description; the settings are ours |
| Everybody Wants to Rule the World, Tears for Fears: the bright half of the bass | Rule the World Click | a description; the settings are ours |
| The same: opening choir, which was a Fairlight on the record | Rule the World Choir | a description and measurements of the record's tone; the settings are ours |

### Grid-E71

| Song | Patch | Settings come from |
|---|---|---|
| Doctor Who theme, 1980: swirl near the end of the titles | Vortex Swirl (a drone) | our choice of instrument and our guess: no source found says what the Synthi 100 played |
| The same: opening whoosh | Vortex Whoosh | the same |

### String-A74

The instrument is documented for each song, but no source gives its settings, so all of them are ours.

| Song | Patch | Settings come from |
|---|---|---|
| Shine On You Crazy Diamond, Pink Floyd: opening chords | Slow Diamond | our guess |
| Someone Saved My Life Tonight, Elton John: strings | Saved Tonight Strings | our guess |
| Nights on Broadway, Bee Gees: strings | Broadway Strings | our guess |
| Fool to Cry, The Rolling Stones: strings | Fool's Strings | our guess |
| "Heroes", David Bowie: the layer behind the guitars | One Day Strings | our guess; which part it plays is not documented |

### Wire-Om75

Radiohead's two albums and Messiaen's scores name the ondes Martenot, but no source we found gives its settings, so all of them are ours.

| Song or work | Patch | Settings come from |
|---|---|---|
| How to Disappear Completely, Radiohead: layered ondes | Vanishing Strings | our guess; that one ondes was recorded many times is documented |
| The National Anthem, Radiohead: ondes over the bass | Anthem Swoop | our guess |
| Where I End and You Begin, Radiohead: walls of ondes | Walls of Wire | our guess |
| Turangalîla-Symphonie, Olivier Messiaen: slow solo line | Garden of Sleep | our guess |
| Fête des belles eaux, Olivier Messiaen: six ondes | Six by the Water | our guess |

Only Duo-A78's two Doctor Who patches have been measured against a recording of their song. Each file has the sources, which effects are from the
recipe and which are ours, and how to play it.

### Drum-R80

Named sources place a TR-808 on each of these records, but no source gives a setting, so the knobs are ours. So are the patterns: they are not the songs'. Press START/STOP or hold
C0 to hear one.

| Song | Patch | Settings come from |
|---|---|---|
| Planet Rock, Afrika Bambaataa & the Soulsonic Force | Borrowed Machine | our guess; the producer says who brought the machine, and that kick and clap led |
| Sexual Healing, Marvin Gaye | Seaside Studio | our guess; the engineer says the drums were programmed on it |
| 1000 Knives, Yellow Magic Orchestra | Budokan Clap | our guess; Roland says it was first heard live in this song |

### Sample-F83

All sounds are calculated and the notes are ours. None of them has been compared with its record yet.

| Song | Patch | Settings come from |
|---|---|---|
| Running Up That Hill (A Deal with God), Kate Bush: string line and drums | Hill Weather | descriptions of the sounds; the amounts are ours |
| Army Dreamers, Kate Bush: percussion and strings | Tin Soldiers | descriptions of the sounds; the amounts are ours |
| Close (to the Edit), Art of Noise: engine, voice and drums | Stalled Hatchback | descriptions of the sounds; the amounts are ours |
| Moments in Love, Art of Noise: voice and drums | Slow Breath | our guess |

## House patches

### Mono-K78

These use cables:

| Patch | What the cables do |
|---|---|
| Bitten Fence | The output goes back into the filters |
| Cellar Kick | Envelope 1 drops the pitch |
| Clockwork Thrush | Envelope 1 triggers itself, and the sample-and-hold turns it into steps of pitch |
| Late Arrival | Vibrato that comes in late |
| Loose Change | Random steps at the low-pass |
| Rotor Wash | The modulation generator triggers the envelopes, so it goes on after the first key |
| Slow Thaw | Envelope 1 opens the low-pass, slowly |
| Steel Yard | Oscillator 2 gets its pitch through the sample-and-hold |
| Thumb Siren | The wheel sweeps the low-pass |
| Homework Excuse | Envelope 1 opens the low-pass |
| Own Shadow | The synth's output goes to the external signal processor, whose pitch plays oscillator 2 |

These are for [Mono-K78 Insert](../plugins/monok78/README.md#play-it-with-another-sound), on an audio track:

| Patch | What the track does |
|---|---|
| Second Player | Plays the synth, as the original's manual sets it up |
| Opened by Hand | Goes through the filters, and opens the low-pass as it gets louder |
| Floor Below | Is heard with a square wave an octave under it |
| Struck by Drums | Starts the envelopes, each time with another random brightness |

### Wire-Om75

[demo/wireom75-presets.m4a](../demo/wireom75-presets.m4a) plays them in this order, then the five song patches.

| Patch | What it is |
|---|---|
| Bare Wave | The sine alone, as the original starts |
| Bronze Door | Low notes that wake a gong |
| Candle Reed | The clipped triangle: hollow, like a clarinet |
| Cellar Wire | A bass that slides |
| Coil Room | The hollow tone sent to a speaker full of springs |
| Cold Breath | Half noise, half wave, through the springs |
| Eight Hands | A section of eight that never quite agrees |
| Full Bench | TUTTI: the tones together through the plain speaker |
| Old Valves | The partials of an earlier model, made with valves |
| Paper Comb | The short pulse, thin and nasal |
| Slow Bow | A square wave behind its low-pass, swelled like a bow |
| Strings Behind | The palme: twelve strings answer the notes they know |
| Upper Room | The folded sine over the plain one, in the high octave |

### Grid-E71

[demo/gride71-presets.m4a](../demo/gride71-presets.m4a) plays them in this order, then the two song patches. The drones start with the first key and go on when you let go.

| Patch | What it is | Goes on by itself |
|---|---|---|
| Bell Foundry | Two oscillators through the ring modulator | |
| Briefcase Bass | Two oscillators an octave apart; each note brightens as it dies | |
| Cross Purposes | Two oscillators in each other's pitch | |
| Engine Room | Something large below deck; the stick changes gear | drone |
| Glass Corridor | A soft high tone with a long reverberation | |
| Harbour at Six | Gulls over a swell | drone |
| Kettle Laboratory | Bubbles; the envelope repeats by itself | drone |
| Lost Signal | Two oscillators in a loop, on a bad radio | drone |
| Night Watchman | The filter whistles and the keys play it | |
| North Pier | Wind | drone |
| Second Post | A short knock with a pitch | |
| Slow Siren | One oscillator moves another; the mod wheel makes it hurry | drone |
| Spring Garden | The filter and the springs feed each other | drone |
| Talking Barrel | A drum whose skin tightens | |
| Telegraph Office | The sequencer taps out a message | sequence |
| Two Rooms | A lead with an oscillator in each ear | |
| Walking Machine | The sequencer's line; the keys move it | sequence |
| Weather Warning | Thunder | |

### Mono-Ob74

[demo/monoob74-presets.m4a](../demo/monoob74-presets.m4a) plays them in this order. All are our own.

| Patch | What it is | Voices |
|---|---|---|
| Band Clav | A thin pulse through the band-pass; answers to touch | 1 |
| Breathing Width | Two pulses whose widths drift | 4 |
| Edge of Sync | VCO 2 held to VCO 1 while envelope 2 bends it | 1 |
| Four Brothers | Brass, four modules slightly apart | 4 |
| High Glass | The high-pass, with a pulse an octave up | 1 |
| Ivory Bass | A saw and a pulse, low | 1 |
| Notch Lead | Two saws through a notch that the LFO moves | 1 |
| Peak Pluck | High resonance and a short envelope | 1 |
| Reed Pipe | One pulse; notes played without a gap are slurred | 1 |
| Ring of Steel | VCO 2 moves VCO 1 as fast as it sounds | 1 |
| Storm Window | Noise through a narrow band-pass that follows the keys | 1 |
| Under Floor | A saw over the sub | 1 |

### Desk-E71

[demo/deske71-presets.m4a](../demo/deske71-presets.m4a) plays them in this order. Those that go on by themselves start with the first key.

| Patch | What it is | Goes on by itself |
|---|---|---|
| Brass Plaque | Three saws; each note opens the filter in two steps | |
| Cloud Chamber | Drops at random moments and pitches | drone |
| Comb Works | Noise and a square through the octave filter bank; the mod wheel opens it | |
| Dividing Engine | One oscillator pulls another into step, from multiple to multiple of its note: a bright, tearing lead | |
| Echo Sounder | A second voice hears the first and follows it down | |
| Eight Bells | Two ring modulators in a row | |
| Far Carriage | A train across fields; the mod wheel makes it hurry | drone |
| Fault Finder | A note that stumbles and gets lower while a key is held | |
| Heavy Water | A bass through two filters that move against each other | |
| Long Playing | Bass, tune and ticking from three layers; goes round after four bars | sequence |
| Moon Tide | The highest and the lowest key have a voice each, one at either side | |
| Observatory | A slow phrase on three sines, played backwards | sequence |
| Paper Engine | A drum machine of noise, a falling sine and a ring modulator | sequence |
| Paternoster | A chopped sound that climbs, faster and faster, while a key is held | |
| Quarry Blast | Explosions; higher keys are smaller | |
| Shortwave Reader | Two ringing filters move as a mouth does, and nearly speak | sequence |
| Siren Court | No oscillator plays: the filters whistle, and the keys play them | |
| Slow Lantern | Three oscillators bend each other's pitch | drone |
| Time Room | A machine about to leave; the left joystick sets how fast, and sideways how high | drone |
| Two Manuals | Bass below middle C, a lead above | |

### Sample-F83

[demo/samplef83-presets.m4a](../demo/samplef83-presets.m4a) plays them in this order, then the song patches. Those with a pattern play it while the host's song plays, or after PLAY.

| Patch | What it is | Pattern |
|---|---|---|
| Bottle Choir | Breath in the left hand, pan pipes in the right | |
| Cathedral Glass | Bowed glasses over a bell; touch lifts the bell | |
| Clockwork Tram | Drums, bass and a muted string; the keys play brass | song of two bars |
| Factory Floor | A drum kit on the usual keys from C2 | |
| Held Breath | A voice and a breath an octave above it | |
| Kitchen Orchestra | A door, a bottle, an anvil, a shaker and an engine for drums | song of two bars |
| Light Pen | A drawn ramp for solos that runs in semitones | |
| Low Memory | Loops that are too short, on purpose | |
| Lumber Room | Eight noises side by side on the keyboard | |
| Ministry of Brass | Brass whose highs come late | |
| Night Choir | Dark voices below, open ones above | |
| Paper Stab | An orchestra's chord, calculated from sines and noise | |
| Parlour Ghost | A piano and a mallet, not quite in tune | |
| Pizzicato Rain | Plucked strings and echoes | |
| Rosin | One bowed string that slides between tied notes | |
| Rubber Thumb | Slapped bass, brighter when hit harder | |
| Seven Steps Down | Bells over plucked strings | song in 7/8 |
| Tin Telescope | A hump of harmonics that climbs and falls | |

### Bass-R81

Each has a pattern of its own, which plays while you hold a key, except Hand Played and Round Corner, which are for playing by hand.

### Twin-Y77

These answer to touch:

| Patch | What touch does |
|---|---|
| Lean In | Brass that is only half there until you press |
| Two Tempers | Soft layer I from gentle playing; layer II joins from hard strikes and pressure |
| Slow Sunrise | The key you press comes forward out of the pad |
| Harbour Lights | Vibrato from pressure, on a lead that slides |
| Heat Haze | The wobble gets faster and deeper as you press |
| Glass Stairs | Hard notes bring out the tines |
| Grey Gulls | Pressure opens the filters that give noise its pitch |

### Drum-K79

Most are one of its rhythms with a balance and a kit to suit. These differ:

| Patch | What is different |
|---|---|
| Plastic Raincoat | for early synthesiser pop: a dry snare drum, short hi-hats and a lower, softer bass drum |
| Small Rain, Shoebox Heart, Slow Giant | steps of their own in place of a rhythm |
| Uneven Stairs | 5/4 |
| Sunday Shoes, Last Dance | a waltz, and a slow twelve |
| Garden Gate, Wet Cobbles | swing; the second swings a rhythm that is straight by itself |
| Shoebox Heart | the bass drum tuned down, ringing more than twice as long as drawn |

### Drum-R80

Each is a kit with patterns A and B, and a fill in every fourth bar. Most are sixteenths in 4/4. These differ:

| Patch | What is different |
|---|---|
| Three Legged Dog | sixteenth triplets, twelve to a bar |
| Seven League Boots | fourteen steps: 7/8 |
| Tin Garden, Rain On Tin, Paper Lanterns | congas, claves and maracas in place of toms, rim shot and hand clap |
| Ghost Train, Night Bakery | a fill in every second bar |
| Long Shadow, Ghost Train | the bass drum's DECAY near its longest |

### Drum-Ob80 and Drum-L82

Each is a kit with patterns A and B in turn, and a fill in every fourth bar. Most are straight sixteenths in 4/4. These differ:

| Synth | Patch | What is different |
|---|---|---|
| Drum-Ob80 | Night Courier, Warehouse Cat, Slow Escalator, Rooftop Radio, Broken Umbrella | swing, from the least to the most |
| Drum-Ob80 | Slow Escalator | no drum cuts another off, but for the hi-hats |
| Drum-L82 | Velvet Rope, Marble Staircase | swing |
| Drum-L82 | Late Ferry | sixteenth triplets, twelve to a bar |
| Drum-L82 | Three Cornered Hat | twelve steps: 3/4 |
| Drum-L82 | Tidal Clock, Velvet Rope | snare chip 2 |

### Digi-C84

Line select, waves and envelopes make most of the difference. These use the rest:

| Patch | What it uses |
|---|---|
| Aluminium Rain, Bell on Platform Nine | ring modulation, with line 2 detuned by more than an octave |
| Kettle Whistle | noise on the pitch of line 2 |
| Steam Valve | the same, and line 1 is muted |
| Snare in a Shoebox | ring modulation and noise |
| Slow Aurora, Zip Wire, Arcade Door, Satellite Drift, Talking Lift | the resonant waves |
| Talking Lift, Motorway Bass | two waves that take turns |
| Late Tram Lead, Kettle Whistle | one note at a time |

The original's factory tones are not included, and none of ours was converted from one. If you have them as a file, Digi-C84 loads it.

### Hybrid-R87

Most play two tones on every key. These differ:

| Patch | Keys |
|---|---|
| Bottle Talk, Rosewood and Pulse, Thumb Bass | one tone, sixteen voices |
| Cellar Door Bass, Reed Alone | one tone, one note at a time |
| Two at the Table | split at E2: an upright bass below, a piano above |
| Second Opinion | CHASE: the second tone answers each key |

### Table-P82

These show what a wavetable can do:

| Patch | What moves |
|---|---|
| Long Dawn | Envelope 1 walks through a saw that opens, and opens the filter with it |
| Talking Shop | Each note says its way through the vowels |
| Clockwork Mice | The table gets louder and softer along its length, so a held chord has a rhythm |
| Turbine Bass | The same table, slower and lower |
| Upper Storeys | The sweep runs off the end of the table into the upper waves |
| Rusty Gate | The third envelope moves the sub oscillator by itself |
| Kettle Lead | Pressure sweeps the table |
| Night Bus | Group B is a bass below the split, group A chords above it |
| Marble Run | The arpeggio, in the order the keys were pressed |
| Glass Ladder, Loft Insulation, Paper Organ | CLEAN; the others are ORIGINAL |

### Frankensynth-26

| Patch | What it combines |
|---|---|
| Bent Pipe | Poly-R82's saw and sub between Mono-K78's high-pass and low-pass, both close to whistling, with String-A74's ensemble |
| Blotting Paper | Poly-R82's saw and sub, wrung through Bass-R81's diodes until they squeak |
| Brass Lantern | Grid-E71's bent sine and leaning triangle, their shapes swept by Poly-R82's LFO, in Grid-E71's diode ladder at the edge of ringing, with String-A74's ensemble |
| Cheap Clock | Poly-S78's saw read by Duo-A78's sample and hold as often as Quad-R78's square says, and rounded by Mono-R82's filter. The cables make a low sample rate that follows no key, so each note has its own false tones |
| Clear over Dark | String-A74's tones, dulled by Octa-Ob80's filter, under Digi-Y83's struck operators. The cable takes the operators past the filter, straight to the amplifier |
| Cold Chapel | String-A74's divided tones, every octave in step, through Twin-Y77's filter pair under Poly-R82's slow envelope, then String-A74's own ensemble |
| Cold Harbour | Two of Table-P82's oscillators, a choir and its opening saw, moved through their tables by Quad-R78's LFO, in Duo-A78's filter with Poly-R82's chorus |
| Copper Wire | Both of Duo-A78's pulses ring in Mono-R82's filter, plucked, eight at a time |
| Eight Ladders | Sixteen of Mono-M70's oscillators through eight of its ladders, on one key |
| Fifth Column | Quad-R78's oscillator and Poly-R82's a fifth above, into Duo-A78's filter and Quad-R78's overload |
| Glass Rods | Poly-S78's triangle bends Mono-M70's at audio rate; the bells then go through Poly-R82's chorus |
| Grafted Brass | Poly-S78's saws through Duo-A78's filter, with contours that build up when you play fast, from Mono-M70 |
| Gravel Bass | An oscillator from Quad-R78 moves Mono-R82's filter at audio rate, then Quad-R78's amplifier overloads |
| Ladder Pad | Poly-R82's steady oscillators and chorus around Mono-M70's ladder, eight voices of it |
| Long Corridor | Quad-R78's saws, high-pass and amplifier with String-A74's ensemble. A cable brings the ensemble's output back into every voice's filter at NOISE, so the chord feeds itself and answers late |
| Loose Bearing | Mono-M70's wide pulse in Mono-K78's later filter; Twin-Y77's ring modulator starts as a slow throb and winds up to a growl |
| Night Bus Keys | Mono-M70's wide pulse and Poly-R82's sub in Poly-S78's filter, with Quad-R78's vibrato that comes in late |
| Number Station | Table-P82's vowels, swept by the first envelope, over Mono-R82's sub, through Mono-M70's ladder |
| Open Window | Poly-R82's steady saws and sub through Octa-Ob80's two-pole, so that the top stays airy, with String-A74's ensemble |
| Paper Lantern | Digi-Y83's operators twice, a soft body and a tine on top, in Poly-S78's filter with Twin-Y77's tremolo; play harder for more tine |
| Pier Organ | String-A74's divider for the pipes and Digi-Y83's operators for the click, into Quad-R78's overload and Twin-Y77's tremolo |
| Rain Gutter | One held chord of Table-P82's bells and Mono-R82's pulse in Twin-Y77's filter pair. A cable from the LFO to envelope 1's gate starts the filter's envelope again and again, and another gives that envelope the level too |
| Ring Choir | Duo-A78's ring modulator, in chords, under Quad-R78's ensemble |
| Rust Bells | Digi-Y83's operators, thrown off pitch by Twin-Y77's ring modulator, whose tone falls with each new phrase, then Quad-R78's ensemble |
| Shark Strings | Mono-M70's shark-tooth wave, in chords, through Quad-R78's high-pass and ensemble |
| Silver Worm | Mono-R82's oscillator and sub into Duo-A78's filter, close to ringing, then Poly-R82's chorus |
| Slow Comet | Mono-R82's and Quad-R78's saws in Twin-Y77's filter pair, both halves swelling under Poly-R82's envelope, into String-A74's ensemble |
| Split Tide | Two of Poly-R82's saws through Mono-K78's low-pass and its high-pass side by side, under Duo-A78's sine. One cable takes the mixer straight to the low-pass, the other adds the high-pass at the amplifier; the LFO moves the gap between them through the chord |
| Swarm | Eight voices on one key, each with its own random steps from Duo-A78, in Duo-A78's filter |
| Tail Eater | Mono-R82's pulse in Mono-M70's ladder. A cable takes the filter's output back to the pulse's width, so the wave bends itself and growls as the filter opens |
| Tide Table | Duo-A78's sine sweeps Mono-M70's ladder, slowly; every voice drifts by itself |
| Tin Whistler | Twin-Y77's filter squeezed to a narrow band around Digi-Y83's operators, stepped by Quad-R78's random clock |
| Torn Lead | Poly-S78's hard sync from one of Mono-M70's oscillators, into its ladder; the first envelope sweeps the sync |
| Velvet Clav | Mono-M70's narrow pulse through Poly-R82's high-pass and Poly-S78's filter; Duo-A78's sample-and-hold gives each key its own brightness and place |
| Weather Station | Quad-R78's random clock steps Mono-M70's ladder and, the other way, the stereo picture |
| Wet Cable | A Digi-Y83 operator that feeds back on itself, over Mono-R82's square sub, squeezed by Duo-A78's filter and Quad-R78's overload |

## Format

| Key | Meaning |
|---|---|
| `name` | shown on the display; unique within the synth |
| `values` | parameter id to plain value; anything left out is at its default. `scripts/synth get` lists the ids and ranges. The effects are `fx_...`; a patch without them turns them off. What a mix means: [Effects](../docs/using.md#effects-in-every-synth) |
| `values` of Drum-K79, Drum-R80, Drum-Ob80 and Drum-L82 | a row of a pattern (`bd_1` to `ch_3`, or `a_bass` to `f_timbale`) is a sum: 1 for step 1, 2 for step 2, 4 for step 3, up to 32768 for step 16. Write rows as `x...x...` with `scripts/synth set`, then `scripts/synth save` |
| `cables` | for a synth with a patch panel: a list of `"output > input"`. `scripts/synth cables` lists the jacks. A patch without it takes all cables out |
| `sounds` | for a sampler: the names of its own sounds in slots 1 to 8, as `scripts/synth sounds` lists them. A patch without it has the ones the synth starts with |
| `sequence` | for a synth whose own sequencer is part of the patch: its text, as `scripts/synth sequence` prints it |
| `after` | song, artist, year and part; for Frankensynth-26, what the patch combines |
| `basis` | `factory sheet`, `published recipe`, `measured` (from a recording), `described`, `guess`, or `our own` for a sound that follows no record or machine |
| `sources`, `notes` | links, and what is known, what is ours and how to play it |
| `demo` | a phrase for `scripts/demo.py`, written as for `scripts/synth play`, with velocity and pressure where touch matters (`60@110^0-127`). Our own notes, not the song's tune |
| `tempo` | for a patch with a pattern that goes by the song: the song plays along in the demo, this fast |
| `hears` | `guitar` or `drums`, for a patch of Mono-K78 Insert: the sound from `scripts/sounds.py` that plays it in the demo, in place of a phrase |

Only `name` and `values` are required. To add a patch: set the synth by ear, run `scripts/synth save FILE.json "Name"`,
add the other keys, then run `scripts/check.sh`, which rejects unknown ids, values out of range and repeated names.
Set its volume by [the levels of the others](../notes/levels.md#setting-the-volume-of-a-new-patch), and record the synth's patches again with
`scripts/demo.py --reel polys78`. Demo audio is AAC in an `.m4a` file, never WAV: git keeps every version ever added.

Write settings yourself from sheets, recipes or your ears; don't convert other people's patch files.
