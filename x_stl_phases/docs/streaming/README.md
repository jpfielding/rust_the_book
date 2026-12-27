# Streaming · Compare two drivers

[Setup and tracks](../README.md) · [Start chapter 00](00-events.md)

Keep the offline evaluator intact. Feed it a bounded Trace at each decision. Replay the same observations twice to see when a mode command and a sensor guard disagree.

## Object map

```text
Message::Observe(channel, sample)
  └─ Feed::push → one VecDeque<Sample> per channel
                          │
Message::Evaluate(t)      │
  └─ Feed::close(t) ◀─────┘
           │
           ▼
     Trace at t
       ├─ select(trace, t)         → read mode via fresh()
       └─ guarded(phase, trace, t) → test one guard via point()
                    │ choose one driver per replay
                    ▼
              Option<Phase>
                ├─ None → keep phase, skip scoring
                └─ Some → score the selected phase
                            ├─ Idle       → no rule
                            ├─ Transit    → point()
                            └─ Inspecting → held()
```

Trace the decision at second 3 through each branch. The command selects Inspecting. The sensor guard keeps Transit because the speed sample stamped 4 is still in the queue.

## Chapters

Write `x_stl_phases/src/bin/streaming.rs`. Run commands from the workspace root.

- [00 · Separate arrival from evaluation](00-events.md)
- [01 · Bound arrivals and take a trace snapshot](01-history.md)
- [02 · Select a phase with one signal](02-selector.md)
- [03 · Give each phase a guard](03-guards.md)
- [04 · Size history for a held guard](04-windows.md)
- [05 · Replay both drivers](05-replay.md)

[Completed example](complete.md)

[Further exercises](further.md)
