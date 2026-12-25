# Foundations 07 — Orchestrate phase changes

← [06 · Combine evidence across signals](06-rules.md) · [Chapters](README.md) · [Complete program](complete.md) →

**What you'll have at the end** — Drive a state machine with both sensor messages and timer decisions.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Replace the empty `main` and add the coordinator and replay.

## 1. Separate observation from decision

Give the coordinator one `History` and one phase per vehicle. Handle `Observe` by calling `accept` only. Handle `Evaluate(t)` by closing time, evaluating the current phase’s guard and applying at most one transition. The replay supplies timer messages explicitly so tests need no wall clock.

## 2. Change the dependencies when the phase changes

| Current phase | Inputs read at evaluation | When to switch |
|---|---|---|
| Transit | Fresh distance, then speed history if near | Arrival is proven |
| Inspecting | Fresh distance only | Distance exceeds 2 m |

Start in Transit. In Inspecting, keep accepting encoder updates for later visits. Silence from the encoder cannot block a distance-only departure. Missing or expired range produces `Wait`. Save the phase **after** the decision in each report.

## 3. Replay messages in this exact order

Write `trip` as a vector of individual messages. For example, the first two items are `Observe(event(Rangefinder, 0, 9))` and `Evaluate(0)`. Each row below ends with a decision. A dash means the timer fires on its own.

| Observations in arrival order, written as sender(time, value) | Evaluate | Why |
|---|---:|---|
| Rangefinder(0, 9) | 0 | Far away. Speed is irrelevant. |
| WheelEncoder(2, 30), WheelEncoder(4, 5), Rangefinder(3, 2) | 3 | Speed at 4 is in the future. Second 1 lacks coverage. |
| Rangefinder(5, 1), WheelEncoder(5, 0) | 5 | The held speed at 3 was 30. |
| — | 6 | The fast sample leaves the window. Enter inspection. |
| — | 7 | Range is still fresh. Speed has expired and is irrelevant. |
| — | 8 | Range has expired. Keep the phase and report Wait. |
| Rangefinder(9, 5) | 9 | Leave inspection using range alone. |

## 4. Replace the empty main

Iterate in arrival order. Propagate input errors with `?`. Emit a report only for `Evaluate`. Print each result as `"{t}s  {phase:?}  {decision:?}"`. Keep this loop independent of how messages arrive. A real application can feed the same coordinator from multiple adapters and a timer.

## Write the code

Add this outline at file scope and fill in each placeholder in the order described above.

```rust
// 07 — Orchestrate phases
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Transit,
    Inspecting,
}
use Phase::{Inspecting, Transit};
struct Coordinator {
    phase: Phase,
    history: History,
}
impl Coordinator {
    fn new() -> Self { todo!() }
    fn evaluate(&mut self, t: u64) -> Result<Decision, InputError> { todo!() }
}
enum Message {
    Observe(Event),
    Evaluate(u64),
}
fn trip() -> Vec<Message> { todo!() }
fn replay() -> Result<Vec<(u64, Phase, Decision)>, InputError> { todo!() }
fn main() -> Result<(), InputError> { todo!() }
```

## Check your work

Add the following at file scope. Run the commands from the workspace root.

```rust
#[test]
fn timers_and_phase_dependencies() -> Result<(), InputError> {
    use Decision::*;
    assert_eq!(
        replay()?,
        [
            (0, Transit, Stay),
            (3, Transit, Wait),
            (5, Transit, Stay),
            (6, Inspecting, Switch),
            (7, Inspecting, Stay),
            (8, Inspecting, Wait),
            (9, Transit, Switch)
        ]
    );
    Ok(())
}
#[test]
fn same_time_sources_commute() -> Result<(), InputError> {
    let a = event(Rangefinder, 5, 1);
    let b = event(WheelEncoder, 5, 0);
    for order in [[a, b], [b, a]] {
        let mut c = Coordinator::new();
        c.history.accept(event(WheelEncoder, 4, 5))?;
        for e in order {
            c.history.accept(e)?;
        }
        assert_eq!(c.evaluate(6)?, Decision::Switch);
        assert_eq!(c.evaluate(6), Err(InputError::Late));
        assert_eq!(c.phase, Inspecting);
    }
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
cargo run -p x_stl_phases --bin foundations
```

The two permutations at second 5 agree. Repeating an evaluation time fails without shifting the phase again.

<details><summary>Hint · What to watch for</summary>

Both sources can publish at second 5. Put the decision after both events and try reversing just those two observations.

</details>

<details><summary>Solution · Orchestrate phase changes</summary>

Keep the tests above. Replace this chapter’s outline with the following implementation.

```rust
// 07 — Orchestrate phases
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Transit,
    Inspecting,
}
use Phase::{Inspecting, Transit};
struct Coordinator {
    phase: Phase,
    history: History,
}
impl Coordinator {
    fn new() -> Self {
        Self {
            phase: Transit,
            history: History::new(),
        }
    }
    fn evaluate(&mut self, t: u64) -> Result<Decision, InputError> {
        self.history.close(t)?;
        let trace = &self.history.trace;
        let decision = match self.phase {
            Transit => arrival(trace, t),
            Inspecting => match trace.distance.at(t) {
                Reading::Fresh(d) if d.value > 2 => Decision::Switch,
                Reading::Fresh(_) => Decision::Stay,
                _ => Decision::Wait,
            },
        };
        if decision == Decision::Switch {
            self.phase = match self.phase {
                Transit => Inspecting,
                Inspecting => Transit,
            };
        }
        Ok(decision)
    }
}
enum Message {
    Observe(Event),
    Evaluate(u64),
}
fn trip() -> Vec<Message> {
    use Message::*;
    vec![
        Observe(event(Rangefinder, 0, 9)),
        Evaluate(0),
        Observe(event(WheelEncoder, 2, 30)),
        Observe(event(WheelEncoder, 4, 5)),
        Observe(event(Rangefinder, 3, 2)),
        Evaluate(3),
        Observe(event(Rangefinder, 5, 1)),
        Observe(event(WheelEncoder, 5, 0)),
        Evaluate(5),
        Evaluate(6),
        Evaluate(7),
        Evaluate(8),
        Observe(event(Rangefinder, 9, 5)),
        Evaluate(9),
    ]
}
fn replay() -> Result<Vec<(u64, Phase, Decision)>, InputError> {
    let mut c = Coordinator::new();
    let mut reports = Vec::new();
    for message in trip() {
        match message {
            Message::Observe(e) => c.history.accept(e)?,
            Message::Evaluate(t) => {
                let decision = c.evaluate(t)?;
                reports.push((t, c.phase, decision));
            }
        }
    }
    Ok(reports)
}
fn main() -> Result<(), InputError> {
    for (t, phase, decision) in replay()? {
        println!("{t}s  {phase:?}  {decision:?}");
    }
    Ok(())
}
```

</details>

---

← [06 · Combine evidence across signals](06-rules.md) · [Chapters](README.md) · [Complete program](complete.md) →
