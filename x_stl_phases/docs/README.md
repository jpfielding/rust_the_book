# Build a signal-driven phase monitor

**[Start with channels →](foundations/00-channels.md)**

Start with one speed reading and build a monitor that waits for two seconds of slow movement. Then compare two ways to detect arrival in the streaming lab.

A vehicle reports that it has arrived. Its distance sensor has only one near reading. Should the monitor switch to inspection rules now or wait? Write both versions, then follow an aircraft through takeoff, cruise and landing.

| Approach | Start here | What you build |
|---|---|---|
| [Foundations](foundations/README.md) | [00 · Name the channels](foundations/00-channels.md) | Samples, signals, frames, traces, held values and a timed phase guard |
| [Streaming](streaming/README.md) | [00 · Build a ten-frame trace](streaming/00-frames.md) | A ring buffer and two ways to decide when to switch rules |
| [Runtime enum](runtime/README.md) | [00 · Set up the aircraft replay](runtime/00-setup.md) | A six-phase monitor with timed guards and policy handoffs |
| [Typestate](typestate/README.md) | [00 · Set up the aircraft replay](typestate/00-setup.md) | The same flight with legal edges checked by Rust |

## How to work through the chapters

1. Pick a track. Each uses its own binary in `x_stl_phases/src/bin/`. The aircraft tracks share a flight scenario and can be completed independently.
2. Follow the numbered edits in order. Run the checkpoint in your terminal from the workspace root. Keep earlier tests passing.
3. If you get stuck, open one hint at a time. Each coding chapter ends with a folded solution. Foundations includes a [folded final program](foundations/complete.md). For the other tracks, the [runnable examples](../README.md#examples) let you compare results without touching your work.

If you already finished streaming, start with the runtime enum. When you reach typestate you can reuse the [signal evaluator](runtime/01-signals.md) unchanged. The two implementations diverge at [chapter 02](typestate/02-transitions.md).
