"""How many things a script does at a time: the cores that a queue gave this run in SYNTH_CORES, or six, which leaves the Mac to whoever works on it."""
import os

AT_ONCE = int(os.environ.get("SYNTH_CORES", 6))
