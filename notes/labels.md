# What a panel says about a control

For whoever adds a panel, or changes how one is drawn. How it is used is in [Using the synths](../docs/using.md#on-the-panel).
[Interactive diagram](labels-flow.html) from the mouse and the hardware to the picture (download it and open it in a browser).

| What moves or points | Where the value shows | When |
|---|---|---|
| The mouse rests on a control or a jack | a small label beside it, with name and value | after 0.5 s, until the mouse leaves |
| The mouse turns, drags or scrolls it | the same label | at once, until 0.8 s after it lets go |
| A hardware control that is bound to it | its printed name gives way to the value, in amber | at once, until 0.8 s after the last move |
| The host, a patch, live control, the pitch or modulation wheel | nowhere: only the control moves | |

- **One label at most**, and any number of amber values. On a control the mouse is on or turns, the label wins.
- **The value is the panel's**, also while the hardware waits to reach it; the amber line shows where the hardware is.
- **The display keeps the patch's name.** The digital synths' displays still show the parameter being edited, as the originals do.

## For a new panel

One line: `let _own = p.own(c);` where a control starts being painted. Everything painted until the end of that block is then known
as its own. From that the label finds a place off the control and its scale, and the value finds the printed name it replaces and
the room to its neighbours. The value is made smaller or shorter to fit, and loses its unit last.
Print that a section puts over or under the middle of a control without a label counts as its name if it is part of the parameter's. A control without a name of its own gets
the value beside it.

The tests of every plug-in (`check_panel_and_presets`, `check_panel`) call `synth_panel::check::panel`, which looks at every control
in every state of the panel at three sizes. It fails if a control isn't owned, a label covers its control or leaves the panel, a value spills onto
another, or pointing changes a word elsewhere. `LIST_VALUES=1 cargo test -p polys78 --lib panel -- --nocapture` lists the
controls whose values stand beside them.

## Decisions

| Question | Chosen | Rejected, and why |
|---|---|---|
| How does the panel know that hardware moved a control? | `Surface::cc` sets one bit for the parameter; the panel takes the bits | comparing values: automation looks the same |
| How does it know where a control's name and scale are? | from what the panel has just painted | a table for each look: it would have to be kept in step with the drawing |
| Who keeps the time? | `tip.rs`, on a clock that is passed in | the window's clock: tests would have to wait |
