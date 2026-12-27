# Runtime · Fly a six-phase route

[Setup and tracks](../README.md) · [Start chapter 00](00-setup.md)

Use the Streaming feed and the original Formula evaluator. Start on the surface. Follow a climb, a descent and a go-around. Compare the two tracks at chapter 02. Only the representation of legal moves changes.

## Object map

```text
flight() → Vec<Message> → run()
  ├─ Observe  → Feed::push(channel, sample)
  └─ Evaluate → Feed::close(t) → Trace
                                   │
Flight(Phase) ────▶ decide(flight, trace, t, entry)
                      └─ Flight::advance(predicate)
                           ├─ match current Phase → legal targets
                           └─ guard(target) → Formula → held()
                                   │
                                   ▼
                            updated Flight
                                   │ phase()
                                   ▼
                    policy(phase, trace, t)
                      ├─ point() → active speed margin
                      └─ held()  → standing speed margin
```

At second 13 the timer closes the trace. The three-second climb guard passes, so the departure speed limit applies on that same tick. The updated Flight becomes the input to the next decision.

## Chapters

Write `x_stl_phases/src/bin/runtime.rs`. Run commands from the workspace root.

- [00 · Name the flight signals](00-setup.md)
- [01 · Describe targets with Formula](01-signals.md)
- [02 · Commit one legal edge](02-transitions.md)
- [03 · Confirm on a timer](03-hysteresis.md)
- [04 · Switch the active policy](04-policies.md)
- [05 · Replay the flight](05-flight.md)

[Completed example](complete.md)

[Further exercises](further.md)
