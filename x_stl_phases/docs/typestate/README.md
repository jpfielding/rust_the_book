# Typestate · Prove each edge

[Setup and tracks](../README.md) · [Start chapter 00](00-setup.md)

Use typed transitions to select the same six policy sets as Runtime. At takeoff, watch taxi checks retire, departure checks activate and the standing speed window continue. Compare the flight reports from both tracks.

## Object map

```text
Flight owns a Node holding State<P> (current phase type P)

Feed::close(t) → Trace
                  │
                  ▼
decide(flight, trace, t, entry) → Flight::advance(predicate)
  │
  ├─ guard(target) → Formula → held()  checks live evidence
  │
  ├─ no passing edge → retain the current Node
  └─ passing edge    → State<P>::go(Q) → State<Q>
                           │                 │
                     requires P: To<Q>       ▼
                                      Node → Flight
                                               │ phase()
                                               ▼
                  report(phase, trace, t, entry)
                      ├─ policies(phase) → two local checks
                      └─ fleet-speed → ten-second window
                                  ↓
                           Vec<Verdict>
```

For takeoff, P is Surface and Q is DepartureClimb. Rust checks that the edge exists through To<Q>. The timer and the trace determine when the guard passes.

## Chapters

Write `x_stl_phases/src/bin/typestate.rs`. Run commands from the workspace root.

- [00 · Name the flight signals](00-setup.md)
- [01 · Describe targets with Formula](01-signals.md)
- [02 · Commit one legal edge](02-transitions.md)
- [03 · Confirm on a timer](03-hysteresis.md)
- [04 · Activate the flight policy set](04-policies.md)
- [05 · Replay the flight](05-flight.md)

[Completed example](complete.md)

[Further exercises](further.md)
