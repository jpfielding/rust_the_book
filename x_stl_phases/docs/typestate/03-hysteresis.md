# Typestate 03 — Confirm a change on a timer

← [02 · Require proof for each legal transition](02-transitions.md) · [Chapters](README.md) · [04 · Choose policies for the visit](04-policies.md) →

**What you'll have at the end** — Reject a glitch and confirm takeoff without a new message from a sensor.

**Before you start** — Continue from [02 · Require proof for each legal transition](02-transitions.md).

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Replace only `Core::evidence` and add the new test.

## 1. Identify the single method to change

Keep `observe`, `evaluate` and the transition graph unchanged. Replace the old instantaneous `Core::evidence`. A decision with hold zero should still pass the previous test.

```rust
impl Core {
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> { todo!() }
}
```

## 2. Check the entire visit window

Use `self.now()` as the endpoint. Acquire an initial phase immediately. On later changes wrap the target guard in `past(hold, guard)` and use `entered` as the earliest allowed time. Require a nonnegative result. The timer must never borrow evidence from the preceding visit.

## 3. Predict the timer-only change

| Deadline | Evidence | Expected behavior |
|---|---|---|
| 0 | Altitude and speed indicate taxi | Acquire Surface |
| 1 | Brief climb | Pending departure |
| 2 | Back on surface | Clear pending |
| 5 | Speed and climb rate at 5, altitude at 4 | Pending departure |
| 7 | Window still includes rate zero at 4 | Stay on Surface |
| 8 | All readings cover seconds 5 through 8 | Enter DepartureClimb |
| 19 | Instrument readings expired | Retain the last visit and mark waiting |

No observation arrives after second 5. A monitor that only runs when a producer sends data would miss the transition. The exercise schedules the deadlines explicitly.

## Check your work

Add the tests below at file scope. Keep one copy of each test. Run these commands from the workspace root.

```rust
#[test]
fn timer_confirms_departure() -> Result<(), InputError> {
    let mut m = Machine::default();
    for msg in [
        reading(Gps, 0, 20.),
        reading(Altimeter, 0, 0.),
        Evaluate(0),
        reading(Variometer, 1, 700.),
        reading(Altimeter, 1, 100.),
        Evaluate(1),
        reading(Variometer, 2, 0.),
        reading(Altimeter, 2, 0.),
        Evaluate(2),
        reading(Gps, 5, 135.),
        reading(Altimeter, 4, 120.),
        reading(Variometer, 5, 1200.),
        Evaluate(5),
        Evaluate(7),
        Evaluate(8),
        Evaluate(19),
    ] {
        match msg {
            Observe(src, s) => m.observe(src, s)?,
            Evaluate(t) => {
                m.evaluate(t, 3)?;
                let (p, c) = m.view();
                assert_eq!(p, if t < 8 { Surface } else { DepartureClimb });
                assert_eq!(c.pending.is_some(), matches!(t, 1 | 5 | 7));
                assert_eq!(c.waiting, t == 19);
            }
        }
    }
    assert_eq!(m.view().1.transitions.len(), 1);
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin typestate
```

The single confirmed edge occurs at 8. At 19 the phase is still DepartureClimb and the monitor is waiting.

<details><summary>Hint · What to check first</summary>

Use the decision timestamp even when every queue ends earlier. Keep the three-second guard independent of poll count.

</details>

<details><summary>Solution · Confirm a change on a timer</summary>

Replace the final `impl Core` from chapter 02. Keep the earlier block with `candidate`, `enter` and `stamp`. The block includes this chapter’s tests and replaces its partial snippets.

```rust
impl Core {
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> {
        let t = self.now();
        let guard = phase_guard(target);
        let Some(epoch) = self.entered else {
            return eval_at(&guard, &self.history, t, t);
        };
        eval_at(&past(hold, guard), &self.history, t, epoch).filter(|r| *r >= 0.)
    }
}
#[test]
fn timer_confirms_departure() -> Result<(), InputError> {
    let mut m = Machine::default();
    for msg in [
        reading(Gps, 0, 20.),
        reading(Altimeter, 0, 0.),
        Evaluate(0),
        reading(Variometer, 1, 700.),
        reading(Altimeter, 1, 100.),
        Evaluate(1),
        reading(Variometer, 2, 0.),
        reading(Altimeter, 2, 0.),
        Evaluate(2),
        reading(Gps, 5, 135.),
        reading(Altimeter, 4, 120.),
        reading(Variometer, 5, 1200.),
        Evaluate(5),
        Evaluate(7),
        Evaluate(8),
        Evaluate(19),
    ] {
        match msg {
            Observe(src, s) => m.observe(src, s)?,
            Evaluate(t) => {
                m.evaluate(t, 3)?;
                let (p, c) = m.view();
                assert_eq!(p, if t < 8 { Surface } else { DepartureClimb });
                assert_eq!(c.pending.is_some(), matches!(t, 1 | 5 | 7));
                assert_eq!(c.waiting, t == 19);
            }
        }
    }
    assert_eq!(m.view().1.transitions.len(), 1);
    Ok(())
}
```

</details>

---

← [02 · Require proof for each legal transition](02-transitions.md) · [Chapters](README.md) · [04 · Choose policies for the visit](04-policies.md) →
