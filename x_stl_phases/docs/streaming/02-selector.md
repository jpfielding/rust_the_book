# Streaming 02 — Switch rules with one signal

← [01 · Keep the last three frames](01-history.md) · [Chapters](README.md) · [03 · Give each phase its own guard](03-guards.md) →

**What you'll have at the end** — A mode change that runs Camera on tick 3.

**Before you start** — Continue from [01 · Keep the last three frames](01-history.md).

**Where your code goes** — `x_stl_phases/src/bin/streaming.rs`. Add the pipeline types and their methods below `History`. Run commands from the workspace root.

## 1. Follow one call to `step`

A **phase** is the current state of a finite-state automaton (FSA). A **visit** begins when you enter that state and ends when you leave. Returning to Inspecting starts a new visit even if the ring still contains samples from the previous one.

Build one synchronous operation called `step`. Give it one frame and get back one report or an input error. A loop over the [trace](00-frames.md#2-fill-in-the-trace) is your first data source. Keep the loop ignorant of the transition rules so you can swap in a live feed later.

| Stage | What you write | What passes forward |
|---|---|---|
| Ingest | Validate the tick before mutating anything. Append once to the bounded history. | A view ending at the current frame |
| Decide | Ask the selected driver for a decision using the visit at the start of the tick. | Stay, Warming, or a destination with a reason |
| Switch | Apply at most one change. Update the entry tick only when the phase changes. | The visit that owns this tick's checks |
| Evaluate | Select that phase's rules and read only the history each rule needs. | Active verdicts |
| Report | Capture the old and new phase, entry tick, reason and verdicts. | An owned result you can print or test |

The pipeline owns the ring, driver and current visit. Keep the rule definitions fixed. Switching phases can be as simple as choosing a different set of rules with a `match`. Let the decision borrow end before updating the visit.

## 2. Choose the active rule

Implement Selector first. Store the phase and the tick of entry. Append a valid frame, select the phase, record any change, then evaluate only the selected phase's rules, including the current tick. Begin with just the instantaneous rule in each row.

| Active phase | Rule | Signal read |
|---|---|---|
| Idle | Parked when speed equals 0 | speed |
| Transit | Progress when distance is strictly less than 10 | distance |
| Inspecting | Camera available when ready equals 1 | camera ready |

Return a report with tick, previous phase, active phase, entry tick, transition reason if any, and the rule IDs and outcomes actually evaluated. Inactive rules produce no verdict. In milestone 5 you’ll count calls at the point each rule runs so discarded results can’t disguise extra work.

## 3. Wire one frame through the pipeline

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Visit { phase: Phase, entered: usize }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Driver { Selector }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision { Stay, Warming, Change(Phase, &'static str) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict { Pass, Fail, Warming }
#[derive(Debug, PartialEq, Eq)]
struct Report {
    tick: usize,
    before: Phase,
    visit: Visit,
    decision: Decision,
    rules: Vec<(&'static str, Verdict)>,
}

struct Pipeline { history: History, driver: Driver, visit: Visit }

impl Pipeline {
    fn new(driver: Driver) -> Result<Self, Error> { todo!() }
    fn decide(&self) -> Decision { todo!() }
    fn evaluate(&self) -> Vec<(&'static str, Verdict)> { todo!() }
    fn step(&mut self, frame: Frame) -> Result<Report, Error> { todo!() }
}

#[test]
fn selector_switches_before_evaluation() -> Result<(), Error> {
    let mut p = Pipeline::new(Driver::Selector)?;
    let mut reports = Vec::new();
    for f in trace() { reports.push(p.step(f)?); }
    assert_eq!(reports[3].before, Phase::Transit);
    assert_eq!(reports[3].visit, Visit { phase: Phase::Inspecting, entered: 3 });
    assert_eq!(reports[3].rules.first(), Some(&("Camera", Verdict::Pass)));
    assert_eq!(reports[6].visit.entered, 3);
    Ok(())
}
```

1. Construct an Idle visit at tick 0 and a three-frame history. Keep the driver on the pipeline.
2. Write `decide`. Match on the driver and compare the newest frame's mode with the current phase. Use `Stay` for equality and `Change` with reason `"mode"` otherwise.
3. Write `evaluate`. Match the active phase and return a single named verdict using the table above. Keep Camera first when you add more rules. Both helpers run only after a successful push, so document that invariant when unwrapping `frames.back()`.
4. Write `step` last. Copy the tick and previous phase before moving the frame into `push`. Propagate errors with `?`. Save the owned decision, update the visit only on `Change`, then evaluate and assemble the report.
5. Run the selector test. If the compiler reports a moved frame, identify the last use of `frame` and move that read earlier. You can do this without cloning the frame.

## 4. Predict the first four reports

Stop at tick 3. The selector should produce this sequence even with a one-frame ring.

| Tick | Before → after | Entry tick | Only rule run |
|---|---|---|---|
| 0 | Idle → Idle | 0 | Parked passes |
| 1 | Idle → Transit | 1 | Progress passes |
| 2 | Transit → Transit | 1 | Progress passes |
| 3 | Transit → Inspecting | 3 | Camera passes |

**Test** — At tick 3 only Camera runs. At tick 6 the entry tick is still 3. At tick 7 only Parked runs. Change tick 1's mode to Inspecting in a separate test. Camera should fail immediately despite the direct jump.

**Think** — Can the rule evaluator tell which mechanism selected its phase? Should it need to?

## Check your work

```sh
cargo test -p x_stl_phases --bin streaming selector_switches_before_evaluation
```

Camera runs on entry at tick 3. Repeating Inspecting keeps that entry tick through tick 6.

## Compare your work

<details><summary>Hint 1 · Nudge</summary>

Keep the decision about where to go separate from the work of entering a phase.

</details>
<details><summary>Hint 2 · APIs</summary>

Use an exhaustive `match` on a phase enum. Try deriving `Copy`, `PartialEq` and `Debug` for small identifiers.

</details>
<details><summary>Hint 3 · Shape</summary>

A Visit holds a Phase and an entry tick. A Report owns its results so the next push can evict a frame without invalidating earlier reports.

</details>

<details><summary>Solution · Apply one decision, then evaluate</summary>

Replace the entire `impl Pipeline` and add the free function `verdict`. Keep the types and test above. Saving `before` and `tick` frees us to move the frame into the ring. The owned decision ends our borrow before we change the visit.

```rust
fn verdict(ok: bool) -> Verdict {
    if ok { Verdict::Pass } else { Verdict::Fail }
}
impl Pipeline {
    fn new(driver: Driver) -> Result<Self, Error> {
        Ok(Self {
            history: History::new(3)?,
            driver,
            visit: Visit {
                phase: Phase::Idle,
                entered: 0,
            },
        })
    }

    fn decide(&self) -> Decision {
        let f = self
            .history
            .frames
            .back()
            .expect("step just accepted a frame");
        match self.driver {
            Driver::Selector if f.mode != self.visit.phase => Decision::Change(f.mode, "mode"),
            Driver::Selector => Decision::Stay,
        }
    }

    fn evaluate(&self) -> Vec<(&'static str, Verdict)> {
        let f = self
            .history
            .frames
            .back()
            .expect("step just accepted a frame");
        match self.visit.phase {
            Phase::Idle => vec![("Parked", verdict(f.speed == 0))],
            Phase::Transit => vec![("Progress", verdict(f.distance < 10))],
            Phase::Inspecting => vec![("Camera", verdict(f.camera_ready))],
        }
    }

    fn step(&mut self, frame: Frame) -> Result<Report, Error> {
        let tick = frame.tick;
        let before = self.visit.phase;
        self.history.push(frame)?;
        let decision = self.decide();
        if let Decision::Change(phase, _) = decision {
            self.visit = Visit {
                phase,
                entered: tick,
            };
        }
        Ok(Report {
            tick,
            before,
            visit: self.visit,
            decision,
            rules: self.evaluate(),
        })
    }
}
```

</details>

---

← [01 · Keep the last three frames](01-history.md) · [Chapters](README.md) · [03 · Give each phase its own guard](03-guards.md) →
