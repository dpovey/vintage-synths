//! Damaged settings and wrong values, given to every synth: `synth_host::trials` says which.

use synth_app::synths;
use synth_host::trials;
use synth_plugin::Linked;

fn all() -> Vec<Linked> {
    synths::ALL.iter().map(|e| e.synth).collect()
}

#[test]
fn unreadable_settings_leave_the_defaults() {
    trials::unreadable_settings_leave_the_defaults(&all());
}

#[test]
fn wrong_values_become_right_ones() {
    trials::wrong_values_become_right_ones(&all());
}

#[test]
fn the_host_is_told_to_read_the_values_after_a_load() {
    trials::the_host_is_told_to_read_the_values_after_a_load(&all());
}

#[test]
fn what_is_not_a_number_changes_nothing() {
    trials::what_is_not_a_number_changes_nothing(&all());
}

// the count is there in tests, not in a release
#[cfg(debug_assertions)]
#[test]
fn nothing_slow_is_made_on_the_audio_thread() {
    trials::nothing_slow_is_made_on_the_audio_thread(&all(), synth_dsp::made::asked);
}
