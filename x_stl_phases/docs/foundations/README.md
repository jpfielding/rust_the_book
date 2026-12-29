# Foundations · Replay a trace

[Setup and tracks](../README.md) · [Start chapter 00](00-channels.md)

Use the familiar [STL objects](../../../x_stl_demo/src/main.rs) to build two policy sets. When the vehicle stops, replace travel checks with camera checks and keep separate results for speed and range.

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
                  ↓
report(phase, trace, t) → policies(phase)
                  ↓
       (name, margin) per formula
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
- [08 · Activate a set of named policies](08-policies.md)

[Completed example](complete.md)
