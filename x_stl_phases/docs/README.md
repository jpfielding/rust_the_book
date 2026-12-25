# Build a signal-driven phase monitor

**[Start with channels →](foundations/00-channels.md)**

A rangefinder reports at second 3. An encoder reading for second 4 has already arrived. Which values may the monitor use at 3? What makes it switch phases at 6 when both sensors are silent?

All four tracks use the same two operations. **Observe** delivers one measurement to its own signal history. **Evaluate** closes a decision time, reads the channels required by the current phase and permits at most one transition. A producer can run ahead without changing an earlier decision.

| Track | Start here | What you build |
|---|---|---|
| [Foundations](foundations/README.md) | [00 · Name the channels](foundations/00-channels.md) | Independent producers, per-signal retention, freshness and a timer |
| [Streaming](streaming/README.md) | [00 · Separate observations from decisions](streaming/00-events.md) | A single mode selector and per-phase guards over the same six signals |
| [Runtime enum](runtime/README.md) | [00 · Bind three producers](runtime/00-setup.md) | A six-phase flight monitor with timed guards and policy handoffs |
| [Typestate](typestate/README.md) | [00 · Bind three producers](typestate/00-setup.md) | The same flight with legal transitions checked by Rust |

## How to work through the chapters

1. Use a separate practice binary per track under `x_stl_phases/src/bin/`. Start with Foundations or [resume at independent producers](foundations/03-trace.md).
2. Follow each chapter’s numbered edits and run its checkpoint from the workspace root. Keep earlier tests passing. Open a hint before looking at the folded solution.
3. Compare the [complete programs](../README.md#examples). Both aircraft tracks share the first two chapters. Their transition mechanisms diverge in [chapter 02](typestate/02-transitions.md).

## Assumptions to revisit in a live system

Each coordinator owns one subject. Normalize clocks and units before routing. Within a channel the readings arrive in increasing timestamp order. Across channels they can interleave freely up to the buffer limits. A deadline rejects subsequent observations at or before that time. Choosing deadlines, handling overload and aligning clocks are separate concerns from evaluating a rule.
