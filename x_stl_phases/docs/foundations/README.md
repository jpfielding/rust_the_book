# Foundations — Coordinate independent signals

[All tracks](../README.md) · [Start with channels](00-channels.md) · [Jump to independent producers](03-trace.md)

A roadside rangefinder and a vehicle’s wheel encoder publish independently. The coordinator must decide when inspection can begin. Neither sensor sends a message at the instant the decision changes.

## What you build

| Producer or clock | Message | Coordinator action |
|---|---|---|
| Rangefinder | Distance in meters at a source timestamp | Update only the distance history |
| Wheel encoder | Speed in cm/s at a source timestamp | Update only the speed history |
| Decision timer | Evaluate through a chosen time | Read the evidence needed by the active phase and decide once |

A **channel** names a quantity. A **sample** records its value at one time. A **signal** is the ordered history of one channel. A **trace** organizes those signals for one subject. They share a time coordinate, but each has its own observation times. The **coordinator** decides which signals to consult and when.

## Work through the chapters

Use `x_stl_phases/src/bin/foundations.rs`. Keep an empty `main` until chapter 07. Add the visible tests as you go. Open the hints and folded implementations after trying each step.

**Already started the frame version?** Keep chapters 00–02. [Resume at chapter 03](03-trace.md) with your existing signal. Chapter 04 converts its vector to a deque.

| Chapter | What you build | Rust practice |
|---|---|---|
| [00 · Name the channels](00-channels.md) | Name a quantity and its unit. | Enums |
| [01 · Record a sample](01-samples.md) | Distinguish an observed zero from no observation. | Option |
| [02 · Build a signal](02-signals.md) | Order samples within one channel. | Vec and Result |
| [03 · Route independent producers](03-trace.md) | Accept interleaved events without pairing their timestamps. | Routing with match |
| [04 · Bound each signal’s history](04-history.md) | Retain separate rolling histories and reject late or excess input explicitly. | VecDeque |
| [05 · Read a signal as of a decision time](05-lookup.md) | Distinguish missing, fresh and stale evidence without looking ahead. | Reverse iteration |
| [06 · Combine evidence across signals](06-rules.md) | Require a current range and two seconds of low speed for arrival. | Pattern matching and margins |
| [07 · Orchestrate phase changes](07-phases.md) | Drive a state machine with both sensor messages and timer decisions. | Message dispatch |

[Complete replay and folded solution](complete.md) · [Streaming comparison](../streaming/README.md)

The streaming lab keeps independent producers and adds typed channels, two drivers and phase-specific rules. The replay assumes normalized event times, ordered observations within each channel and an explicit decision deadline. It does not implement clock synchronization or network transport.
