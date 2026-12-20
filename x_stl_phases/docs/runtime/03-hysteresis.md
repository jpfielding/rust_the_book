# Runtime enum 03 — Wait for sustained evidence

← [02 · Classify a flight and change phase](02-transitions.md) · [Chapters](README.md) · [04 · Choose the active policies](04-policies.md) →

**What you'll have at the end** — A three-second hold that rejects a one-tick glitch.

**Before you start** — Continue from [02 · Classify a flight and change phase](02-transitions.md).

**Where your code goes** — `x_stl_phases/src/bin/runtime.rs`. Replace the body of `Core::evidence`. Keep the dispatcher. Run commands from the workspace root.

## 1. Reproduce a false departure

Replay a taxi sample at second 0, a climbing sample at 10 and another taxi sample at 11. With hold zero you see two unwanted transitions. Keep that input and change the hold to three.

## 2. Change the evidence calculation

In `Core::evidence`, read the latest timestamp. For first acquisition evaluate the current guard immediately. Otherwise wrap it in `past(hold, guard)` and call `eval_at` with the current entry timestamp as the epoch. Accept nonnegative margins only.

```rust
fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> {
    todo!()
}
```

## 3. Track a pending candidate

When evidence is absent, keep the current phase and expose the candidate in `pending`. Clear pending on the next ingest before deciding again. Confirm that a climb beginning at 20 enters at 23. A new climb guard at 24 cannot use the old visit to qualify at 26.

## 4. Add a regression test

Place this test at file scope. The folded solution includes it too. Keep one copy of each definition if you use the solution.

```rust
#[test]
fn glitch_then_liftoff() {
    let mut m = Machine::default();
    for (t, a, r, g) in [
        (0, 0., 0., 20.),
        (10, 80., 600., 120.),
        (11, 0., 0., 22.),
        (20, 120., 1200., 135.),
        (21, 220., 1400., 150.),
        (23, 500., 1500., 170.),
        (24, 10200., 1000., 260.),
        (26, 10500., 1000., 260.),
        (27, 10700., 1000., 260.),
    ] {
        m = m.feed(frame(t, a, r, g), 3);
        let (p, c) = m.view();
        assert_eq!(
            p,
            match t {
                0..=21 => Surface,
                23..=26 => DepartureClimb,
                _ => EnrouteClimb,
            }
        );
        assert_eq!(c.pending.is_some(), matches!(t, 10 | 20 | 21 | 24 | 26));
    }
    let (_, c) = m.view();
    assert_eq!(c.transitions[0].4, 90.);
    assert_eq!(c.transitions[1].4, 200.);
}
```

## Check your work

```sh
cargo test -p x_stl_phases --bin runtime
```

The glitch leaves no transition. The two confirmed margins are 90 and 200.

## Compare your work

<details><summary>Hint 1 · Reasoning</summary>

The first valid observation has no earlier visit to check.

</details>

<details><summary>Hint 2 · Rust APIs</summary>

Use `Option::filter` to keep the margin only when it reaches zero.

</details>

<details><summary>Hint 3 · Design</summary>

Keep `evidence` read-only. The caller decides whether to enter or mark the phase pending.

</details>

<details><summary>Solution · Require sustained evidence</summary>

Remove the final `impl Core` block from chapter 02 (the one defining only `evidence`). Append this replacement and test. Leave the earlier `ingest`, `enter` and `stamp` methods in place.

The current visit bounds the lookback. A zero hold still supports the earlier instantaneous test. With a three-second hold, the sample at second 20 first qualifies at second 23. The next visit starts its own clock there.

```rust
impl Core {
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> {
        let t = self.history.0.back()?.t;
        let guard = phase_guard(target);
        let Some(epoch) = self.entered else {
            return eval_at(&guard, &self.history, t, t);
        };
        eval_at(&past(hold, guard), &self.history, t, epoch).filter(|r| *r >= 0.)
    }
}
#[test]
fn glitch_then_liftoff() {
    let mut m = Machine::default();
    for (t, a, r, g) in [
        (0, 0., 0., 20.),
        (10, 80., 600., 120.),
        (11, 0., 0., 22.),
        (20, 120., 1200., 135.),
        (21, 220., 1400., 150.),
        (23, 500., 1500., 170.),
        (24, 10200., 1000., 260.),
        (26, 10500., 1000., 260.),
        (27, 10700., 1000., 260.),
    ] {
        m = m.feed(frame(t, a, r, g), 3);
        let (p, c) = m.view();
        assert_eq!(
            p,
            match t {
                0..=21 => Surface,
                23..=26 => DepartureClimb,
                _ => EnrouteClimb,
            }
        );
        assert_eq!(c.pending.is_some(), matches!(t, 10 | 20 | 21 | 24 | 26));
    }
    let (_, c) = m.view();
    assert_eq!(c.transitions[0].4, 90.);
    assert_eq!(c.transitions[1].4, 200.);
}
```

</details>

---

← [02 · Classify a flight and change phase](02-transitions.md) · [Chapters](README.md) · [04 · Choose the active policies](04-policies.md) →
