# Streaming — Complete program

← [05 · Replay both drivers](05-replay.md) · [Chapters](README.md) · [Further exercises](further.md) →

Use this listing to compare your implementation or replace the contents of `x_stl_phases/src/bin/streaming.rs` in a separate practice copy. Run from the workspace root.

```sh
cargo test -p x_stl_phases --bin streaming
cargo run -p x_stl_phases --bin streaming
```

## Expected replay

There are ten passing tests. Notice the timer-only decision at 6 s and the two different phases at 9 s.

```text
Selector 0s Idle Stay [("Parked", Pass)]
Selector 1s Transit Change(Transit, "mode") [("Progress", Pass)]
Selector 2s Transit Stay [("Progress", Pass)]
Selector 3s Inspecting Change(Inspecting, "mode") [("Camera", Pass), ("Settled", Warming), ("Recent pause", Warming)]
Selector 4s Inspecting Stay [("Camera", Pass), ("Settled", Warming), ("Recent pause", Warming)]
Selector 5s Inspecting Stay [("Camera", Pass), ("Settled", Fail), ("Recent pause", Fail)]
Selector 6s Inspecting Stay [("Camera", Pass), ("Settled", Pass), ("Recent pause", Pass)]
Selector 7s Idle Change(Idle, "mode") [("Parked", Pass)]
Selector 8s Transit Change(Transit, "mode") [("Progress", Pass)]
Selector 9s Transit Stay [("Progress", Pass)]
Guards 0s Idle Stay [("Parked", Pass)]
Guards 1s Transit Change(Transit, "start") [("Progress", Pass)]
Guards 2s Transit Stay [("Progress", Pass)]
Guards 3s Transit Stay [("Progress", Pass)]
Guards 4s Inspecting Change(Inspecting, "distance") [("Camera", Pass), ("Settled", Warming), ("Recent pause", Warming)]
Guards 5s Inspecting Stay [("Camera", Pass), ("Settled", Warming), ("Recent pause", Fail)]
Guards 6s Inspecting Stay [("Camera", Pass), ("Settled", Pass), ("Recent pause", Pass)]
Guards 7s Idle Change(Idle, "done") [("Parked", Pass)]
Guards 8s Transit Change(Transit, "start") [("Progress", Pass)]
Guards 9s Inspecting Change(Inspecting, "distance") [("Camera", Fail), ("Settled", Warming), ("Recent pause", Pass)]
```

<details><summary>Solution · Complete program and tests</summary>

```rust
// 00 — Independent observations and decisions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Transit,
    Inspecting,
}
use Phase::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Mode(Phase),
    Start(bool),
    Distance(u32),
    Done(bool),
    Speed(u32),
    Camera(bool),
}
use Event::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Message {
    Observe(u64, Event),
    Evaluate(u64),
}
use Message::*;

fn trip() -> Vec<Message> {
    vec![
        Observe(0, Mode(Idle)),
        Observe(0, Start(false)),
        Observe(0, Speed(0)),
        Evaluate(0),
        Observe(1, Start(true)),
        Observe(1, Distance(7)),
        Observe(1, Mode(Transit)),
        Evaluate(1),
        Observe(2, Speed(150)),
        Observe(2, Distance(4)),
        Evaluate(2),
        Observe(4, Speed(5)), // queued ahead of the next deadline
        Observe(3, Distance(2)),
        Observe(3, Camera(true)),
        Observe(3, Mode(Inspecting)),
        Evaluate(3),
        Observe(4, Distance(1)),
        Observe(4, Done(false)),
        Evaluate(4),
        Observe(5, Speed(0)),
        Observe(5, Camera(true)),
        Evaluate(5),
        Evaluate(6),
        Observe(7, Done(true)),
        Observe(7, Mode(Idle)),
        Observe(7, Speed(0)),
        Evaluate(7),
        Observe(8, Mode(Transit)),
        Observe(8, Start(true)),
        Observe(8, Distance(1)),
        Observe(8, Speed(80)),
        Evaluate(8),
        Observe(9, Distance(1)),
        Observe(9, Speed(60)),
        Observe(9, Camera(false)),
        Evaluate(9),
    ]
}

#[test]
fn decisions_have_their_own_clock() {
    let messages = trip();
    let times: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            Evaluate(t) => Some(*t),
            _ => None,
        })
        .collect();
    assert_eq!(times, (0..10).collect::<Vec<_>>());
    assert!(
        messages
            .windows(2)
            .any(|pair| pair == [Evaluate(5), Evaluate(6)])
    );
}

// 01 — One bounded queue per channel
use std::collections::VecDeque;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sample<T> {
    at: u64,
    value: T,
}
#[derive(Debug, PartialEq, Eq)]
enum Reading<T> {
    Missing,
    Stale(Sample<T>),
    Fresh(Sample<T>),
}
use Reading::*;
#[derive(Debug, PartialEq, Eq)]
enum InputError {
    Late,
    OutOfOrder,
    Full,
}

#[derive(Debug, PartialEq, Eq)]
struct Signal<T>(VecDeque<Sample<T>>);
impl<T: Copy> Signal<T> {
    fn new() -> Self {
        Self(VecDeque::new())
    }
    fn push(&mut self, at: u64, value: T, limit: usize) -> Result<(), InputError> {
        if self.0.back().is_some_and(|s| s.at >= at) {
            return Err(InputError::OutOfOrder);
        }
        if self.0.len() >= limit {
            return Err(InputError::Full);
        }
        self.0.push_back(Sample { at, value });
        Ok(())
    }
    fn prune(&mut self, cutoff: u64) {
        while self.0.get(1).is_some_and(|next| next.at <= cutoff) {
            self.0.pop_front();
        }
    }
    fn at(&self, t: u64, max_age: u64) -> Reading<T> {
        match self.0.iter().rev().find(|s| s.at <= t).copied() {
            None => Missing,
            Some(s) if t - s.at > max_age => Stale(s),
            Some(s) => Fresh(s),
        }
    }
}

const RANGE_AGE: u64 = 2;

const LIMIT: usize = LOOKBACK as usize + 2;
struct History {
    closed: Option<u64>,
    mode: Signal<Phase>,
    start: Signal<bool>,
    distance: Signal<u32>,
    done: Signal<bool>,
    speed: Signal<u32>,
    camera: Signal<bool>,
}
impl History {
    fn new() -> Self {
        Self {
            closed: None,
            mode: Signal::new(),
            start: Signal::new(),
            distance: Signal::new(),
            done: Signal::new(),
            speed: Signal::new(),
            camera: Signal::new(),
        }
    }
    fn accept(&mut self, at: u64, event: Event) -> Result<(), InputError> {
        if self.closed.is_some_and(|t| at <= t) {
            return Err(InputError::Late);
        }
        match event {
            Mode(v) => self.mode.push(at, v, LIMIT),
            Start(v) => self.start.push(at, v, LIMIT),
            Distance(v) => self.distance.push(at, v, LIMIT),
            Done(v) => self.done.push(at, v, LIMIT),
            Speed(v) => self.speed.push(at, v, LIMIT),
            Camera(v) => self.camera.push(at, v, LIMIT),
        }
    }
    fn close(&mut self, t: u64) -> Result<(), InputError> {
        if self.closed.is_some_and(|last| t <= last) {
            return Err(InputError::Late);
        }
        let cutoff = t.saturating_sub(LOOKBACK);
        self.mode.prune(cutoff);
        self.start.prune(cutoff);
        self.distance.prune(cutoff);
        self.done.prune(cutoff);
        self.speed.prune(cutoff);
        self.camera.prune(cutoff);
        self.closed = Some(t);
        Ok(())
    }
}

#[test]
fn observations_are_ordered_per_channel() -> Result<(), InputError> {
    let mut h = History::new();
    h.accept(4, Speed(5))?;
    h.accept(3, Distance(2))?;
    assert_eq!(h.accept(3, Speed(0)), Err(InputError::OutOfOrder));
    assert_eq!(h.accept(4, Speed(0)), Err(InputError::OutOfOrder));
    h.close(3)?;
    assert_eq!(h.speed.at(3, 1), Missing);
    assert_eq!(h.accept(3, Camera(true)), Err(InputError::Late));
    assert_eq!(h.close(3), Err(InputError::Late));
    h.close(6)?;
    assert!(matches!(h.speed.at(6, 1), Stale(Sample { at: 4, .. })));
    Ok(())
}

#[test]
fn preserve_an_anchor_and_reject_overflow() -> Result<(), InputError> {
    let mut h = History::new();
    for t in 0..LIMIT as u64 {
        h.accept(t, Speed(0))?;
    }
    assert_eq!(h.accept(LIMIT as u64, Speed(1)), Err(InputError::Full));
    assert_eq!(h.speed.0.len(), LIMIT);
    h.accept(0, Distance(8))?;
    h.close(6)?;
    assert_eq!(h.speed.0[0].at, 1);
    assert_eq!(h.distance.0[0].at, 0);
    h.accept(7, Speed(1))?;
    Ok(())
}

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
    calls: usize,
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
            calls: 0,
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
                let rules = active_rules(&self.h, self.visit, t, &mut self.calls);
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

// 04 — Local and continuous windows
const SLOW_SECONDS: u64 = 2;
const ENDING_SPAN: u64 = 3;
const NESTED: u64 = SLOW_SECONDS + ENDING_SPAN;
const LOOKBACK: u64 = if RANGE_AGE > NESTED {
    RANGE_AGE
} else {
    NESTED
};
fn slow_window(h: &History, t: u64, entered: u64, span: u64) -> Verdict {
    let Some(first) = t.checked_sub(
        SLOW_SECONDS
            .checked_add(span)
            .expect("fixed window spans fit u64"),
    ) else {
        return Warming;
    };
    if first < entered {
        return Warming;
    }
    let mut run = 0;
    let mut found = false;
    for second in first..=t {
        let Fresh(s) = h.speed.at(second, 1) else {
            return Unknown;
        };
        if s.value <= 10 {
            run += 1;
        } else {
            run = 0;
        }
        if run > SLOW_SECONDS {
            found = true;
        }
    }
    if found { Pass } else { Fail }
}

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

#[test]
fn timer_and_reentry() -> Result<(), InputError> {
    let mut p = Pipeline::new(guards);
    let mut reports = Vec::new();
    for m in trip() {
        if let Some(r) = p.handle(m)? {
            reports.push(r);
        }
    }
    assert_eq!(reports[5].rules[1], ("Settled", Warming));
    assert_eq!(reports[6].rules[1], ("Settled", Pass));
    assert_eq!(
        reports[9].rules,
        [
            ("Camera", Fail),
            ("Settled", Warming),
            ("Recent pause", Pass)
        ]
    );
    Ok(())
}
#[test]
fn a_gap_in_the_middle_matters() -> Result<(), InputError> {
    let mut h = History::new();
    h.accept(0, Speed(0))?;
    h.accept(3, Speed(0))?;
    h.close(3)?;
    assert_eq!(slow_window(&h, 3, 1, 0), Unknown);
    Ok(())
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

</details>
