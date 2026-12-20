# Streaming 05 — Replay both machines

← [04 · Size history for nested windows](04-windows.md) · [Chapters](README.md) · [Complete program](complete.md) →

**What you'll have at the end** — Twenty reports and a count of the checks each driver ran.

**Before you start** — Continue from [04 · Size history for nested windows](04-windows.md).

**Where your code goes** — `x_stl_phases/src/bin/streaming.rs`. Replace `main` and add instrumentation to the existing pipeline. Run commands from the workspace root.

## 1. Separate reads from evaluations

Print one line per tick per driver. Include guard reads and rule reads separately. At Guards tick 4 expect distance for the transition, camera readiness for Camera, and two warming temporal rules. At tick 7 expect done and speed. No inspection rule should execute at tick 7.

Start by retaining all raw frames while dispatching only active rules. Then try dropping speed samples outside Inspecting. Replay tick 9. Which fact can you no longer prove? Restore correctness by keeping speed continuously. Raw input retention, guard selection and rule execution are three separate decisions.

## 2. Connect the replay loop

Replace the empty `main` with a function returning `Result<(), Error>`. Construct one pipeline per driver before the loop. Iterate over `trace()` once. Give a clone to the first pipeline and move the original into the second. Print each report with `Debug` and return `Ok(())`. Run `cargo run -p x_stl_phases --bin streaming`. Expect 20 reports.

Add a field named `rule_calls` to `Pipeline` and initialize it to zero in `new`. Make it a test-only counter using `std::cell::Cell<usize>` on each pipeline. Increment it at the start of each rule evaluation, including a Warming result. Guard decisions are separate. If the counter lives behind `#[cfg(test)]`, apply the same attribute to its initialization and accesses. Use the same technique to record the signal names at the actual reads.

```rust
#[test]
fn only_active_rules_execute() -> Result<(), Error> {
    for (driver, expected) in [(Driver::Selector, 18), (Driver::Guards, 18)] {
        let mut p = Pipeline::new(driver)?;
        for f in trace() { p.step(f)?; }
        assert_eq!(p.rule_calls.get(), expected);
    }
    Ok(())
}
```

Each driver visits Inspecting on four ticks, so expect ten base checks plus eight additional checks. Also compare per-tick counts against the active phase. The total alone cannot detect a check executed on the wrong tick.

**Finish line**

- Compare the bounded monitor against a test-only replay that retains the entire trace. Compare reports tick by tick, including reasons and Warming.
- Repeat the ten-row input 100 times with increasing ticks. Check the ring never exceeds six and the first tick of each new visit resets local history.
- Inject a rejected frame. Check history, visit and rule counters are unchanged.
- Explain what you save by skipping inactive evaluations and what you still pay to store a complete frame.

## Check your work

```sh
cargo test -p x_stl_phases --bin streaming
cargo run -p x_stl_phases --bin streaming
```

Both drivers run 18 checks. The replay prints ten reports per driver.

## Compare your work

<details><summary>Hint 1 · Nudge</summary>

The reference replay should answer each window from the full prefix. Sharing the ring's indexing logic would hide the same bug in both versions.

</details>
<details><summary>Hint 2 · APIs</summary>

Look up `enumerate`, `cycle`, `take` and `assert_eq!`. Use the replay index as the new timestamp.

</details>
<details><summary>Hint 3 · Shape</summary>

A test fixture can own a vector of Frames and two independent monitors. A read log entry can carry tick, consumer ID and signal ID. Keep that unbounded log out of the streaming monitor.

</details>

<details><summary>Solution · Trace the work and compare replays</summary>

Replace `History`, `Pipeline`, their implementation blocks and `main`. Keep `Error`, the other types, width functions, `verdict`, `trace` and existing tests including `only_active_rules_execute`. Add the two tests below. The per-tick read logs support the printed replay. Repeated names show separate reads. The test-only counter increments before a rule starts, even if the rule needs more samples. The full-prefix test keeps 1,000 frames and reads backward, independently checking the bounded deque’s range calculation. Both paths share the rule logic, so the hand-calculated verdict tests still matter.

```rust
struct History {
    #[cfg(test)]
    full_prefix: bool,
    limit: usize,
    frames: VecDeque<Frame>,
}

impl History {
    fn new(limit: usize) -> Result<Self, Error> {
        if limit == 0 {
            return Err(Error::BadWidth);
        }
        Ok(Self {
            #[cfg(test)]
            full_prefix: false,
            limit,
            frames: VecDeque::with_capacity(limit),
        })
    }
    fn push(&mut self, frame: Frame) -> Result<(), Error> {
        let expected = match self.frames.back() {
            None => 0,
            Some(prev) => prev.tick.checked_add(1).ok_or(Error::Overflow)?,
        };
        if frame.tick != expected {
            return Err(Error::BadTick);
        }
        if self.frames.len() == self.limit {
            self.frames.pop_front();
        }
        self.frames.push_back(frame);
        Ok(())
    }
    fn last(&self, n: usize) -> Result<Option<Vec<&Frame>>, Error> {
        if n == 0 || n > self.limit {
            return Err(Error::BadWidth);
        }
        #[cfg(test)]
        if self.full_prefix {
            let mut tail: Vec<_> = self.frames.iter().rev().take(n).collect();
            if tail.len() < n {
                return Ok(None);
            }
            tail.reverse();
            return Ok(Some(tail));
        }
        let Some(start) = self.frames.len().checked_sub(n) else {
            return Ok(None);
        };
        Ok(Some(self.frames.range(start..).collect()))
    }
}
struct Pipeline {
    history: History,
    driver: Driver,
    visit: Visit,
    guard_reads: std::cell::RefCell<Vec<&'static str>>,
    rule_reads: std::cell::RefCell<Vec<&'static str>>,
    #[cfg(test)]
    rule_calls: std::cell::Cell<usize>,
}
impl Pipeline {
    fn new(driver: Driver) -> Result<Self, Error> {
        Ok(Self {
            guard_reads: Default::default(),
            rule_reads: Default::default(),
            #[cfg(test)]
            rule_calls: std::cell::Cell::new(0),
            history: History::new(required_frames()?)?,
            driver,
            visit: Visit {
                phase: Phase::Idle,
                entered: 0,
            },
        })
    }

    fn guard<T>(&self, name: &'static str, value: T) -> T {
        self.guard_reads.borrow_mut().push(name);
        value
    }
    fn read<T>(&self, name: &'static str, value: T) -> T {
        self.rule_reads.borrow_mut().push(name);
        value
    }
    fn rule(&self, name: &'static str, check: impl FnOnce() -> Verdict) -> (&'static str, Verdict) {
        #[cfg(test)]
        self.rule_calls.set(self.rule_calls.get() + 1);
        (name, check())
    }

    fn decide(&self) -> Decision {
        let f = self
            .history
            .frames
            .back()
            .expect("step just accepted a frame");
        match self.driver {
            Driver::Selector => {
                let mode = self.guard("mode", f.mode);
                if mode == self.visit.phase {
                    Decision::Stay
                } else {
                    Decision::Change(mode, "mode")
                }
            }
            Driver::Guards => match self.visit.phase {
                Phase::Idle if self.guard("start", f.start) => {
                    Decision::Change(Phase::Transit, "start")
                }
                Phase::Inspecting if self.guard("done", f.done) => {
                    Decision::Change(Phase::Idle, "done")
                }
                Phase::Transit => {
                    let Some(near) = self.history.last(NEAR).expect("NEAR fits") else {
                        return Decision::Warming;
                    };
                    if near[0].tick < self.visit.entered {
                        return Decision::Warming;
                    }
                    if near.iter().all(|x| self.guard("distance", x.distance) <= 2) {
                        Decision::Change(Phase::Inspecting, "distance")
                    } else {
                        Decision::Stay
                    }
                }
                Phase::Idle | Phase::Inspecting => Decision::Stay,
            },
        }
    }

    fn evaluate(&self) -> Vec<(&'static str, Verdict)> {
        let f = self
            .history
            .frames
            .back()
            .expect("step just accepted a frame");
        match self.visit.phase {
            Phase::Idle => vec![self.rule("Parked", || verdict(self.read("speed", f.speed) == 0))],
            Phase::Transit => vec![self.rule("Progress", || {
                verdict(self.read("distance", f.distance) < 10)
            })],
            Phase::Inspecting => vec![
                self.rule("Camera", || {
                    verdict(self.read("camera_ready", f.camera_ready))
                }),
                self.rule("Settled", || self.settled()),
                self.rule("Recent pause", || self.recent_pause()),
            ],
        }
    }

    fn settled(&self) -> Verdict {
        let Some(frames) = self.history.last(SLOW).expect("SLOW fits") else {
            return Verdict::Warming;
        };
        if frames[0].tick < self.visit.entered {
            return Verdict::Warming;
        }
        verdict(frames.iter().all(|f| self.read("speed", f.speed) <= 10))
    }

    fn recent_pause(&self) -> Verdict {
        let n = nested_width(ENDINGS, SLOW).expect("width validated at construction");
        let Some(frames) = self.history.last(n).expect("nested window fits") else {
            return Verdict::Warming;
        };
        verdict(
            frames
                .windows(SLOW)
                .any(|w| w.iter().all(|f| self.read("speed", f.speed) <= 10)),
        )
    }

    fn step(&mut self, frame: Frame) -> Result<Report, Error> {
        let tick = frame.tick;
        let before = self.visit.phase;
        self.history.push(frame)?;
        self.guard_reads.get_mut().clear();
        self.rule_reads.get_mut().clear();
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
fn main() -> Result<(), Error> {
    let mut selector = Pipeline::new(Driver::Selector)?;
    let mut guards = Pipeline::new(Driver::Guards)?;
    for f in trace() {
        for (p, frame) in [(&mut selector, f.clone()), (&mut guards, f)] {
            let r = p.step(frame)?;
            println!(
                "{:?} {r:?} guard reads={:?} rule reads={:?}",
                p.driver,
                p.guard_reads.borrow(),
                p.rule_reads.borrow()
            );
        }
    }
    Ok(())
}
#[test]
fn rejected_ticks_leave_state_intact() -> Result<(), Error> {
    let mut p = Pipeline::new(Driver::Guards)?;
    let mut frames = trace().into_iter();
    p.step(frames.next().unwrap())?;
    let visit = p.visit;
    let calls = p.rule_calls.get();
    let history = p.history.frames.clone();
    let second = frames.next().unwrap();
    assert_eq!(p.step(frames.next().unwrap()), Err(Error::BadTick));
    assert_eq!((p.visit, p.rule_calls.get()), (visit, calls));
    assert_eq!(p.history.frames, history);
    assert_eq!(p.step(second)?.visit.phase, Phase::Transit);
    Ok(())
}

#[test]
fn bounded_and_full_replay_agree() -> Result<(), Error> {
    for driver in [Driver::Selector, Driver::Guards] {
        let mut bounded = Pipeline::new(driver)?;
        let mut full = Pipeline::new(driver)?;
        full.history.limit = 1000;
        full.history.full_prefix = true;
        for (tick, mut f) in trace().into_iter().cycle().take(1000).enumerate() {
            f.tick = tick;
            let calls = bounded.rule_calls.get();
            let actual = bounded.step(f.clone())?;
            assert_eq!(actual, full.step(f)?);
            assert_eq!(full.history.frames.len(), tick + 1);
            assert!(bounded.history.frames.len() <= 6);
            let inspecting = actual.visit.phase == Phase::Inspecting;
            assert_eq!(
                bounded.rule_calls.get() - calls,
                if inspecting { 3 } else { 1 }
            );
            if inspecting && actual.visit.entered == tick {
                assert_eq!(actual.rules[1], ("Settled", Verdict::Warming));
            }
            if driver == Driver::Guards && tick == 4 {
                assert_eq!(*bounded.guard_reads.borrow(), ["distance", "distance"]);
                assert_eq!(*bounded.rule_reads.borrow(), ["camera_ready"]);
            }
        }
    }
    Ok(())
}
```

</details>

---

← [04 · Size history for nested windows](04-windows.md) · [Chapters](README.md) · [Complete program](complete.md) →
