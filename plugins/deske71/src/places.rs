//! The two matrices: what each row and column is, the number printed beside it on the original, and the module it belongs to.
//! A new jack goes at the end, whatever its number, so that saved pins keep their meaning.

use synth_panel::{Module, Place};

macro_rules! places {
    ($($way:ident $id:ident $name:literal $number:literal $module:literal),* $(,)?) => {
        synth_plugin::jacks!($($way $id $name),*);
        pub const PLACES: &[Place] = &[$(Place { number: $number, module: $module }),*];
    };
}
places!(
    // signals, rows
    out out1 "Output channel 1" 69 0, out out2 "Output channel 2" 70 1, out out3 "Output channel 3" 71 2, out out4 "Output channel 4" 72 3,
    out out5 "Output channel 5" 73 4, out out6 "Output channel 6" 74 5, out out7 "Output channel 7" 75 6, out out8 "Output channel 8" 76 7,
    out key4 "Sequencer key 4" 81 8, out clock "Sequencer clock" 82 8, out noise1 "Noise 1" 83 9, out noise2 "Noise 2" 84 10,
    out osc1_sine "Oscillator 1 sine" 85 11, out osc1_ramp "Oscillator 1 ramp" 86 11, out osc2_sine "Oscillator 2 sine" 87 12,
    out osc2_ramp "Oscillator 2 ramp" 88 12, out osc3_sine "Oscillator 3 sine" 89 13, out osc3_ramp "Oscillator 3 ramp" 90 13,
    out osc4_sine "Oscillator 4 sine" 91 14, out osc4_ramp "Oscillator 4 ramp" 92 14, out osc5_sine "Oscillator 5 sine" 93 15,
    out osc5_ramp "Oscillator 5 ramp" 94 15, out osc6_sine "Oscillator 6 sine" 95 16, out osc6_ramp "Oscillator 6 ramp" 96 16,
    out osc7_square "Oscillator 7 square" 97 17, out osc7_tri "Oscillator 7 triangle" 98 17, out osc8_square "Oscillator 8 square" 99 18,
    out osc8_tri "Oscillator 8 triangle" 100 18, out osc9_square "Oscillator 9 square" 101 19, out osc9_tri "Oscillator 9 triangle" 102 19,
    out bank "Filter bank" 103 23, out filter1 "Filter 1" 104 24, out filter2 "Filter 2" 105 25, out filter3 "Filter 3" 106 26,
    out filter4 "Filter 4" 107 27, out filter5 "Filter 5" 108 28, out filter6 "Filter 6" 109 29, out filter7 "Filter 7" 110 30,
    out filter8 "Filter 8" 111 31, out env1 "Envelope 1 signal" 112 32, out env2 "Envelope 2 signal" 113 33, out env3 "Envelope 3 signal" 114 34,
    out ring1 "Ring modulator 1" 115 35, out ring2 "Ring modulator 2" 116 36, out ring3 "Ring modulator 3" 117 37,
    out reverb1 "Reverberation 1" 118 38, out reverb2 "Reverberation 2" 119 39,
    // signals, columns
    input reverb1_in "Reverberation 1 in" 1 38, input reverb2_in "Reverberation 2 in" 2 39, input ring1_a "Ring modulator 1 A" 3 35,
    input ring1_b "Ring modulator 1 B" 4 35, input ring2_a "Ring modulator 2 A" 5 36, input ring2_b "Ring modulator 2 B" 6 36,
    input ring3_a "Ring modulator 3 A" 7 37, input ring3_b "Ring modulator 3 B" 8 37, input env1_in "Envelope 1 signal in" 9 32,
    input env2_in "Envelope 2 signal in" 10 33, input env3_in "Envelope 3 signal in" 11 34, input env1_trig "Envelope 1 trigger" 12 32,
    input env2_trig "Envelope 2 trigger" 13 33, input env3_trig "Envelope 3 trigger" 14 34, input filter1_in "Filter 1 in" 15 24,
    input filter2_in "Filter 2 in" 16 25, input filter3_in "Filter 3 in" 17 26, input filter4_in "Filter 4 in" 18 27,
    input filter5_in "Filter 5 in" 19 28, input filter6_in "Filter 6 in" 20 29, input filter7_in "Filter 7 in" 21 30,
    input filter8_in "Filter 8 in" 22 31, input bank_in "Filter bank in" 23 23, input osc1_sync "Oscillator 1 sync" 24 11,
    input osc2_sync "Oscillator 2 sync" 25 12, input osc3_sync "Oscillator 3 sync" 26 13, input osc4_sync "Oscillator 4 sync" 27 14,
    input osc5_sync "Oscillator 5 sync" 28 15, input osc6_sync "Oscillator 6 sync" 29 16, input osc7_sync "Oscillator 7 sync" 30 17,
    input osc8_sync "Oscillator 8 sync" 31 18, input osc9_sync "Oscillator 9 sync" 32 19, input osc10_sync "Oscillator 10 sync" 33 20,
    input osc11_sync "Oscillator 11 sync" 34 21, input osc12_sync "Oscillator 12 sync" 35 22, input ch1 "Channel 1 in" 36 0,
    input ch2 "Channel 2 in" 37 1, input ch3 "Channel 3 in" 38 2, input ch4 "Channel 4 in" 39 3, input ch5 "Channel 5 in" 40 4,
    input ch6 "Channel 6 in" 41 5, input ch7 "Channel 7 in" 42 6, input ch8 "Channel 8 in" 43 7, input follow1_in "Envelope follower 1 in" 48 41,
    input follow2_in "Envelope follower 2 in" 49 42, input pitch_in "Pitch to voltage in" 50 50, input seq_clock "Sequencer clock in" 51 8,
    input seq_reset "Sequencer reset" 52 8, input seq_start "Sequencer start" 53 8, input seq_stop "Sequencer stop" 54 8,
    input counter "Frequency meter" 55 51, input scope_y1 "Oscilloscope Y1" 56 51, input scope_y2 "Oscilloscope Y2" 57 51,
    input scope_x "Oscilloscope X" 58 51,
    // voltages, rows
    out2 cv_out1 "Output channel 1" 69 0, out2 cv_out2 "Output channel 2" 70 1, out2 cv_out3 "Output channel 3" 71 2,
    out2 cv_out4 "Output channel 4" 72 3, out2 cv_out5 "Output channel 5" 73 4, out2 cv_out6 "Output channel 6" 74 5,
    out2 cv_out7 "Output channel 7" 75 6, out2 cv_out8 "Output channel 8" 76 7, out2 osc10_square "Oscillator 10 square" 77 20,
    out2 osc10_tri "Oscillator 10 triangle" 78 20, out2 osc11_square "Oscillator 11 square" 79 21, out2 osc11_tri "Oscillator 11 triangle" 80 21,
    out2 osc12_square "Oscillator 12 square" 81 22, out2 osc12_tri "Oscillator 12 triangle" 82 22, out2 random_key "Random key" 83 40,
    out2 random1 "Random voltage 1" 84 40, out2 random2 "Random voltage 2" 85 40, out2 follow1 "Envelope follower 1" 86 41,
    out2 follow2 "Envelope follower 2" 87 42, out2 slew1 "Slew limiter 1" 88 43, out2 slew2 "Slew limiter 2" 89 44, out2 slew3 "Slew limiter 3" 90 45,
    out2 env1_t1 "Envelope 1 trapezoid I" 91 32, out2 env1_t2 "Envelope 1 trapezoid II" 92 32, out2 env2_t1 "Envelope 2 trapezoid I" 93 33,
    out2 env2_t2 "Envelope 2 trapezoid II" 94 33, out2 env3_t1 "Envelope 3 trapezoid I" 95 34, out2 env3_t2 "Envelope 3 trapezoid II" 96 34,
    out2 seq_a "Sequencer A" 97 8, out2 seq_b "Sequencer B" 98 8, out2 seq_key1 "Sequencer key 1" 99 8, out2 seq_c "Sequencer C" 100 8,
    out2 seq_d "Sequencer D" 101 8, out2 seq_key2 "Sequencer key 2" 102 8, out2 seq_e "Sequencer E" 103 8, out2 seq_f "Sequencer F" 104 8,
    out2 seq_key3 "Sequencer key 3" 105 8, out2 seq_key4 "Sequencer key 4" 106 8, out2 seq_speed "Sequencer clock rate" 107 8,
    out2 upper_pitch "Upper keyboard pitch" 108 46, out2 upper_touch "Upper keyboard velocity" 109 46, out2 upper_gate "Upper keyboard key" 110 46,
    out2 lower_pitch "Lower keyboard pitch" 111 47, out2 lower_touch "Lower keyboard velocity" 112 47, out2 lower_gate "Lower keyboard key" 113 47,
    out2 left_y "Left joystick up" 114 48, out2 left_x "Left joystick sideways" 115 48, out2 right_y "Right joystick up" 116 49,
    out2 right_x "Right joystick sideways" 117 49, out2 pitch_out "Pitch to voltage" 118 50,
    // voltages, columns
    input2 reverb1_mix "Reverberation 1 mix" 1 38, input2 reverb2_mix "Reverberation 2 mix" 2 39, input2 env1_key "Envelope 1 key" 3 32,
    input2 env1_delay "Envelope 1 delay" 4 32, input2 env1_attack "Envelope 1 attack" 5 32, input2 env1_on "Envelope 1 on" 6 32,
    input2 env1_decay "Envelope 1 decay" 7 32, input2 env2_key "Envelope 2 key" 8 33, input2 env2_delay "Envelope 2 delay" 9 33,
    input2 env2_attack "Envelope 2 attack" 10 33, input2 env2_on "Envelope 2 on" 11 33, input2 env2_decay "Envelope 2 decay" 12 33,
    input2 env3_key "Envelope 3 key" 13 34, input2 env3_delay "Envelope 3 delay" 14 34, input2 env3_attack "Envelope 3 attack" 15 34,
    input2 env3_on "Envelope 3 on" 16 34, input2 env3_decay "Envelope 3 decay" 17 34, input2 filter1_freq "Filter 1 frequency" 18 24,
    input2 filter2_freq "Filter 2 frequency" 19 25, input2 filter3_freq "Filter 3 frequency" 20 26, input2 filter4_freq "Filter 4 frequency" 21 27,
    input2 filter5_freq "Filter 5 frequency" 22 28, input2 filter6_freq "Filter 6 frequency" 23 29, input2 filter7_freq "Filter 7 frequency" 24 30,
    input2 filter8_freq "Filter 8 frequency" 25 31, input2 osc1_freq "Oscillator 1 frequency" 26 11, input2 osc2_freq "Oscillator 2 frequency" 27 12,
    input2 osc3_freq "Oscillator 3 frequency" 28 13, input2 osc4_freq "Oscillator 4 frequency" 29 14, input2 osc5_freq "Oscillator 5 frequency" 30 15,
    input2 osc6_freq "Oscillator 6 frequency" 31 16, input2 osc7_freq "Oscillator 7 frequency" 32 17, input2 osc8_freq "Oscillator 8 frequency" 33 18,
    input2 osc9_freq "Oscillator 9 frequency" 34 19, input2 osc10_freq "Oscillator 10 frequency" 35 20,
    input2 osc11_freq "Oscillator 11 frequency" 36 21, input2 osc12_freq "Oscillator 12 frequency" 37 22, input2 cv_ch1 "Channel 1 voltage in" 38 0,
    input2 cv_ch2 "Channel 2 voltage in" 39 1, input2 cv_ch3 "Channel 3 voltage in" 40 2, input2 cv_ch4 "Channel 4 voltage in" 41 3,
    input2 level1 "Channel 1 level" 42 0, input2 level2 "Channel 2 level" 43 1, input2 level3 "Channel 3 level" 44 2,
    input2 level4 "Channel 4 level" 45 3, input2 level5 "Channel 5 level" 46 4, input2 level6 "Channel 6 level" 47 5,
    input2 level7 "Channel 7 level" 48 6, input2 level8 "Channel 8 level" 49 7, input2 slew1_in "Slew limiter 1 in" 50 43,
    input2 slew2_in "Slew limiter 2 in" 51 44, input2 slew3_in "Slew limiter 3 in" 52 45, input2 slew1_rate "Slew limiter 1 time" 53 43,
    input2 slew2_rate "Slew limiter 2 time" 54 44, input2 slew3_rate "Slew limiter 3 time" 55 45, input2 seq_ace_in "Sequencer A, C, E in" 56 8,
    input2 seq_bdf_in "Sequencer B, D, F in" 57 8, input2 seq_key_in "Sequencer key in" 58 8, input2 cv_scope "Oscilloscope Y1" 59 51,
);

/// The modules, and which of them stand together.
pub const MODULES: &[Module] = &[
    Module { name: "Output channel 1", family: 0 }, Module { name: "Output channel 2", family: 0 }, Module { name: "Output channel 3", family: 0 },
    Module { name: "Output channel 4", family: 0 }, Module { name: "Output channel 5", family: 0 }, Module { name: "Output channel 6", family: 0 },
    Module { name: "Output channel 7", family: 0 }, Module { name: "Output channel 8", family: 0 }, Module { name: "Sequencer", family: 1 },
    Module { name: "Noise 1", family: 2 }, Module { name: "Noise 2", family: 2 }, Module { name: "Oscillator 1", family: 3 },
    Module { name: "Oscillator 2", family: 3 }, Module { name: "Oscillator 3", family: 3 }, Module { name: "Oscillator 4", family: 3 },
    Module { name: "Oscillator 5", family: 3 }, Module { name: "Oscillator 6", family: 3 }, Module { name: "Oscillator 7", family: 3 },
    Module { name: "Oscillator 8", family: 3 }, Module { name: "Oscillator 9", family: 3 }, Module { name: "Oscillator 10", family: 3 },
    Module { name: "Oscillator 11", family: 3 }, Module { name: "Oscillator 12", family: 3 }, Module { name: "Filter bank", family: 4 },
    Module { name: "Filter 1", family: 5 }, Module { name: "Filter 2", family: 5 }, Module { name: "Filter 3", family: 5 },
    Module { name: "Filter 4", family: 5 }, Module { name: "Filter 5", family: 5 }, Module { name: "Filter 6", family: 5 },
    Module { name: "Filter 7", family: 5 }, Module { name: "Filter 8", family: 5 }, Module { name: "Envelope 1", family: 6 },
    Module { name: "Envelope 2", family: 6 }, Module { name: "Envelope 3", family: 6 }, Module { name: "Ring modulator 1", family: 7 },
    Module { name: "Ring modulator 2", family: 7 }, Module { name: "Ring modulator 3", family: 7 }, Module { name: "Reverberation 1", family: 8 },
    Module { name: "Reverberation 2", family: 8 }, Module { name: "Random voltages", family: 9 }, Module { name: "Envelope follower 1", family: 10 },
    Module { name: "Envelope follower 2", family: 10 }, Module { name: "Slew limiter 1", family: 11 }, Module { name: "Slew limiter 2", family: 11 },
    Module { name: "Slew limiter 3", family: 11 }, Module { name: "Upper keyboard", family: 12 }, Module { name: "Lower keyboard", family: 12 },
    Module { name: "Left joystick", family: 13 }, Module { name: "Right joystick", family: 13 }, Module { name: "Pitch to voltage", family: 14 },
    Module { name: "Oscilloscope", family: 15 },
];
// the first module of each family
pub const OUT: usize = 0;
pub const SEQUENCER: usize = 8;
pub const NOISE: usize = 9;
pub const OSC: usize = 11;
pub const BANK: usize = 23;
pub const FILTER: usize = 24;
pub const ENVELOPE: usize = 32;
pub const RING: usize = 35;
pub const REVERB: usize = 38;
pub const RANDOM: usize = 40;
pub const FOLLOWER: usize = 41;
pub const SLEW: usize = 43;
pub const KEYS: usize = 46;
pub const STICK: usize = 48;
pub const PITCH: usize = 50;
pub const SCOPE: usize = 51;
