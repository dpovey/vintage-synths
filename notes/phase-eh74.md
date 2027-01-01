# Phase-Eh74: how it is made

Plan, 1 January 2027: a phaser based on the Electro-Harmonix Small Stone, issue J. Diagram: [phase-eh74-flow.html](phase-eh74-flow.html).

1. The circuit in ngspice, each chip with its 13 transistors: `scripts/stone_circuit.py`.
2. The chip, a CA3094, as a block of `synth-dsp` that knows nothing of this pedal, fitted to its maker's data sheet.
3. The sound path in the solver, both channels, with the feedback that COLOR switches in; the sweep as the two currents that turn it round and the curve between.
4. Tests against ngspice, then the plug-in, its manual, picture and demos.

