# Which policies apply right now?

[Start Foundations](foundations/README.md) · [Original STL demo](../../x_stl_demo/src/main.rs)

A vehicle switches from travel to inspection. A range of two metres is close enough to begin inspection, but the camera needs less than 1.5 metres. The machine enters Inspecting and immediately reports a failed camera check. That is the result we want.

```text
Independent samples → Signal per channel → Trace at decision time
                                             │
              mode signal OR outgoing guards ┘
                          ↓
                   committed phase
                          ↓
           policies(phase) + standing checks
                          ↓
            evaluate each against the trace
                          ↓
              one named verdict per rule
```

**A guard decides whether to move. A policy measures what is happening.** Only explicit guards or the mode signal drive transitions. At each decision, commit at most one move, retire the previous set and run the destination set immediately. Retain signal history across the handoff.

| Streaming replay | Local checks | Standing check |
|---|---|---|
| Transit at 3, sensor driver | travel-speed +1, travel-range +8 | speed-limit +4 |
| Inspecting at 3, mode driver | close-up −0.5, steady unknown | speed-limit +4 |
| Inspecting at 7, both drivers | close-up −0.5, steady +0.5 | speed-limit +8 |

A missing name means the rule was inactive. A named `None` means it ran without enough evidence. A numeric margin keeps the units of the comparison. Read each independently. The live examples use the original `Formula` tree and check availability before evaluating it.

## Choose a track

1. [Foundations](foundations/README.md) builds the STL objects and [switches two named sets](foundations/08-policies.md) over a known trace.
2. [Streaming](streaming/README.md) adds independent arrivals and [shares a policy catalog](streaming/04b-policies.md) between two drivers.
3. [Runtime](runtime/README.md) selects [six flight sets](runtime/04-policies.md) while a standing check spans transitions.
4. [Typestate](typestate/README.md) changes which transitions Rust permits and [replays the same reports](typestate/05-flight.md).

## Prepare your practice binary

From the workspace root run `cargo add chrono@0.4 -p x_stl_phases` once if chrono is missing. The demo is a separate binary crate, so its dependencies and types are local to it. Keep your existing practice work backed up before starting a fresh binary.

1. Pick a track below. Work in its own file under `x_stl_phases/src/bin/`.
2. Add each chapter’s functions and its test at file scope. Keep earlier tests. Cargo supplies the test harness until the last chapter adds main.
3. Run the chapter check before opening the solution. Each complete listing includes its starting code and tests.
