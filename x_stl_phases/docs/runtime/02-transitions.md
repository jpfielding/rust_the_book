# Runtime enum 02 — Classify and commit one phase

← [01 · Keep and query separate histories](01-signals.md) · [Chapters](README.md) · [03 · Confirm a change on a timer](03-hysteresis.md) →

**What you'll have at the end** — Change phase only when the coordinator closes time.

**Before you start** — Continue from [01 · Keep and query separate histories](01-signals.md).

**Where your code goes** — `x_stl_phases/src/bin/runtime.rs`. Keep the input code. Add the phase machine and its public operations.

## 1. Classify at the deadline

Define the six phases, Unknown and the four transition kinds using the [flight reference](reference.md). Give the phases numeric IDs and an `id` method. Implement `phase_guard` as a formula per phase. Use `eval_at` at the decision time. Prefer a positive margin. Keep the first zero as a fallback in the reference order. Missing evidence for one candidate does not disqualify a different candidate whose own inputs are fresh.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
enum FlightPhase {
    #[default]
    Unknown = -1,
    Surface,
    DepartureClimb,
    EnrouteClimb,
    Cruise,
    EnrouteDescent,
    TerminalApproach,
}
use FlightPhase::*;
impl FlightPhase {
    const RIBBON: [Self; 6] = [
        Surface,
        DepartureClimb,
        EnrouteClimb,
        Cruise,
        EnrouteDescent,
        TerminalApproach,
    ];
    fn id(self) -> f64 {
        self as i8 as f64
    }
}
fn phase_guard(p: FlightPhase) -> Formula { todo!() }
fn classify_phase(h: &History, t: Timestamp) -> FlightPhase { todo!() }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TransitionKind {
    Nominal,
    GoAround,
    StepClimb,
    AnomalousJump,
}
use TransitionKind::*;
fn classify_transition(a: FlightPhase, b: FlightPhase) -> TransitionKind { todo!() }
```

Run `boundaries_and_edges` below. The 30 directed pairs split into 16 legal edges and 14 unexpected jumps.

## 2. Store the visit independently of telemetry

```rust
#[derive(Default)]
struct Core {
    waiting: bool,
    history: History,
    start: Option<Timestamp>,
    entered: Option<Timestamp>,
    previous: Option<FlightPhase>,
    pending: Option<FlightPhase>,
    transitions: Vec<(Timestamp, FlightPhase, FlightPhase, TransitionKind, f64)>,
}
impl Core {
    fn now(&self) -> Timestamp { todo!() }
    fn candidate(&mut self) -> FlightPhase { todo!() }
    fn enter(&mut self, from: FlightPhase, to: FlightPhase, rho: f64) { todo!() }
    fn stamp(&mut self, p: FlightPhase) { todo!() }
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> { todo!() }
}
```

1. Read `now` from `history.closed`. The dispatcher must close time before calling these methods. Set `start` on the first decision. Clear pending on each decision and mark `waiting` when no phase can be classified.
2. For now, `evidence` evaluates the target guard just at the deadline. On entry reset `entered`. Log a transition and update `previous` only when leaving a known phase.
3. Stamp `flight_phase_id` and `flight_phase_prev_id` as two derived signals at the decision time, using −1 for no previous phase. Write them directly into the internal queues after closing time. External senders cannot publish these keys.

## 3. Commit at most one transition

```rust
#[derive(Default)]
struct PhaseAutomaton {
    core: Core,
    current: FlightPhase,
}
impl PhaseAutomaton {
    fn step(&mut self, hold: u64) { todo!() }
}
```

Classify once. Keep the current phase if the candidate is Unknown or unchanged. For a different known candidate, enter on confirmed evidence or record the pending target. Stamp after the decision. First acquisition establishes a visit without logging an edge.

## 4. Give the machine a common interface

Use `type Machine = PhaseAutomaton`. Implement `core_mut` to borrow the core, `advance_closed` to call `step` and return the machine, and `view` to return the current phase and a shared core reference. This interface also works with a move-consuming typestate machine.


## 5. Connect observation and evaluation

Implement these operations on `Machine`.

```rust
impl Machine {
    fn observe(&mut self, source: Source, s: Sample) -> Result<(), InputError> { todo!() }
    fn evaluate(&mut self, t: Timestamp, hold: u64) -> Result<(), InputError> { todo!() }
}
```

`observe` only calls `accept`. In `evaluate`, close the deadline **before** taking ownership with `std::mem::take`. Advance and put the result back. The test below supplies vertical rate at 5 before altitude at 4. Both are visible at 5, with the held GPS reading from 0.

## Check your work

Add the tests below at file scope. Keep one copy of each test. Run these commands from the workspace root.

```rust
#[test]
fn boundaries_and_edges() {
    for (alt, r, gs, p) in [
        (10000., 250., 200., Cruise),
        (10000., 251., 200., EnrouteClimb),
        (50., 0., 40., TerminalApproach),
    ] {
        let mut h = History::default();
        for (source, value) in [(Gps, gs), (Altimeter, alt), (Variometer, r)] {
            h.accept(source, Sample { at: 0, value }).unwrap();
        }
        assert_eq!(classify_phase(&h, 0), p);
    }
    let mut counts = [0; 4];
    for a in FlightPhase::RIBBON {
        for b in FlightPhase::RIBBON {
            if a != b {
                counts[classify_transition(a, b) as usize] += 1;
            }
        }
    }
    assert_eq!(counts, [13, 1, 2, 14]);
}

#[test]
fn instant() -> Result<(), InputError> {
    let mut m = Machine::default();
    m.observe(Gps, Sample { at: 0, value: 15. })?;
    m.observe(Altimeter, Sample { at: 0, value: 0. })?;
    m.evaluate(0, 0)?;
    assert_eq!(m.view().0, Surface);
    m.observe(Variometer, Sample { at: 5, value: 900. })?;
    m.observe(Altimeter, Sample { at: 4, value: 120. })?;
    assert_eq!(m.view().0, Surface);
    m.evaluate(5, 0)?;
    let (p, c) = m.view();
    assert_eq!(p, DepartureClimb);
    assert_eq!(c.transitions.len(), 1);
    assert_eq!(c.history.get(5, "flight_phase_prev_id"), Some(0.));
    assert_eq!(c.history.get(5, "flight_phase_id"), Some(1.));
    assert_eq!(m.evaluate(5, 0), Err(InputError::Late));
    assert_eq!(m.view().0, DepartureClimb);
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin runtime
```

The phase stays Surface until evaluation at 5, when it changes exactly once. Repeating that decision returns Late.

<details><summary>Hint · What to check first</summary>

Call `close` before `mem::take` so an invalid decision cannot replace the monitor with its default.

</details>

<details><summary>Solution · Classify and commit one phase</summary>

Append this code. Chapter 03 will replace the last `impl Core` containing just `evidence`. The block includes this chapter’s tests and replaces its partial snippets.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
enum FlightPhase {
    #[default]
    Unknown = -1,
    Surface,
    DepartureClimb,
    EnrouteClimb,
    Cruise,
    EnrouteDescent,
    TerminalApproach,
}
use FlightPhase::*;
impl FlightPhase {
    const RIBBON: [Self; 6] = [
        Surface,
        DepartureClimb,
        EnrouteClimb,
        Cruise,
        EnrouteDescent,
        TerminalApproach,
    ];
    fn id(self) -> f64 {
        self as i8 as f64
    }
}
fn phase_guard(p: FlightPhase) -> Formula {
    let alt = |op, k| Atom("alt_baro", op, k);
    let vertical = |op, k| Atom("baro_rate", op, k);
    let airborne = Or(vec![alt(Ge, 50.), Atom("gs", Ge, 45.)]);
    And(match p {
        Surface => vec![alt(Lt, 50.), Atom("gs", Lt, 45.)],
        DepartureClimb => vec![airborne, alt(Lt, 10000.), vertical(Gt, 250.)],
        EnrouteClimb => vec![alt(Ge, 10000.), vertical(Gt, 250.)],
        Cruise => vec![alt(Ge, 10000.), vertical(Ge, -250.), vertical(Le, 250.)],
        EnrouteDescent => vec![alt(Ge, 10000.), vertical(Lt, -250.)],
        TerminalApproach => vec![airborne, alt(Lt, 10000.), vertical(Le, 250.)],
        Unknown => return Or(vec![]),
    })
}
fn classify_phase(h: &History, t: Timestamp) -> FlightPhase {
    let mut tie = Unknown;
    for p in [
        Cruise,
        EnrouteClimb,
        EnrouteDescent,
        TerminalApproach,
        DepartureClimb,
        Surface,
    ] {
        if let Some(r) = eval_at(&phase_guard(p), h, t, t) {
            if r > 0. {
                return p;
            }
            if r == 0. && tie == Unknown {
                tie = p
            }
        }
    }
    tie
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TransitionKind {
    Nominal,
    GoAround,
    StepClimb,
    AnomalousJump,
}
use TransitionKind::*;
fn classify_transition(a: FlightPhase, b: FlightPhase) -> TransitionKind {
    match (a, b) {
        (TerminalApproach, DepartureClimb) => GoAround,
        (EnrouteDescent, EnrouteClimb | Cruise) => StepClimb,
        (Unknown, _)
        | (_, Unknown)
        | (Surface, DepartureClimb | TerminalApproach)
        | (DepartureClimb, EnrouteClimb | Cruise | TerminalApproach)
        | (EnrouteClimb, Cruise | DepartureClimb | EnrouteDescent)
        | (Cruise, EnrouteDescent | EnrouteClimb)
        | (EnrouteDescent, TerminalApproach)
        | (TerminalApproach, Surface | EnrouteDescent) => Nominal,
        _ => AnomalousJump,
    }
}
#[derive(Default)]
struct Core {
    waiting: bool,
    history: History,
    start: Option<Timestamp>,
    entered: Option<Timestamp>,
    previous: Option<FlightPhase>,
    pending: Option<FlightPhase>,
    transitions: Vec<(Timestamp, FlightPhase, FlightPhase, TransitionKind, f64)>,
}
impl Core {
    fn candidate(&mut self) -> FlightPhase {
        let t = self.now();
        self.start.get_or_insert(t);
        self.pending = None;
        self.waiting = false;

        let target = classify_phase(&self.history, t);
        self.waiting = target == Unknown;
        target
    }
    fn now(&self) -> Timestamp {
        self.history.closed.expect("evaluate closes time first")
    }
    fn enter(&mut self, from: FlightPhase, to: FlightPhase, rho: f64) {
        let t = self.now();
        self.entered = Some(t);
        if from != Unknown {
            self.previous = Some(from);
            self.transitions
                .push((t, from, to, classify_transition(from, to), rho));
        }
    }
    fn stamp(&mut self, p: FlightPhase) {
        let at = self.now();
        for (name, value) in [
            ("flight_phase_id", p.id()),
            (
                "flight_phase_prev_id",
                self.previous.unwrap_or(Unknown).id(),
            ),
        ] {
            self.history
                .signals
                .entry(name)
                .or_default()
                .push_back(Sample { at, value });
        }
    }
}
#[test]
fn boundaries_and_edges() {
    for (alt, r, gs, p) in [
        (10000., 250., 200., Cruise),
        (10000., 251., 200., EnrouteClimb),
        (50., 0., 40., TerminalApproach),
    ] {
        let mut h = History::default();
        for (source, value) in [(Gps, gs), (Altimeter, alt), (Variometer, r)] {
            h.accept(source, Sample { at: 0, value }).unwrap();
        }
        assert_eq!(classify_phase(&h, 0), p);
    }
    let mut counts = [0; 4];
    for a in FlightPhase::RIBBON {
        for b in FlightPhase::RIBBON {
            if a != b {
                counts[classify_transition(a, b) as usize] += 1;
            }
        }
    }
    assert_eq!(counts, [13, 1, 2, 14]);
}
#[derive(Default)]
struct PhaseAutomaton {
    core: Core,
    current: FlightPhase,
}
impl PhaseAutomaton {
    fn step(&mut self, hold: u64) {
        let target = self.core.candidate();
        if target != self.current && target != Unknown {
            if let Some(rho) = self.core.evidence(target, hold) {
                self.core.enter(self.current, target, rho);
                self.current = target;
            } else {
                self.core.pending = Some(target);
            }
        }
        self.core.stamp(self.current);
    }
}
type Machine = PhaseAutomaton;
impl Machine {
    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }
    fn advance_closed(mut self, hold: u64) -> Self {
        self.step(hold);
        self
    }
    fn view(&self) -> (FlightPhase, &Core) {
        (self.current, &self.core)
    }
}
impl Machine {
    fn observe(&mut self, source: Source, s: Sample) -> Result<(), InputError> {
        self.core_mut().history.accept(source, s)
    }
    fn evaluate(&mut self, t: Timestamp, hold: u64) -> Result<(), InputError> {
        // Validate before moving a typed monitor out of the caller.
        self.core_mut().history.close(t)?;
        let current = std::mem::take(self);
        *self = current.advance_closed(hold);
        Ok(())
    }
}
#[test]
fn instant() -> Result<(), InputError> {
    let mut m = Machine::default();
    m.observe(Gps, Sample { at: 0, value: 15. })?;
    m.observe(Altimeter, Sample { at: 0, value: 0. })?;
    m.evaluate(0, 0)?;
    assert_eq!(m.view().0, Surface);
    m.observe(Variometer, Sample { at: 5, value: 900. })?;
    m.observe(Altimeter, Sample { at: 4, value: 120. })?;
    assert_eq!(m.view().0, Surface);
    m.evaluate(5, 0)?;
    let (p, c) = m.view();
    assert_eq!(p, DepartureClimb);
    assert_eq!(c.transitions.len(), 1);
    assert_eq!(c.history.get(5, "flight_phase_prev_id"), Some(0.));
    assert_eq!(c.history.get(5, "flight_phase_id"), Some(1.));
    assert_eq!(m.evaluate(5, 0), Err(InputError::Late));
    assert_eq!(m.view().0, DepartureClimb);
    Ok(())
}
impl Core {
    fn evidence(&self, target: FlightPhase, _hold: u64) -> Option<f64> {
        let t = self.now();
        eval_at(&phase_guard(target), &self.history, t, t)
    }
}
```

</details>

---

← [01 · Keep and query separate histories](01-signals.md) · [Chapters](README.md) · [03 · Confirm a change on a timer](03-hysteresis.md) →
