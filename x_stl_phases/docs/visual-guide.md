# One trace through town

[Start coding](README.md) · [Arrival log](runtime/reference.md) · [Compare the monitors](#model)

Think of the passenger holding a clipboard. They keep recording the car’s speed as the scenery changes. When the car enters a junction, they turn to the intersection checklist. The previous readings stay on the clipboard.

These are fictional thresholds for a Rust exercise. The monitor observes reported locations. It never directs a car to move.

<a id="pipeline"></a>

## 1 · Follow one decision

```text
 0 s          2 s       4 s          6 s            8 s      10 s      12 s
 TOWN ──────▶ STOP LIGHT ──────────▶ INTERSECTION ─▶ INTERSTATE ──────▶ TOWN
 20 mph       4 mph     0 mph        8 mph          52 mph   68 mph    22 mph
              ✗ rolling ✓ stopped    ✓ clear                 ✗ speed

 Feed ═════════════════════════════════════════════════════════════════════
```

At 2 seconds the car is still moving. If we waited for it to stop before activating StopLight, we would miss the failure.

```text
  Observe(channel, Sample) ──▶ push into one ring ──▶ wait for next message
                                      │
  Evaluate(t) ───────────────────▶ close(t)
                                      ▼
                                    Trace ─────────────────────────┐
                                      │                            │
                      current phase + driver.request()             │
                                      ▼                            │
                             Route::advance                        │
                                      ▼                            │
                         committed phase → policies()              │
                                               │                   │
                            standing rule ──▶ report() ◀───────────┘
                                               ▼
                                      named verdicts
```

Only a tick requests a report. On that tick the driver and the policies borrow the **same snapshot**. The next message goes to the same feed, even if the state changed.

<a id="trace"></a>

## 2 · Where the readings live

```text
                 channel          ring contents just before 2 s
 speedometer ──▶ speed       ──▶ [0s → 20, 1s → 4]
 lamp sensor ──▶ red         ──▶ [0s → 1]
 detector    ──▶ at_light    ──▶ [0s → 0, 2s → 1]
 map matcher ──▶ zone        ──▶ [0s → 0, 2s → 1]
                                    │
                               Feed::close(2)
                                    ▼
 Trace(HashMap<String, Signal>) → Signal(Vec<Sample>) → Sample { t, v }
```

The diagram shows four of the six channels. The other two detectors are inside and highway. The map keys identify channels. Samples keep their own timestamps. Each source can publish without waiting for the others.

At 2 the latest speed is 4 mph from second 1. Zero-order hold carries that value forward. Before the first sample, [Signal::at](foundations/02-signals.md) returns None. The [live lookup](streaming/02-selector.md) also rejects samples older than 20 seconds. A reading stamped after the decision stays queued for a later tick.

<a id="drivers"></a>

## 3 · Two ways to request a phase

```text
 One signal        zone = 0       1             2              3
                          │       │             │              │
                          ▼       ▼             ▼              ▼
 Legal route             Town → StopLight → Intersection → Interstate
                          ▲                                      │
                          └──────────────────────────────────────┘
```

| Current phase | Detector that requests the next edge | Destination |
|---|---|---|
| Town | at_light > 0.5 | StopLight |
| StopLight | inside > 0.5 | Intersection |
| Intersection | highway > 0.5 | Interstate |
| Interstate | highway < 0.5 | Town |

Choose [one zone channel](streaming/02-selector.md) or [one guard per source phase](streaming/03-guards.md) for the run. A request can take only the next legal edge. A repeated, missing or skipped target leaves the last confirmed phase active. Its checks still run. This teaching model can remain out of sync after a missed edge. A real deployment would need an explicit uncertainty and recovery policy.

<a id="rules"></a>

## 4 · Switch the local checklist

| Phase | Named policies in evaluation order |
|---|---|
| Town | **town-speed** · speed < 25 |
| StopLight | **red-stop** · red < 0.5 OR speed < 0.5 |
| Intersection | **clear-entry** · red < 0.5, **crossing-speed** · speed < 15 |
| Interstate | **highway-speed** · speed < 65, **approach-speed** · speed < 70 throughout the trailing two seconds |
| Every phase | **moving-limit** · speed < 75 |

Speeds are in mph. The red flag is 1 for red and 0 for clear. Only positive margins pass. The approach check repeats at every interstate tick. The light checks describe the current snapshot, so a change entirely between decisions may go unseen.

```text
  4 s · StopLight                 6 s · Intersection
  red-stop           retires      clear-entry       +0.5
                                  crossing-speed    +7
  moving-limit       +75 ───────▶ moving-limit     +67
```

A [Policy](streaming/04b-policies.md) pairs a name with a Formula and an optional duration. An instantaneous check calls point. A window calls held. A missing rule name means inactive. A named None means evidence was missing for that rule. In this exercise point requires all leaves to be fresh, even in an OR.

**Try it.** Keep the lamp red at second 6. Does the car stay in StopLight?

<details>
<summary>Reveal the handoff</summary>

The inside detector still requests Intersection. Clear-entry becomes −0.5. Crossing-speed is still +7 and moving-limit is still +67. No failed check short-circuits another. [Replay this case](runtime/05-drive.md).

</details>

<a id="history"></a>

## 5 · See across a phase boundary

```text
 second           5       6       7       8       9      10
 speed            8 ───────────── 52 ──────────── 68 ─────
 phase                    Intersection    Interstate
 window at 8              [───────────────]  min(70−8, 70−52) = +18
 window at 10                             [───────────────]   min = +2
```

The speed sample at 5 supplies the held value at 6. Dropping it breaks the first window. The [ring](streaming/01-history.md) retains the longest lookback across all sets plus the value at its left edge. With at most one reading per second per channel, two seconds between closes and no producer lead, five slots cover three retained samples and two new arrivals. Faster or early producers need more room. Overflow is explicit.

At 10, highway-speed fails by 3 mph and approach-speed passes by 2 mph. A check changes neither the selected route nor the stored samples.

<a id="model"></a>

## 6 · How much state do we need?

```text
 Monitor
 ├─ Feed      one lifetime, all channels
 ├─ Driver    Zone or Detectors
 └─ Route     exactly one active location
      ├─ Runtime version    Phase
      └─ Typestate version  Node containing State<P>
```

**Start with the enum.** [Route::advance](runtime/02-transitions.md) has four arms and one comparison. A match selects the local formulas. The monitor needs no separate on/off flags, per-phase buffers or background tasks. The active pipeline is the set of checks selected for this tick.

**Add typestate when the compiler should reject a transition in the implementation.** The [typed version](typestate/02-transitions.md) consumes State&lt;Local&gt; to produce State&lt;Light&gt;. The bound Local: To&lt;Light&gt; permits that move. No Local: To&lt;Freeway&gt; exists. A Node enum still handles the live choice. The marker types cannot check the truth of incoming telemetry.

Both versions copy a bounded snapshot per tick and build a short list of rules. That keeps the borrowed Trace API familiar. Profile those costs before introducing shared views or cached policy sets.

[Compare the seven reports](typestate/reference.md) · [Start with channels](foundations/00-channels.md)
