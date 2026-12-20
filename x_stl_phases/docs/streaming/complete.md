# Streaming — Complete program

← [05 · Replay both machines](05-replay.md) · [Chapters](README.md) · [Further exercises](further.md)


<details><summary>Solution · All five milestones and the starter test</summary>

This is a complete replacement for `src/bin/streaming.rs`. To compare without touching your work, run `cargo test -p x_stl_phases --example streaming` and `cargo run -p x_stl_phases --example streaming` from the workspace root. The [reference example](../../examples/streaming.rs) contains the same source.

```rust
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Transit,
    Inspecting,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Frame {
    tick: usize,
    mode: Phase,
    start: bool,
    distance: u32,
    done: bool,
    speed: u32,
    camera_ready: bool,
}

fn trace() -> Vec<Frame> {
    use Phase::*;
    [
        (Idle, false, 9, false, 0, false),
        (Transit, true, 7, false, 200, false),
        (Transit, false, 4, false, 150, false),
        (Inspecting, false, 2, false, 40, true),
        (Inspecting, false, 1, false, 5, true),
        (Inspecting, false, 1, false, 0, true),
        (Inspecting, false, 1, false, 0, true),
        (Idle, false, 1, true, 0, false),
        (Transit, true, 1, false, 80, false),
        (Transit, false, 1, false, 60, false),
    ]
    .into_iter()
    .enumerate()
    .map(
        |(tick, (mode, start, distance, done, speed, camera_ready))| Frame {
            tick,
            mode,
            start,
            distance,
            done,
            speed,
            camera_ready,
        },
    )
    .collect()
}
#[derive(Debug, PartialEq, Eq)]
enum Error {
    BadWidth,
    BadTick,
    Overflow,
}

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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Visit {
    phase: Phase,
    entered: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Driver {
    Selector,
    Guards,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Stay,
    Warming,
    Change(Phase, &'static str),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Pass,
    Fail,
    Warming,
}
#[derive(Debug, PartialEq, Eq)]
struct Report {
    tick: usize,
    before: Phase,
    visit: Visit,
    decision: Decision,
    rules: Vec<(&'static str, Verdict)>,
}

fn verdict(ok: bool) -> Verdict {
    if ok { Verdict::Pass } else { Verdict::Fail }
}
const NEAR: usize = 2;
const SLOW: usize = 3;
const ENDINGS: usize = 4;

fn nested_width(outer: usize, inner: usize) -> Result<usize, Error> {
    if outer == 0 || inner == 0 {
        return Err(Error::BadWidth);
    }
    outer.checked_add(inner - 1).ok_or(Error::Overflow)
}

fn required_frames() -> Result<usize, Error> {
    if NEAR == 0 {
        return Err(Error::BadWidth);
    }
    Ok(1.max(NEAR).max(SLOW).max(nested_width(ENDINGS, SLOW)?))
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
fn first_frame() {
    let frames = trace();
    assert_eq!(frames.len(), 10);
    assert_eq!(frames[0].mode, Phase::Idle);
    assert_eq!(frames[0].tick, 0);
}

#[test]
fn ring_wraps_without_losing_order() -> Result<(), Error> {
    let mut h = History::new(3)?;
    let frames = trace();
    h.push(frames[0].clone())?;
    assert_eq!(h.last(3)?, None);
    assert_eq!(h.last(4), Err(Error::BadWidth));
    for f in &frames[1..5] {
        h.push(f.clone())?;
    }
    assert_eq!(h.push(frames[6].clone()), Err(Error::BadTick));
    let ticks: Vec<_> = h.last(3)?.unwrap().iter().map(|f| f.tick).collect();
    assert_eq!(ticks, [2, 3, 4]);
    Ok(())
}

#[test]
fn limit_one_and_invalid_widths() -> Result<(), Error> {
    assert!(matches!(History::new(0), Err(Error::BadWidth)));
    let mut h = History::new(1)?;
    assert_eq!(h.last(0), Err(Error::BadWidth));
    for f in trace() {
        let t = f.tick;
        h.push(f)?;
        assert_eq!(h.frames.len(), 1);
        assert_eq!(h.last(1)?.unwrap()[0].tick, t);
    }
    Ok(())
}

#[test]
fn selector_switches_before_evaluation() -> Result<(), Error> {
    let mut p = Pipeline::new(Driver::Selector)?;
    let mut reports = Vec::new();
    for f in trace() {
        reports.push(p.step(f)?);
    }
    assert_eq!(reports[3].before, Phase::Transit);
    assert_eq!(
        reports[3].visit,
        Visit {
            phase: Phase::Inspecting,
            entered: 3
        }
    );
    assert_eq!(reports[3].rules.first(), Some(&("Camera", Verdict::Pass)));
    assert_eq!(reports[6].visit.entered, 3);
    Ok(())
}

#[test]
fn guards_use_the_source_phase_once() -> Result<(), Error> {
    let mut p = Pipeline::new(Driver::Guards)?;
    let mut frames = trace();
    frames[4].done = true;
    for f in frames.into_iter().take(5) {
        let r = p.step(f)?;
        if r.tick == 3 {
            assert_eq!(r.visit.phase, Phase::Transit);
        }
        if r.tick == 4 {
            assert_eq!(r.decision, Decision::Change(Phase::Inspecting, "distance"));
            assert_eq!(r.visit.entered, 4);
            assert_eq!(r.visit.phase, Phase::Inspecting);
        }
    }
    Ok(())
}

#[test]
fn each_driver_ignores_the_other_controls() -> Result<(), Error> {
    use Phase::*;
    for (driver, expected) in [
        (
            Driver::Selector,
            [
                Idle, Transit, Transit, Inspecting, Inspecting, Inspecting, Inspecting, Idle,
                Transit, Transit,
            ],
        ),
        (
            Driver::Guards,
            [
                Idle, Transit, Transit, Transit, Inspecting, Inspecting, Inspecting, Idle, Transit,
                Inspecting,
            ],
        ),
    ] {
        let mut p = Pipeline::new(driver)?;
        for (mut f, phase) in trace().into_iter().zip(expected) {
            match driver {
                Driver::Selector => {
                    f.start = !f.start;
                    f.done = !f.done;
                }
                Driver::Guards => f.mode = Idle,
            }
            assert_eq!(p.step(f)?.visit.phase, phase);
        }
    }
    Ok(())
}

#[test]
fn reentry_separates_the_two_windows() -> Result<(), Error> {
    assert_eq!(nested_width(0, 3), Err(Error::BadWidth));
    assert_eq!(nested_width(usize::MAX, 2), Err(Error::Overflow));
    assert_eq!(required_frames()?, 6);
    let mut p = Pipeline::new(Driver::Guards)?;
    for f in trace() {
        p.step(f)?;
    }
    assert_eq!(p.visit.entered, 9);
    assert_eq!(p.settled(), Verdict::Warming);
    assert_eq!(p.recent_pause(), Verdict::Pass);
    Ok(())
}

#[test]
fn check_inspection_reports() -> Result<(), Error> {
    use Verdict::*;
    for (driver, expected) in [
        (
            Driver::Selector,
            vec![
                (3, Warming, Warming),
                (4, Warming, Warming),
                (5, Fail, Fail),
                (6, Pass, Pass),
            ],
        ),
        (
            Driver::Guards,
            vec![
                (4, Warming, Warming),
                (5, Warming, Fail),
                (6, Pass, Pass),
                (9, Warming, Pass),
            ],
        ),
    ] {
        let mut p = Pipeline::new(driver)?;
        let mut seen = Vec::new();
        for f in trace() {
            let r = p.step(f)?;
            if r.visit.phase == Phase::Inspecting {
                seen.push((r.tick, r.rules[1].1, r.rules[2].1));
            }
        }
        assert_eq!(seen, expected);
    }
    Ok(())
}

#[test]
fn only_active_rules_execute() -> Result<(), Error> {
    for (driver, expected) in [(Driver::Selector, 18), (Driver::Guards, 18)] {
        let mut p = Pipeline::new(driver)?;
        for f in trace() {
            p.step(f)?;
        }
        assert_eq!(p.rule_calls.get(), expected);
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
