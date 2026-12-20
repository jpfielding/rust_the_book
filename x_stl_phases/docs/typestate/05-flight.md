# Typestate 05 — Hand off policies in flight

← [04 · Choose the active policies](04-policies.md) · [Chapters](README.md) · [Complete program](complete.md) →

**What you'll have at the end** — A full flight with eight transitions, including a go-around.

**Before you start** — Continue from [04 · Choose the active policies](04-policies.md).

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Update `Core`, add the reporting types and replace the empty `main`. Run commands from the workspace root.

## 1. Compute the policy difference

Write `compute_policy_handoff` using the old and new policy IDs. Preserve their order and omit shared IDs from both lists. Add `handoff: Option<PolicyHandoff>` to `Core`. Clear it in `ingest` and set it in `enter` only for a confirmed change from a known phase.

```rust
#[derive(Debug, Clone)]
struct PolicyHandoff {
    from: FlightPhase,
    to: FlightPhase,
    kind: TransitionKind,
    retired: Vec<Name>,
    activated: Vec<Name>,
    always_on_standing: usize,
}
```

## 2. Evaluate after stamping

Build `PolicyEngine::step` around `Machine::feed` with a three-second hold. Turn margins into verdicts in `assess`. Pause session checks while a candidate is pending. Otherwise use the visit entry as their epoch. Evaluate standing checks from the flight start on every frame. Collect both sets in `StepReport`.

```rust
struct StepReport {
    phase: FlightPhase,
    pending: Option<FlightPhase>,
    handoff: Option<PolicyHandoff>,
    checks: BTreeMap<Name, (RuleEval, RuleActivity)>,
}
#[derive(Default)]
struct PolicyEngine {
    machine: Machine,
}
impl PolicyEngine {
    fn step(&mut self, f: SampleFrame) -> StepReport { todo!() }
}
```

## 3. Replace the empty main

First replay the departure test below. Print time, phase, pending target, handoff and rule verdicts. Extend the flight through climb, cruise, descent, approach, a go-around, a second approach and landing. For each new candidate include another qualifying sample three seconds later.

<details><summary>Flight inputs · Use these rows for an exact replay</summary>

Each tuple is (second, altitude, vertical rate, ground speed). Use this loop inside `main` and fill in the printing yourself.

```rust
let mut engine = PolicyEngine::default();
    for (t, a, r, g) in [
        (0, 0., 0., 20.),
        (6, 0., 0., 25.),
        (10, 120., 1200., 135.),
        (11, 220., 1400., 150.),
        (13, 500., 1500., 170.),
        (21, 4000., 1200., 210.),
        (22, 4500., 1200., 265.),
        (23, 10200., 1000., 270.),
        (26, 12000., 1000., 300.),
        (30, 30000., 0., 420.),
        (33, 30000., 0., 420.),
        (40, 20000., -1200., 350.),
        (43, 17000., -1200., 310.),
        (50, 8000., -700., 200.),
        (53, 6000., -700., 190.),
        (60, 1100., 600., 150.),
        (63, 1400., 1000., 165.),
        (70, 1800., -700., 150.),
        (73, 1200., -700., 140.),
        (80, 0., 0., 20.),
        (83, 0., 0., 15.),
    ] {
        let report = engine.step(frame(t, a, r, g));
        // Print the report here.
    }
```

</details>

## 4. Add a regression test

Place this test at file scope. The folded solution includes it too. Keep one copy of each definition if you use the solution.

```rust
#[test]
fn departure_and_speed() {
    let mut e = PolicyEngine::default();
    e.step(frame(0, 0., 0., 20.));
    assert_eq!(
        e.step(frame(6, 0., 0., 25.)).checks["phase-taxi-speed"].0,
        Satisfied(20.)
    );
    for f in [frame(10, 120., 1200., 135.), frame(11, 220., 1400., 150.)] {
        assert_eq!(e.step(f).checks["phase-taxi-speed"].0, Paused);
    }
    let r = e.step(frame(13, 500., 1500., 170.));
    assert_eq!(r.checks["phase-dep-speed-cap"].0, WarmingUp);
    assert_eq!(
        r.checks["phase-climb-positive-rate"],
        (Satisfied(1300.), Live)
    );
    let r = e.step(frame(21, 4000., 1200., 210.));
    assert_eq!(r.checks["phase-dep-speed-cap"].0, Satisfied(40.));
    assert_eq!(r.checks["phase-dep-climb-rate"].0, Satisfied(1000.));
    let r = e.step(frame(22, 4500., 1200., 265.));
    for id in ["terminal-speed-cap", "phase-dep-speed-cap"] {
        assert_eq!(r.checks[id], (Violated(-15.), Live));
    }
}
```

## Check your work

```sh
cargo test -p x_stl_phases --bin typestate
cargo run -p x_stl_phases --bin typestate
```

At second 22 both speed checks report −15. The full replay prints eight handoffs and finishes on Surface.

## Compare your work

<details><summary>Hint 1 · Reasoning</summary>

A standing rule can still see a violation from the preceding visit.

</details>

<details><summary>Hint 2 · Rust APIs</summary>

Use `std::mem::take` to move a defaultable machine out of a mutable reference.

</details>

<details><summary>Hint 3 · Design</summary>

Store the handoff for one frame. A report owns its snapshot even after the next ingest clears the event.

</details>

<details><summary>Solution · Commit a handoff and replay the flight</summary>

Replace the old `Core` declaration and its first `impl Core` block with the updated versions at the start of this answer. Keep the separate `evidence` implementation from chapter 03. Append everything starting at `PolicyHandoff`, including its derive attribute, at file scope. Remove the empty `main` from chapter 00. Use the Cargo commands above.

Both legal and anomalous transitions reach `Core::enter`. That single operation resets the session epoch and records the handoff. The next input clears the event so it prints once. The policy engine evaluates standing rules from the start of the flight. The ten-second retention floor covers the longest supplied policy. Increase it if you add a longer or nested rule.

```rust
#[derive(Default)]
struct Core {
    handoff: Option<PolicyHandoff>,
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
        self.handoff = None;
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
            self.handoff = Some(compute_policy_handoff(from, to, &standing()));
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
#[derive(Debug, Clone)]
struct PolicyHandoff {
    from: FlightPhase,
    to: FlightPhase,
    kind: TransitionKind,
    retired: Vec<Name>,
    activated: Vec<Name>,
    always_on_standing: usize,
}
fn compute_policy_handoff(from: FlightPhase, to: FlightPhase, rules: &Rules) -> PolicyHandoff {
    let old = policies(from, rules, true);
    let new = policies(to, rules, true);
    let diff =
        |a: &Vec<Name>, b: &Vec<Name>| a.iter().copied().filter(|id| !b.contains(id)).collect();
    PolicyHandoff {
        from,
        to,
        kind: classify_transition(from, to),
        retired: diff(&old.ids, &new.ids),
        activated: diff(&new.ids, &old.ids),
        always_on_standing: new.always_on_standing,
    }
}
struct StepReport {
    phase: FlightPhase,
    pending: Option<FlightPhase>,
    handoff: Option<PolicyHandoff>,
    checks: BTreeMap<Name, (RuleEval, RuleActivity)>,
}
fn assess(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> RuleEval {
    match eval_at(f, h, t, epoch) {
        None => WarmingUp,
        Some(r) if r < 0. => Violated(r),
        Some(r) => Satisfied(r),
    }
}
#[derive(Default)]
struct PolicyEngine {
    machine: Machine,
}
impl PolicyEngine {
    fn step(&mut self, f: SampleFrame) -> StepReport {
        let t = f.t;
        self.machine = std::mem::take(&mut self.machine).feed(f, 3);
        let (phase, c) = self.machine.view();
        let mut checks = BTreeMap::new();
        for (id, rule) in sessions(phase) {
            let value = if c.pending.is_some() {
                Paused
            } else {
                assess(&rule, &c.history, t, c.entered.unwrap())
            };
            checks.insert(id, (value, Live));
        }
        for (id, rule) in standing() {
            let value = assess(&rule, &c.history, t, c.start.unwrap());
            checks.insert(
                id,
                (value, rule_activity(&rule, value, phase, &c.history, t)),
            );
        }
        StepReport {
            phase,
            pending: c.pending,
            handoff: c.handoff.clone(),
            checks,
        }
    }
}
fn main() {
    let mut engine = PolicyEngine::default();
    for (t, a, r, g) in [
        (0, 0., 0., 20.),
        (6, 0., 0., 25.),
        (10, 120., 1200., 135.),
        (11, 220., 1400., 150.),
        (13, 500., 1500., 170.),
        (21, 4000., 1200., 210.),
        (22, 4500., 1200., 265.),
        (23, 10200., 1000., 270.),
        (26, 12000., 1000., 300.),
        (30, 30000., 0., 420.),
        (33, 30000., 0., 420.),
        (40, 20000., -1200., 350.),
        (43, 17000., -1200., 310.),
        (50, 8000., -700., 200.),
        (53, 6000., -700., 190.),
        (60, 1100., 600., 150.),
        (63, 1400., 1000., 165.),
        (70, 1800., -700., 150.),
        (73, 1200., -700., 140.),
        (80, 0., 0., 20.),
        (83, 0., 0., 15.),
    ] {
        let report = engine.step(frame(t, a, r, g));
        println!("{t:>3}s {:?} pending {:?}", report.phase, report.pending);
        if let Some(d) = report.handoff {
            println!(
                "SEAMLESS HANDOFF {:?} -> {:?} {:?} -{:?} +{:?} ({} standing)",
                d.from, d.to, d.kind, d.retired, d.activated, d.always_on_standing
            );
        }
        for (id, (v, activity)) in report.checks {
            println!("  {id} {v:?} {activity:?}");
        }
    }
}
#[test]
fn shared_rule_survives() {
    let mut rules = standing();
    rules.push((
        "shared",
        when(
            Or(vec![is_phase(DepartureClimb), is_phase(TerminalApproach)]),
            Atom("gs", Lt, 230.),
        ),
    ));
    assert!(
        policies(DepartureClimb, &rules, true)
            .ids
            .contains(&"shared")
    );
    let d = compute_policy_handoff(DepartureClimb, TerminalApproach, &rules);
    assert_eq!(
        d.retired,
        [
            "phase-dep-climb-rate",
            "phase-dep-speed-cap",
            "phase-climb-positive-rate"
        ]
    );
    assert_eq!(
        d.activated,
        [
            "phase-terminal-speed-cap",
            "phase-terminal-descent-rate",
            "phase-approach-speed-envelope"
        ]
    );
}
#[test]
fn departure_and_speed() {
    let mut e = PolicyEngine::default();
    e.step(frame(0, 0., 0., 20.));
    assert_eq!(
        e.step(frame(6, 0., 0., 25.)).checks["phase-taxi-speed"].0,
        Satisfied(20.)
    );
    for f in [frame(10, 120., 1200., 135.), frame(11, 220., 1400., 150.)] {
        assert_eq!(e.step(f).checks["phase-taxi-speed"].0, Paused);
    }
    let r = e.step(frame(13, 500., 1500., 170.));
    assert_eq!(r.checks["phase-dep-speed-cap"].0, WarmingUp);
    assert_eq!(
        r.checks["phase-climb-positive-rate"],
        (Satisfied(1300.), Live)
    );
    let r = e.step(frame(21, 4000., 1200., 210.));
    assert_eq!(r.checks["phase-dep-speed-cap"].0, Satisfied(40.));
    assert_eq!(r.checks["phase-dep-climb-rate"].0, Satisfied(1000.));
    let r = e.step(frame(22, 4500., 1200., 265.));
    for id in ["terminal-speed-cap", "phase-dep-speed-cap"] {
        assert_eq!(r.checks[id], (Violated(-15.), Live));
    }
}
#[test]
fn approach_and_jump() {
    let mut e = PolicyEngine::default();
    e.step(frame(0, 1500., -700., 235.));
    let r = e.step(frame(8, 1200., -700., 235.));
    assert_eq!(r.checks["phase-terminal-speed-cap"].0, Satisfied(15.));
    assert_eq!(r.checks["phase-approach-speed-envelope"].0, Violated(-15.));
    e.step(frame(9, 1100., 600., 150.));
    let r = e.step(frame(12, 1400., 1000., 165.));
    assert_eq!(r.handoff.unwrap().kind, GoAround);
    assert_eq!(r.checks["phase-dep-climb-rate"].0, WarmingUp);
    let mut e = PolicyEngine::default();
    e.step(frame(0, 0., 0., 15.));
    e.step(frame(5, 32000., 0., 440.));
    let d = e.step(frame(8, 32000., 0., 440.)).handoff.unwrap();
    assert_eq!(d.kind, AnomalousJump);
    assert_eq!(d.retired, ["phase-taxi-speed"]);
    assert_eq!(d.activated, ["phase-cruise-level-hold"]);
}
```

</details>

---

← [04 · Choose the active policies](04-policies.md) · [Chapters](README.md) · [Complete program](complete.md) →
