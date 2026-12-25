# Streaming — Compare two phase drivers

[All tracks](../README.md) · [Start chapter 00](00-events.md)

At 3 s a vehicle says it is inspecting. The rangefinder has reported just one near observation. Should the monitor enter inspection now or wait? Build two drivers over the same independent signals and compare their choices at each deadline.

Start with [Foundations](../foundations/README.md) if channels, source timestamps or the [Wait decision](../foundations/06-rules.md) are new to you. This lab keeps the coordinator and replaces numeric-only samples with typed queues. Every sender publishes independently. Times are normalized to integer seconds. Observations update one queue. Only the timer decides when the phase and active rules can change.

Work in `x_stl_phases/src/bin/streaming.rs`. Add each chapter’s scaffold and tests, fill in the placeholders, then open the folded solution to compare. If you already wrote the synchronized version, preserve it separately and begin this trace at chapter 00.

| Chapter | What you build |
|---|---|
| [00 · Separate observations from decisions](00-events.md) | Feed interleaved events and independent timer messages. |
| [01 · Bound each signal independently](01-history.md) | Keep fresh evidence without peeking ahead or accepting late readings. |
| [02 · Select a phase with one signal](02-selector.md) | Run the selected phase’s rule on the same decision that enters it. |
| [03 · Give each phase its own guard](03-guards.md) | Compare a declared mode with an arrival confirmed by two observations. |
| [04 · Size history for nested windows](04-windows.md) | Compare a visit-local rule with a continuous rule across re-entry. |
| [05 · Replay both drivers](05-replay.md) | Verify the work done and compare bounded history with the full trace. |

[Complete replay and folded solution](complete.md) · [Further exercises](further.md)
