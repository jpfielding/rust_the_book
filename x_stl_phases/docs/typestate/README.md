# Typestate · Prove each edge

[Setup and tracks](../README.md) · [Start chapter 00](00-setup.md)

Use the Streaming feed and the original Formula evaluator. Start on the surface. Follow a climb, a descent and a go-around. Compare the two tracks at chapter 02. Only the representation of legal moves changes.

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
                                  policy(phase, trace, t)
```

For takeoff, P is Surface and Q is DepartureClimb. Rust checks that the edge exists through To<Q>. The timer and the trace determine when the guard passes.

## Chapters

Write `x_stl_phases/src/bin/typestate.rs`. Run commands from the workspace root.

- [00 · Name the flight signals](00-setup.md)
- [01 · Describe targets with Formula](01-signals.md)
- [02 · Commit one legal edge](02-transitions.md)
- [03 · Confirm on a timer](03-hysteresis.md)
- [04 · Switch the active policy](04-policies.md)
- [05 · Replay the flight](05-flight.md)

[Completed example](complete.md)

[Further exercises](further.md)
