# Streaming · Compare two drivers

[Setup and tracks](../README.md) · [Start chapter 00](00-events.md)

Run the same policy sets twice. A mode signal chooses the first run’s active set. Sensor guards choose the second run’s set. A standing speed check runs in both.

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
                    ↓
       report(active, trace, t, entry)
         ├─ Some → policies(phase) → two local checks
         ├─ None → skip local checks
         └─ always → speed-limit
                    ↓
             Vec<Verdict>
```

Trace the decision at second 3 through each branch. The command selects Inspecting. The sensor guard keeps Transit because the speed sample stamped 4 is still in the queue.

## Chapters

Write `x_stl_phases/src/bin/streaming.rs`. Run commands from the workspace root.

- [00 · Separate arrival from evaluation](00-events.md)
- [01 · Bound arrivals and take a trace snapshot](01-history.md)
- [02 · Select a phase with one signal](02-selector.md)
- [03 · Give each phase a guard](03-guards.md)
- [04 · Size history for a held guard](04-windows.md)
- [04b · Share policy sets across drivers](04b-policies.md)
- [05 · Replay both drivers](05-replay.md)

[Completed example](complete.md)

[Further exercises](further.md)
