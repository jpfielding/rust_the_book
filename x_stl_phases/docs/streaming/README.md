# Streaming · Compare two drivers

[Setup and tracks](../README.md) · [Start chapter 00](00-events.md)

Keep the offline evaluator intact. Feed it a bounded Trace at each decision. Replay the same observations twice to see when a mode command and a sensor guard disagree.

Write `x_stl_phases/src/bin/streaming.rs`. Run commands from the workspace root.

- [00 · Separate arrival from evaluation](00-events.md)
- [01 · Bound arrivals and take a trace snapshot](01-history.md)
- [02 · Select a phase with one signal](02-selector.md)
- [03 · Give each phase a guard](03-guards.md)
- [04 · Size history for a held guard](04-windows.md)
- [05 · Replay both drivers](05-replay.md)

[Completed example](complete.md)

[Further exercises](further.md)
