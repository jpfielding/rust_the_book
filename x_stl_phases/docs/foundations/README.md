# Foundations · Replay a trace

[Setup and tracks](../README.md) · [Start chapter 00](00-channels.md)

Start with the same types and formula evaluator as [x_stl_demo](../../../x_stl_demo/src/main.rs). A rangefinder and an encoder publish at different times. By the end you will use one formula to decide when to start an inspection.

## Object map

```text
Trace
  ├─ "distance" → Signal → Vec<Sample { t, v }>
  └─ "speed"    → Signal → Vec<Sample { t, v }>
                      └─ at(t) → held value

ready() → Formula::And [distance < 3, speed < 1]
              │
              ▼
evaluate_along(formula, trace, times)
  └─ Formula::robustness(trace, t) → margin at each t
              │
              ▼
       Signal of margins
              │ for each sample
              ▼
advance(current phase, margin) → next Phase
```

Follow the speed reading through the diagram. At second 3 the speed margin is −3. At second 4 it rises to +1, and the machine enters Inspecting.

## Chapters

Write `x_stl_phases/src/bin/foundations.rs`. Run commands from the workspace root.

- [00 · Name the channels](00-channels.md)
- [01 · Stamp one measurement](01-samples.md)
- [02 · Look up a held value](02-signals.md)
- [03 · Join independent signals by name](03-trace.md)
- [04 · Find the decision times](04-history.md)
- [05 · Build a guard as a formula](05-lookup.md)
- [06 · Compute robustness](06-rules.md)
- [07 · Make the first transition](07-phases.md)

[Completed example](complete.md)
