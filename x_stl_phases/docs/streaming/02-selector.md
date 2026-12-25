# Streaming 02 — Select a phase with one signal

← [01 · Bound each signal independently](01-history.md) · [Chapters](README.md) · [03 · Give each phase its own guard](03-guards.md) →

**Goal** — Run the selected phase’s rule on the same decision that enters it.

Work in `x_stl_phases/src/bin/streaming.rs`. Keep the earlier tests and apply the edits below.

## 1. Define the driver's contract

Keep both earlier chapters. `Driver` is a function pointer. Every driver borrows the same history shape, receives a copy of the current visit and decides once at the deadline. Start in Idle at second 0. A selector reads only `mode`, fresh through age 3. Change to any different reported phase with reason `"mode"`, stay on a repeat and wait when evidence is stale or missing. A repeated mode keeps the original entry time.

## 2. Dispatch one active rule

Write `check` to apply its predicate only to Fresh evidence. Missing and stale evidence produce Unknown. Match on the active phase in `base_rule` and return its exact name and verdict.

| Phase | Rule | Predicate | Maximum age |
|---|---|---|---:|
| Idle | Parked | Speed equals 0 | 1 s |
| Transit | Progress | Distance below 10 m | RANGE_AGE (2 s) |
| Inspecting | Camera | Camera is ready | 2 s |

## 3. Connect the pipeline

Create `Pipeline::new` with a driver, a visit and empty history. In `handle`, accept an observation and return `Ok(None)`. For a timer, close the deadline with `?` before changing the visit. Remember the source phase, call `(self.driver)` once, then commit a Change. Put the destination’s `base_rule` in a one-element vector. A Wait keeps the old phase and its rule active. Return an owned report with the source, decision and resulting visit. A rejected deadline must leave the visit untouched.

## Write the code

Add the following items at file scope, replacing the items identified above. Fill each `todo!()` yourself.

```rust
// 02 — One mode signal and a shared pipeline
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Visit {
    phase: Phase,
    entered: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Wait,
    Stay,
    Change(Phase, &'static str),
}
use Decision::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Pass,
    Fail,
    Unknown,
    Warming,
}
use Verdict::*;
type Rule = (&'static str, Verdict);
#[derive(Debug, PartialEq, Eq)]
struct Report {
    at: u64,
    before: Phase,
    visit: Visit,
    decision: Decision,
    rules: Vec<Rule>,
}
type Driver = fn(&History, Visit, u64) -> Decision;
fn selector(h: &History, visit: Visit, t: u64) -> Decision {
    todo!()
}
fn check<T>(reading: Reading<T>, ok: impl FnOnce(T) -> bool) -> Verdict {
    todo!()
}
fn base_rule(h: &History, phase: Phase, t: u64) -> Rule {
    todo!()
}

struct Pipeline {
    h: History,
    visit: Visit,
    driver: Driver,
}
impl Pipeline {
    fn new(driver: Driver) -> Self {
        todo!()
    }
    fn handle(&mut self, m: Message) -> Result<Option<Report>, InputError> {
        todo!()
    }
}
```

## Check your work

Add these checks at file scope.

```rust
#[test]
fn mode_uses_current_evidence() -> Result<(), InputError> {
    let mut p = Pipeline::new(selector);
    assert_eq!(p.handle(Observe(1, Mode(Inspecting)))?, None);
    assert_eq!(p.handle(Evaluate(0))?.unwrap().decision, Wait);
    let r = p.handle(Evaluate(1))?.unwrap();
    assert_eq!(r.decision, Change(Inspecting, "mode"));
    assert_eq!(r.rules[0], ("Camera", Unknown));
    assert_eq!(p.handle(Evaluate(2))?.unwrap().visit.entered, 1);
    assert_eq!(p.handle(Evaluate(5))?.unwrap().decision, Wait);
    assert_eq!(p.visit.entered, 1);
    Ok(())
}
```

From the workspace root, run `cargo test -p x_stl_phases --bin streaming`. Expect 4 passing tests.

<details><summary>Hint · Where to look</summary>

Use `if let Change(phase, _) = decision` before building the rule vector.

</details>

<details><summary>Solution · Select a phase with one signal</summary>

A single owner commits the visit after the driver has finished borrowing history.

```rust
// 02 — One mode signal and a shared pipeline
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Visit {
    phase: Phase,
    entered: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Wait,
    Stay,
    Change(Phase, &'static str),
}
use Decision::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Pass,
    Fail,
    Unknown,
    Warming,
}
use Verdict::*;
type Rule = (&'static str, Verdict);
#[derive(Debug, PartialEq, Eq)]
struct Report {
    at: u64,
    before: Phase,
    visit: Visit,
    decision: Decision,
    rules: Vec<Rule>,
}
type Driver = fn(&History, Visit, u64) -> Decision;
fn selector(h: &History, visit: Visit, t: u64) -> Decision {
    match h.mode.at(t, 3) {
        Fresh(s) if s.value != visit.phase => Change(s.value, "mode"),
        Fresh(_) => Stay,
        _ => Wait,
    }
}
fn check<T>(reading: Reading<T>, ok: impl FnOnce(T) -> bool) -> Verdict {
    match reading {
        Fresh(s) => {
            if ok(s.value) {
                Pass
            } else {
                Fail
            }
        }
        _ => Unknown,
    }
}
fn base_rule(h: &History, phase: Phase, t: u64) -> Rule {
    match phase {
        Idle => ("Parked", check(h.speed.at(t, 1), |speed| speed == 0)),
        Transit => ("Progress", check(h.distance.at(t, RANGE_AGE), |d| d < 10)),
        Inspecting => ("Camera", check(h.camera.at(t, 2), |ready| ready)),
    }
}

struct Pipeline {
    h: History,
    visit: Visit,
    driver: Driver,
}
impl Pipeline {
    fn new(driver: Driver) -> Self {
        Self {
            h: History::new(),
            visit: Visit {
                phase: Idle,
                entered: 0,
            },
            driver,
        }
    }
    fn handle(&mut self, m: Message) -> Result<Option<Report>, InputError> {
        match m {
            Observe(at, event) => {
                self.h.accept(at, event)?;
                Ok(None)
            }
            Evaluate(t) => {
                self.h.close(t)?;
                let before = self.visit.phase;
                let decision = (self.driver)(&self.h, self.visit, t);
                if let Change(phase, _) = decision {
                    self.visit = Visit { phase, entered: t };
                }
                let rules = vec![base_rule(&self.h, self.visit.phase, t)];
                Ok(Some(Report {
                    at: t,
                    before,
                    visit: self.visit,
                    decision,
                    rules,
                }))
            }
        }
    }
}
```

</details>

← [01 · Bound each signal independently](01-history.md) · [Chapters](README.md) · [03 · Give each phase its own guard](03-guards.md) →
