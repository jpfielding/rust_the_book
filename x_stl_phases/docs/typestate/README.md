# Typestate — Coordinate aircraft signals

[All tracks](../README.md) · [Begin chapter 00](00-setup.md) · [Flight reference](reference.md)

The altimeter, vertical speed instrument and GPS send readings independently. Only a decision timer asks the monitor to classify the aircraft. At second 13 the aircraft enters departure climb even though the last observation arrived at 11.

A proof owns the source monitor. A legal move consumes that proof. Unexpected telemetry takes a separate path.

## Before you start

Read [Foundations 03](../foundations/03-trace.md) through [07](../foundations/07-phases.md) for the coordination model. Use one binary at `x_stl_phases/src/bin/typestate.rs`. If you already wrote the other aircraft edition, reuse chapters 00 and 01 unchanged. If you started with the older synchronized exercise, keep your formulas and phase IDs. Rebuild the input boundary starting at chapter 00.

| Chapter | What you build | Rust practice |
|---|---|---|
| [00 · Bind three independent producers](00-setup.md) | Separate incoming telemetry from requests to evaluate. | Enums and source bindings |
| [01 · Keep and query separate histories](01-signals.md) | Evaluate a speed window without borrowing future or stale readings. | VecDeque, BTreeMap, Option |
| [02 · Require proof for each legal transition](02-transitions.md) | Move an owned monitor across a legal edge only after a decision. | Sealed traits and PhantomData |
| [03 · Confirm a change on a timer](03-hysteresis.md) | Reject a glitch and confirm takeoff without a new message from a sensor. | Time windows and borrowing |
| [04 · Choose policies for the visit](04-policies.md) | Separate visit-local checks from continuous rules. | Recursive formulas and gates |
| [05 · Replay a complete flight](05-flight.md) | Print eight handoffs, a speed violation and a go-around. | Error propagation and reports |

[Folded complete program](complete.md) · [Troubleshooting and extensions](further.md)

Run `cargo test -p x_stl_phases --bin typestate` from the workspace root after each chapter. The practice binary is yours to write. The older Cargo example follows a different input contract.
