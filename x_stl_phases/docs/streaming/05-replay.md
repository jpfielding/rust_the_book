# Streaming 05 — Replay both drivers

← [04 · Size history for nested windows](04-windows.md) · [Chapters](README.md) · [Complete program](complete.md) →

**Goal** — Verify the work done and compare bounded history with the full trace.

Work in `x_stl_phases/src/bin/streaming.rs`. Keep the earlier tests and apply the edits below.

## 1. Count executions at the point of dispatch

Add `calls: usize` to `Pipeline` and initialize it to zero in `new`. In `handle`, pass `&mut self.calls` as the fourth argument to `active_rules`. This borrows a different field from the history. Replace chapter 04’s `active_rules` with the one below and implement `counted`. Increment the counter before calling the closure once. Wrap each rule separately so a Warming result still counts. The driver is outside the count. The counter here measures one finite replay. A long-running application would need an overflow policy.

## 2. Drive the replay

Replace the empty `main`. Implement `replay` with a fresh pipeline for the requested driver. Loop through `trip()` in arrival order, propagate errors with `?` and collect only reports. In `main`, run selector and guards over the identical fixture. Print the driver, deadline, phase, decision and rule verdicts. Expect ten reports per driver. Four Inspecting deadlines per driver add eight checks to the ten base checks.

## 3. Test the storage policy separately

The long test sends 100 copies of the scenario with shifted timestamps. The reference stores every raw observation without pruning. It shares the driver and evaluator with the bounded version, so this comparison isolates storage errors. Keep the earlier hand-calculated tests for the rule semantics. A rejected input must preserve the visit, samples and count.

## Write the code

Add the following items at file scope, replacing the items identified above. Fill each `todo!()` yourself.

```rust
fn counted(calls: &mut usize, run: impl FnOnce() -> Rule) -> Rule {
    todo!()
}
fn active_rules(h: &History, visit: Visit, t: u64, calls: &mut usize) -> Vec<Rule> {
    todo!()
}
// 05 — Replay the same messages through both drivers
fn replay(driver: Driver) -> Result<Vec<Report>, InputError> {
    todo!()
}
fn main() -> Result<(), InputError> {
    todo!()
}
```

## Check your work

Add these checks at file scope.

```rust
#[test]
fn run_only_the_active_rules() -> Result<(), InputError> {
    for driver in [selector as Driver, guards as Driver] {
        let mut p = Pipeline::new(driver);
        for m in trip() {
            let before = p.calls;
            let expected = match p.handle(m)? {
                None => 0,
                Some(r) if r.visit.phase == Inspecting => 3,
                Some(_) => 1,
            };
            assert_eq!(p.calls - before, expected);
        }
        assert_eq!(p.calls, 18);
        let visit = p.visit;
        let speed = p.h.speed.0.clone();
        assert_eq!(p.handle(Observe(9, Speed(0))), Err(InputError::Late));
        assert_eq!(p.handle(Evaluate(9)), Err(InputError::Late));
        assert_eq!(p.calls, 18);
        assert_eq!(p.visit, visit);
        assert_eq!(p.h.speed.0, speed);
    }
    Ok(())
}
#[test]
fn bounded_histories_agree_with_full_prefixes() -> Result<(), InputError> {
    for driver in [selector as Driver, guards as Driver] {
        let mut p = Pipeline::new(driver);
        let mut all = History::new();
        let mut visit = p.visit;
        for offset in (0..1000).step_by(10) {
            for message in trip() {
                match message {
                    Observe(at, e) => {
                        let t = at + offset;
                        p.handle(Observe(t, e))?;
                        match e {
                            Mode(v) => all.mode.push(t, v, usize::MAX)?,
                            Start(v) => all.start.push(t, v, usize::MAX)?,
                            Distance(v) => all.distance.push(t, v, usize::MAX)?,
                            Done(v) => all.done.push(t, v, usize::MAX)?,
                            Speed(v) => all.speed.push(t, v, usize::MAX)?,
                            Camera(v) => all.camera.push(t, v, usize::MAX)?,
                        }
                    }
                    Evaluate(at) => {
                        let t = at + offset;
                        let before = visit.phase;
                        let decision = driver(&all, visit, t);
                        if let Change(phase, _) = decision {
                            visit = Visit { phase, entered: t };
                        }
                        let rules = active_rules(&all, visit, t, &mut 0);
                        assert_eq!(
                            p.handle(Evaluate(t))?,
                            Some(Report {
                                at: t,
                                before,
                                visit,
                                decision,
                                rules
                            })
                        );
                    }
                }
                let h = &p.h;
                assert!(
                    [
                        h.mode.0.len(),
                        h.start.0.len(),
                        h.distance.0.len(),
                        h.done.0.len(),
                        h.camera.0.len(),
                        h.speed.0.len()
                    ]
                    .into_iter()
                    .all(|n| n <= LIMIT)
                );
            }
        }
    }
    Ok(())
}
```

From the workspace root, run `cargo test -p x_stl_phases --bin streaming`. Expect 10 passing tests. Run `cargo run -p x_stl_phases --bin streaming` and compare the [full replay](complete.md).

<details><summary>Hint · Where to look</summary>

Pass the calculation itself as a closure. If you pass its result, the rule has already run.

</details>

<details><summary>Solution · Replay both drivers</summary>

Keep the field and call-site edits from step 1. The counter records every invocation, including checks waiting for data.

```rust
fn counted(calls: &mut usize, run: impl FnOnce() -> Rule) -> Rule {
    *calls += 1;
    run()
}
fn active_rules(h: &History, visit: Visit, t: u64, calls: &mut usize) -> Vec<Rule> {
    let mut rules = vec![counted(calls, || base_rule(h, visit.phase, t))];
    if visit.phase == Inspecting {
        rules.push(counted(calls, || {
            ("Settled", slow_window(h, t, visit.entered, 0))
        }));
        rules.push(counted(calls, || {
            ("Recent pause", slow_window(h, t, 0, ENDING_SPAN))
        }));
    }
    rules
}
// 05 — Replay the same messages through both drivers
fn replay(driver: Driver) -> Result<Vec<Report>, InputError> {
    let mut p = Pipeline::new(driver);
    let mut reports = Vec::new();
    for m in trip() {
        if let Some(report) = p.handle(m)? {
            reports.push(report);
        }
    }
    Ok(reports)
}
fn main() -> Result<(), InputError> {
    for (name, driver) in [
        ("Selector", selector as Driver),
        ("Guards", guards as Driver),
    ] {
        for r in replay(driver)? {
            println!(
                "{name} {}s {:?} {:?} {:?}",
                r.at, r.visit.phase, r.decision, r.rules
            );
        }
    }
    Ok(())
}
```

</details>

← [04 · Size history for nested windows](04-windows.md) · [Chapters](README.md) · [Complete program](complete.md) →
