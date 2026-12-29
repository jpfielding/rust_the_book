# Runtime · Fly a six-phase route

[Setup and tracks](../README.md) · [Start chapter 00](00-setup.md)

Use an enum to select six flight policy sets. At takeoff, watch taxi checks retire, departure checks activate and the standing speed window continue. Compare the flight reports from both tracks.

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
                  report(phase, trace, t, entry)
                      ├─ policies(phase) → two local checks
                      └─ fleet-speed → ten-second window
                                  ↓
                           Vec<Verdict>
```

At second 13 the timer closes the trace. The three-second climb guard passes, so the departure speed limit applies on that same tick. The updated Flight becomes the input to the next decision.

## Chapters

Write `x_stl_phases/src/bin/runtime.rs`. Run commands from the workspace root.

- [00 · Name the flight signals](00-setup.md)
- [01 · Describe targets with Formula](01-signals.md)
- [02 · Commit one legal edge](02-transitions.md)
- [03 · Confirm on a timer](03-hysteresis.md)
- [04 · Activate the flight policy set](04-policies.md)
- [05 · Replay the flight](05-flight.md)

[Completed example](complete.md)

[Further exercises](further.md)
