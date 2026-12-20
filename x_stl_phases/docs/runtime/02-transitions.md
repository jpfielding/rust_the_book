# Runtime enum 02 — Classify a flight and change phase

← [01 · Read a signal between samples](01-signals.md) · [Chapters](README.md) · [03 · Wait for sustained evidence](03-hysteresis.md) →

**What you'll have at the end** — A monitor that stamps the current and previous phase on each frame.

**Before you start** — Continue from [01 · Read a signal between samples](01-signals.md).

**Where your code goes** — `x_stl_phases/src/bin/runtime.rs`. Keep the evaluator. Add the flight model and state machine. Run commands from the workspace root.

## 1. Choose a candidate

Define `FlightPhase` with `Unknown = -1` and the six IDs in the [flight reference](reference.md). Implement `phase_guard` using the formulas from chapter 01. In `classify_phase`, remember the first zero margin while looking for a positive one. Test 10,000 feet at exactly 250 feet per minute before adding state.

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
```

```rust
fn phase_guard(p: FlightPhase) -> Formula { todo!() }
fn classify_phase(h: &History, t: Timestamp) -> FlightPhase { todo!() }
```

Start with Surface. Express the two comparisons as `And(vec![Atom("alt_baro", Lt, 50.), Atom("gs", Lt, 45.)])`. Build the other five before testing the boundary. At 10,000 feet and +250 feet per minute, Cruise wins the tie.

## 2. Classify edges and store one visit

Implement `classify_transition` over phase pairs. Count 30 distinct directed pairs. Then add `Core` holding history, first and entry timestamps, previous and pending phases, and a transition log. Write `ingest` to push the new frame and return a candidate. For now `evidence` evaluates just the current guard. In `enter`, record a change only when leaving a known phase. In `stamp`, write both IDs onto the newest frame.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TransitionKind {
    Nominal,
    GoAround,
    StepClimb,
    AnomalousJump,
}
use TransitionKind::*;
fn classify_transition(a: FlightPhase, b: FlightPhase) -> TransitionKind { todo!() }

#[derive(Default)]
struct Core {
    history: History,
    start: Option<Timestamp>,
    entered: Option<Timestamp>,
    previous: Option<FlightPhase>,
    pending: Option<FlightPhase>,
    transitions: Vec<(Timestamp, FlightPhase, FlightPhase, TransitionKind, f64)>,
}
impl Core {
    fn ingest(&mut self, f: SampleFrame, hold: u64) -> FlightPhase { todo!() }
    fn enter(&mut self, from: FlightPhase, to: FlightPhase, rho: f64) { todo!() }
    fn stamp(&mut self, p: FlightPhase) { todo!() }
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> { todo!() }
}
```

Keep at least `10.max(hold)` seconds of history for the upcoming rules. A missing altitude in the incoming frame gives an Unknown candidate. Keep the confirmed visit until you can classify another frame.

## 3. Commit one change

Give `PhaseAutomaton` a `current` phase and a `Core`. In `step`, ingest first. For a different known candidate, ask for evidence, commit once and finally stamp the frame. Keep the last confirmed visit when the candidate is unknown. Use a zero-second hold for the first replay.

```rust
#[derive(Default)]
struct PhaseAutomaton {
    core: Core,
    current: FlightPhase,
}
impl PhaseAutomaton {
    fn step(&mut self, f: SampleFrame, hold: u64) { todo!() }
}
```

## 4. Expose the replay interface

Alias `PhaseAutomaton` as `Machine`. Implement `feed` by taking ownership, calling `step` and returning the machine. Return the phase and a shared reference to `Core` from `view`. This lets both aircraft editions use the same replay tests.

## 5. Add a regression test

Place this test at file scope. The folded solution includes it too. Keep one copy of each definition if you use the solution.

```rust
#[test]
fn instant() {
    let m = Machine::default()
        .feed(frame(0, 0., 0., 15.), 0)
        .feed(frame(5, 120., 900., 135.), 0);
    let (p, c) = m.view();
    assert_eq!(p, DepartureClimb);
    assert_eq!(c.transitions.len(), 1);
    assert_eq!(c.history.get(sec(5), "flight_phase_prev_id"), Some(0.));
    assert_eq!(c.history.get(sec(5), "flight_phase_id"), Some(1.));
}
```

## Check your work

```sh
cargo test -p x_stl_phases --bin runtime
```

The second frame carries current ID 1 and previous ID 0. Only one transition is logged.

## Compare your work

<details><summary>Hint 1 · Reasoning</summary>

Separate initial acquisition from a transition between two known states.

</details>

<details><summary>Hint 2 · Rust APIs</summary>

Use `Default` with a `#[default]` variant for Unknown.

</details>

<details><summary>Hint 3 · Design</summary>

`Machine::feed(self, f: SampleFrame, hold: u64) -> Self` lets the replay own one machine at a time.

</details>

<details><summary>Solution · Acquire and stamp the first phase</summary>

Append this block. Pass zero seconds to reproduce instantaneous transitions. The newest observation chooses the candidate, then the machine stamps the confirmed phase. The example treats a frame without altitude as an unknown candidate and keeps any previously confirmed visit. It assumes increasing timestamps and finite input values.

The mutable automaton handles the state change. The small consuming `feed` adapter gives both editions the same test harness. Initial acquisition skips the transition log.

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
    history: History,
    start: Option<Timestamp>,
    entered: Option<Timestamp>,
    previous: Option<FlightPhase>,
    pending: Option<FlightPhase>,
    transitions: Vec<(Timestamp, FlightPhase, FlightPhase, TransitionKind, f64)>,
}
impl Core {
    fn ingest(&mut self, f: SampleFrame, hold: u64) -> FlightPhase {
        let t = f.t;
        self.start.get_or_insert(t);
        let has_alt = f.values.contains_key("alt_baro");
        self.history.push(f, sec(10.max(hold)).0);
        self.pending = None;
        if has_alt {
            classify_phase(&self.history, t)
        } else {
            Unknown
        }
    }
    fn enter(&mut self, from: FlightPhase, to: FlightPhase, rho: f64) {
        let t = self.history.0.back().unwrap().t;
        self.entered = Some(t);
        if from != Unknown {
            self.previous = Some(from);
            self.transitions
                .push((t, from, to, classify_transition(from, to), rho));
        }
    }
    fn stamp(&mut self, p: FlightPhase) {
        let f = self.history.0.back_mut().unwrap();
        f.values.insert("flight_phase_id", p.id());
        f.values.insert(
            "flight_phase_prev_id",
            self.previous.unwrap_or(Unknown).id(),
        );
    }
}
#[test]
fn boundaries_and_edges() {
    for (alt, r, gs, p) in [
        (10000., 250., 200., Cruise),
        (10000., 251., 200., EnrouteClimb),
        (50., 0., 40., TerminalApproach),
    ] {
        assert_eq!(Core::default().ingest(frame(0, alt, r, gs), 0), p);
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
    fn step(&mut self, f: SampleFrame, hold: u64) {
        let target = self.core.ingest(f, hold);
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
    fn feed(mut self, f: SampleFrame, hold: u64) -> Self {
        self.step(f, hold);
        self
    }
    fn view(&self) -> (FlightPhase, &Core) {
        (self.current, &self.core)
    }
}
#[test]
fn instant() {
    let m = Machine::default()
        .feed(frame(0, 0., 0., 15.), 0)
        .feed(frame(5, 120., 900., 135.), 0);
    let (p, c) = m.view();
    assert_eq!(p, DepartureClimb);
    assert_eq!(c.transitions.len(), 1);
    assert_eq!(c.history.get(sec(5), "flight_phase_prev_id"), Some(0.));
    assert_eq!(c.history.get(sec(5), "flight_phase_id"), Some(1.));
}
impl Core {
    fn evidence(&self, target: FlightPhase, _hold: u64) -> Option<f64> {
        let t = self.history.0.back()?.t;
        eval_at(&phase_guard(target), &self.history, t, t)
    }
}
```

</details>

---

← [01 · Read a signal between samples](01-signals.md) · [Chapters](README.md) · [03 · Wait for sustained evidence](03-hysteresis.md) →
