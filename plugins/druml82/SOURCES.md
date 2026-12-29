# Where Drum-L82's sounds come from

None of the files in `sounds/` contains a recording of a LinnDrum, or anything read from its chips: those were only measured against. Each sound is made of one to three layers. A layer is a recording
of real drums or hands whose makers waived their rights (CC0 1.0), or a sound our own code makes (MIT). Linn and LinnDrum are names of their owner, who has no part in this.

A `.bin` file holds a sound as the machine's memory would: 8 bits a value, companded. Each drum plays at a clock of its own, given in `src/sounds.rs`. The two hihats share one file and the three toms another.

| Sound | Source | Author | Licence | What was done |
|---|---|---|---|---|
| `kick` | our synthesis | this project | MIT | 2 decaying tones (56, 83 Hz); the tones fall in pitch as the original does |
| `kick` | [Swirly Drums](https://github.com/sfzinstruments/karoryfer.swirly-drums), [`cajon_kick_vl12_rr3_rear.wav`](https://github.com/sfzinstruments/karoryfer.swirly-drums/blob/c40dafe0011cb2e54c0c220ff0fa308a11fc60f5/Samples/cajon_kick/cajon_kick_vl12_rr3_rear.wav) | Karoryfer Samples | CC0 1.0 | played at 1.07 of its speed; everything below 900 Hz left out; level set in narrow bands over time |
| `kick` | our synthesis | this project | MIT | soft noise from 170 Hz up to where the other part takes over; level set in narrow bands over time |
| `snare` | our synthesis | this project | MIT | 10 decaying tones (243, 5005, 3098, 4079, 2502, 2009, 2400, 6422, 3806, 5503 Hz) and 4 bands of noise; level of the whole set in 11 bands over time |
| `snare` | [Frankensnare](https://github.com/sfzinstruments/karoryfer.frankensnare), [`sn_vl4_rr1.flac`](https://github.com/sfzinstruments/karoryfer.frankensnare/blob/9151c2d79fcbb73c65d63f78918d4ba7abc91a81/Samples/20_prep/oh/sn_vl4_rr1.flac) | Karoryfer Samples | CC0 1.0 | played at 0.81 of its speed, EQ of -21 to +16 dB, faded |
| `snare-2` | our synthesis | this project | MIT | 6 decaying tones (149, 611, 750, 503, 1520, 5506 Hz) and 7 bands of noise; level of the whole set in 11 bands over time |
| `snare-2` | our synthesis | this project | MIT | 3 bands of noise |
| `sidestick` | our synthesis | this project | MIT | 12 decaying tones (941, 523, 672, 1061, 317, 900, 1622, 221, 2401, 3338, 407, 2152 Hz) and 7 bands of noise; level of the whole set in 11 bands over time |
| `sidestick` | our synthesis | this project | MIT | 3 bands of noise |
| `hat` | [Big Rusty Drums](https://github.com/sfzinstruments/karoryfer.big-rusty-drums), [`ht_qo_s_vl3_rr2.flac`](https://github.com/sfzinstruments/karoryfer.big-rusty-drums/blob/f07ce00df34a46b6b08375be56fe116cf15782bc/Samples/hihat_14/qo_s/cl/ht_qo_s_vl3_rr2.flac) | Karoryfer Samples | CC0 1.0 | played at 1.03 of its speed; level set in 11 bands over time |
| `crash` | [Big Rusty Drums](https://github.com/sfzinstruments/karoryfer.big-rusty-drums), [`crs_vl5_rr3.flac`](https://github.com/sfzinstruments/karoryfer.big-rusty-drums/blob/f07ce00df34a46b6b08375be56fe116cf15782bc/Samples/crash_sizzle_17/cr/cl/crs_vl5_rr3.flac) | Karoryfer Samples | CC0 1.0 | played at 1.23 of its speed; level set in 11 bands over time |
| `ride` | our synthesis | this project | MIT | 550 ringing tones placed by our own rule and 21 set to pitches measured on the original; how loud and how long the tones are at each pitch follows the original's outline in steps of a twelfth of an octave; a short click and faint noise; level set in 11 bands over time |
| `clap` | our synthesis | this project | MIT | 7 decaying tones (1407, 1267, 891, 1181, 1597, 555, 2290 Hz) and 4 bands of noise; level of the whole set in 11 bands over time |
| `clap` | [Frankensnare](https://github.com/sfzinstruments/karoryfer.frankensnare), [`clap_stack_rr5.flac`](https://github.com/sfzinstruments/karoryfer.frankensnare/blob/9151c2d79fcbb73c65d63f78918d4ba7abc91a81/Samples/xtra_claps/clap_stack_rr5.flac) | Karoryfer Samples | CC0 1.0 | played at 1.11 of its speed, EQ of -23 to +17 dB, faded |
| `cabasa` | our synthesis | this project | MIT | 14 decaying tones (7872, 6170, 3783, 3112, 9504, 4537, 3719, 8950, 4595, 4932, 5634, 11420, 2631, 2918 Hz) and 6 bands of noise; level of the whole set in 11 bands over time |
| `cabasa` | our synthesis | this project | MIT | 3 bands of noise |
| `tambourine` | our synthesis | this project | MIT | 900 ringing tones placed by our own rule and 28 set to pitches measured on the original; how loud and how long the tones are at each pitch follows the original's outline in steps of a twelfth of an octave; a short click and faint noise; level set in 11 bands over time |
| `cowbell` | our synthesis | this project | MIT | 5 decaying tones (517, 485, 1050, 3080, 2304 Hz) and 7 bands of noise; level of the whole set in 11 bands over time |
| `cowbell` | our synthesis | this project | MIT | 3 bands of noise |
| `tom` | our synthesis | this project | MIT | 3 decaying tones (149, 758, 288 Hz) and 7 bands of noise; the tones fall in pitch as the original does |
| `tom` | our synthesis | this project | MIT | 3 bands of noise |
| `conga-high` | our synthesis | this project | MIT | 6 decaying tones (445, 547, 1570, 811, 1208, 1104 Hz) and 4 bands of noise |
| `conga-high` | [Gogodze Phu Vol I](https://github.com/sfzinstruments/karoryfer.gogodze-phu-vol-i), [`bobobo_tenor_s_vl2_rr1.wav`](https://github.com/sfzinstruments/karoryfer.gogodze-phu-vol-i/blob/7452f62060cd3a468c78bc361d96a4dfb30879c9/Samples/bobobo/bobobo_tenor_s_vl2_rr1.wav) | Karoryfer Samples | CC0 1.0 | played at 1.78 of its speed, EQ of -15 to +20 dB, faded |
| `conga-low` | our synthesis | this project | MIT | 8 decaying tones (274, 339, 498, 962, 748, 1158, 677, 877 Hz) and 6 bands of noise |
| `conga-low` | our synthesis | this project | MIT | 3 bands of noise |
