# Foundations 07 — Switch phases and replay the trip

← [06 · Measure a rule over time](06-rules.md) · [Chapters](README.md) · [Complete program](complete.md) →

**What you'll have at the end** — A two-state monitor that enters inspection at second 6 and leaves at second 8.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Keep chapters 00–06 and replace the empty `main`.

A **phase** is the current state of a finite-state automaton. A **guard** is the condition for taking an edge. This machine has two states and makes at most one change for each accepted frame.

| Current phase | Evidence | Next phase |
|---|---|---|
| Transit | Distance ≤ 2 m now and speed margin ≥ 0 over the last two seconds | Inspecting |
| Inspecting | Distance > 2 m now | Transit |
| Either | No matching edge, including missing required evidence | Stay put |

Only speed needs to hold for two seconds. A speed violation during inspection does not itself cause departure. Keep computing the margin in both phases so the replay explains each decision. The [streaming track](../streaming/README.md) takes the next step and switches the active checks too.

## 1. Own the state

Initialize `Monitor` in Transit with a history sized from `SLOW.seconds`. Give `step` ownership of one frame. Copy its time before pushing it. If the push fails, propagate the error before changing phase.

Type this outline once. Replace each `todo!()` as you work through the steps.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Transit,
    Inspecting,
}
struct Monitor {
    phase: Phase,
    history: History,
}
impl Monitor {
    fn new() -> Self { todo!() }
    fn step(&mut self, f: Frame) -> Result<(Phase, Option<i64>), OutOfOrder> { todo!() }
}

fn main() -> Result<(), OutOfOrder> { todo!() }
```

## 2. Choose one edge

Read the held distance and the speed margin after the push. Match on the old phase and distance. Use a match guard for the speed condition. Assign the chosen phase once and return it with the margin.

## 3. Replace the empty entry point

In `main`, project the speed signal, print its sample count and unit, then feed the original frames in order. Print the time, resulting phase and signed margin after each step. Use `unknown` when evidence is missing. Return `Ok(())` after the loop.

## Check your work

Add this test at file scope. Run the whole binary’s test suite from the workspace root.

```rust
#[test]
fn arrive_then_leave() -> Result<(), OutOfOrder> {
    use Phase::*;
    let mut m = Monitor::new();
    let mut phases = Vec::new();
    for f in trip().0 {
        phases.push(m.step(f)?.0);
    }
    assert_eq!(
        phases,
        [
            Transit, Transit, Transit, Transit, Transit, Inspecting, Transit
        ]
    );
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
cargo run -p x_stl_phases --bin foundations
```

The only Inspecting report is at second 6. Check that the transition back to Transit occurs at second 8.

```text
5 speed samples (cm/s)
0s  Transit  speed margin unknown
2s  Transit  speed margin -70
3s  Transit  speed margin -70
4s  Transit  speed margin -20
5s  Transit  speed margin -20
6s  Inspecting  speed margin +5
8s  Transit  speed margin -50
```

<details><summary>Hint · How does an unknown margin behave?</summary>

`margin.is_some_and(|v| v >= 0)` is false for `None`. Avoid replacing a missing margin with zero, since zero passes this rule.

</details>

<details><summary>Solution · Switch phases and replay the trip</summary>

Keep the test above. Replace only this chapter’s implementation with the following code. This includes the new `main`.

```rust
// 07 — Phases
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Transit,
    Inspecting,
}
struct Monitor {
    phase: Phase,
    history: History,
}
impl Monitor {
    fn new() -> Self {
        Self {
            phase: Phase::Transit,
            history: History::new(SLOW.seconds),
        }
    }
    fn step(&mut self, f: Frame) -> Result<(Phase, Option<i64>), OutOfOrder> {
        let now = f.at;
        self.history.push(f)?;
        let distance = self.history.at(Distance, now);
        let margin = SLOW.margin(&self.history);
        self.phase = match (self.phase, distance) {
            (Phase::Transit, Some(0..=2)) if margin.is_some_and(|m| m >= 0) => Phase::Inspecting,
            (Phase::Inspecting, Some(d)) if d > 2 => Phase::Transit,
            (current, _) => current,
        };
        Ok((self.phase, margin))
    }
}

fn main() -> Result<(), OutOfOrder> {
    let trace = trip();
    let speed = trace.signal(Speed)?;
    println!(
        "{} speed samples ({})",
        speed.samples.len(),
        speed.channel.unit()
    );
    let mut monitor = Monitor::new();
    for f in trace.0 {
        let t = f.at;
        let (phase, margin) = monitor.step(f)?;
        let value = margin.map_or_else(|| "unknown".to_owned(), |v| format!("{v:+}"));
        println!("{t}s  {phase:?}  speed margin {value}");
    }
    Ok(())
}
```

</details>

---

← [06 · Measure a rule over time](06-rules.md) · [Chapters](README.md) · [Complete program](complete.md) →
