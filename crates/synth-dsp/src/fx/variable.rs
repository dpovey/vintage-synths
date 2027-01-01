//! A studio limiter of 1959 whose sound goes through valves that amplify less the further their grids are pulled down. After the circuit, solved part by part; `notes/comp-fa59.md` says where
//! each value is from, and what is a guess.
#[path = "variable_circuit.rs"]
mod circuit;
#[cfg(test)]
#[path = "variable_tests.rs"]
mod tests;
