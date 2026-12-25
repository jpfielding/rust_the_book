# Streaming 03 — Give each phase its own guard

← [02 · Select a phase with one signal](02-selector.md) · [Chapters](README.md) · [04 · Size history for nested windows](04-windows.md) →

**Goal** — Compare a declared mode with an arrival confirmed by two observations.

Work in `x_stl_phases/src/bin/streaming.rs`. Keep the earlier tests and apply the edits below.

## 1. Add an alternative driver

Leave `Pipeline` alone. Write `flag` so fresh true changes phase, fresh false stays and unavailable evidence waits. Flags are levels. Only the current phase's guard runs at a deadline.

| Source | Evidence | Next phase | Reason |
|---|---|---|---|
| Idle | Start is true, age ≤ 1 s | Transit | `"start"` |
| Transit | Last two distinct distance observations are both ≤ 2 m | Inspecting | `"distance"` |
| Inspecting | Done is true, age ≤ 2 s | Idle | `"done"` |

## 2. Separate observations from held values

For Transit, walk `h.distance.0` newest first. Ignore future samples, samples before entry and samples older than `RANGE_AGE`. Stop after two eligible samples. A far reading among those examined proves Stay. If all observed candidates are near but there are fewer than two, return Wait. Two near observations prove Change. Reading one held distance twice would invent confirmation.

## 3. Predict the disagreements

At 3 s the selector runs Camera. The guards still run Progress because the distance at 2 s was 4 m. At 4 s the guard accepts the second near reading. At 8 s the machine takes only the Start edge. Its distance reading counts on the next decision. At 9 s the guards enter inspection again while the selector stays in Transit.

## Write the code

Add the following items at file scope, replacing the items identified above. Fill each `todo!()` yourself.

```rust
// 03 — One guard per phase
fn flag(reading: Reading<bool>, target: Phase, reason: &'static str) -> Decision {
    todo!()
}
fn guards(h: &History, visit: Visit, t: u64) -> Decision {
    todo!()
}
```

## Check your work

Add these checks at file scope.

```rust
#[test]
fn holding_one_near_reading_cannot_count_twice() -> Result<(), InputError> {
    let mut p = Pipeline::new(guards);
    p.handle(Observe(0, Start(true)))?;
    p.handle(Observe(0, Distance(1)))?;
    p.handle(Evaluate(0))?;
    p.handle(Observe(2, Distance(1)))?;
    assert_eq!(p.handle(Evaluate(1))?.unwrap().decision, Wait);
    let r = p.handle(Evaluate(2))?.unwrap();
    assert_eq!(r.decision, Change(Inspecting, "distance"));
    assert_eq!(r.rules[0], ("Camera", Unknown));
    Ok(())
}

#[test]
fn the_two_phase_logs_diverge() -> Result<(), InputError> {
    for (driver, expected) in [
        (
            selector as Driver,
            [
                Idle, Transit, Transit, Inspecting, Inspecting, Inspecting, Inspecting, Idle,
                Transit, Transit,
            ],
        ),
        (
            guards as Driver,
            [
                Idle, Transit, Transit, Transit, Inspecting, Inspecting, Inspecting, Idle, Transit,
                Inspecting,
            ],
        ),
    ] {
        let mut p = Pipeline::new(driver);
        let mut seen = Vec::new();
        for m in trip() {
            if let Some(r) = p.handle(m)? {
                seen.push(r.visit.phase);
            }
        }
        assert_eq!(seen, expected);
    }
    Ok(())
}
```

From the workspace root, run `cargo test -p x_stl_phases --bin streaming`. Expect 6 passing tests.

<details><summary>Hint · Where to look</summary>

Filter by time before counting observations. A future observation cannot consume one of the two slots.

</details>

<details><summary>Solution · Give each phase its own guard</summary>

The reverse traversal counts real samples and ignores queued future evidence.

```rust
// 03 — One guard per phase
fn flag(reading: Reading<bool>, target: Phase, reason: &'static str) -> Decision {
    match reading {
        Fresh(s) if s.value => Change(target, reason),
        Fresh(_) => Stay,
        _ => Wait,
    }
}
fn guards(h: &History, visit: Visit, t: u64) -> Decision {
    match visit.phase {
        Idle => flag(h.start.at(t, 1), Transit, "start"),
        Inspecting => flag(h.done.at(t, 2), Idle, "done"),
        Transit => {
            let mut recent = h
                .distance
                .0
                .iter()
                .rev()
                .filter(|s| s.at <= t && s.at >= visit.entered && t - s.at <= RANGE_AGE);
            for _ in 0..2 {
                let Some(s) = recent.next() else {
                    return Wait;
                };
                if s.value > 2 {
                    return Stay;
                }
            }
            Change(Inspecting, "distance")
        }
    }
}
```

</details>

← [02 · Select a phase with one signal](02-selector.md) · [Chapters](README.md) · [04 · Size history for nested windows](04-windows.md) →
