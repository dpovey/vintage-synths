//! The organ's circuits, from the V301H's service manual. `notes/organ-vo66.md` says where each value is from.
pub mod card;
pub mod coils;
#[cfg(test)]
#[rustfmt::skip]
mod ngspice;
pub mod preamp;
mod preamp_code;
pub mod vibrato;
mod vibrato_code;
#[rustfmt::skip]
pub mod waves;
