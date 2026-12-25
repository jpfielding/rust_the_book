# Typestate 05 — Replay a complete flight

← [04 · Choose policies for the visit](04-policies.md) · [Chapters](README.md) · [Complete program](complete.md) →

**What you'll have at the end** — Print eight handoffs, a speed violation and a go-around.

**Before you start** — Continue from [04 · Choose policies for the visit](04-policies.md).

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Update `Core`, add the engine and replace the empty `main`.

## 1. Commit the handoff in one place

Add `handoff: Option<PolicyHandoff>` to `Core`. At the beginning of `candidate`, clear it with `self.handoff = None;`. In `enter`, inside the existing `if from != Unknown` branch, add this assignment.

```rust
self.handoff = Some(compute_policy_handoff(from, to, &standing()));
```

Define the diff below. Preserve the declaration order of IDs. Omit any shared rule from both lists. Use the same path for expected moves and unexpected jumps.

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
fn compute_policy_handoff(from: FlightPhase, to: FlightPhase, rules: &Rules) -> PolicyHandoff {
    todo!()
}
```

## 2. Evaluate only on a timer

```rust
struct StepReport {
    waiting: bool,
    phase: FlightPhase,
    pending: Option<FlightPhase>,
    handoff: Option<PolicyHandoff>,
    checks: BTreeMap<Name, (RuleEval, RuleActivity)>,
}
#[derive(Default)]
struct PolicyEngine {
    machine: Machine,
}
fn assess(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> RuleEval { todo!() }
impl PolicyEngine {
    fn evaluate(&mut self, t: Timestamp) -> Result<StepReport, InputError> { todo!() }
}
```

Call `self.machine.evaluate(t, 3)?`. Read the confirmed phase and stamped history. Pause session rules when waiting or pending. Otherwise evaluate the active session from `entered`. Evaluate standing rules from `start` even when session rules pause. Map missing results according to chapter 04. The supplied windows are single-level.

## 3. Wire the input loop

Replace your empty `main`. Let `Observe` call `engine.machine.observe` only. Let `Evaluate` call `engine.evaluate` and print the resulting phase, pending target, waiting flag, optional handoff and checks. Propagate input errors with `?`. A rejected observation must never create a decision.

<details><summary>Replay fixture · Add this function before running the flight test</summary>

```rust
fn flight() -> Vec<Message> {
    vec![
        reading(Gps, 0, 20.),
        reading(Altimeter, 0, 0.),
        reading(Variometer, 0, 0.),
        Evaluate(0),
        reading(Gps, 6, 25.),
        reading(Altimeter, 5, 0.),
        reading(Variometer, 6, 0.),
        Evaluate(6),
        reading(Variometer, 10, 1200.),
        reading(Altimeter, 10, 120.),
        reading(Gps, 10, 135.),
        Evaluate(10),
        reading(Gps, 11, 150.),
        Evaluate(11),
        Evaluate(13),
        reading(Altimeter, 18, 4000.),
        reading(Variometer, 17, 1200.),
        reading(Gps, 20, 210.),
        Evaluate(21),
        reading(Gps, 22, 265.),
        Evaluate(22),
        reading(Altimeter, 23, 10200.),
        reading(Variometer, 23, 1000.),
        Evaluate(23),
        Evaluate(26),
        reading(Gps, 29, 420.),
        reading(Altimeter, 30, 30000.),
        reading(Variometer, 30, 0.),
        Evaluate(30),
        Evaluate(33),
        reading(Altimeter, 37, 25000.),
        reading(Variometer, 37, -1200.),
        reading(Gps, 36, 350.),
        Evaluate(40),
        reading(Altimeter, 44, 8000.),
        reading(Gps, 44, 200.),
        reading(Variometer, 43, -700.),
        Evaluate(47),
        reading(Variometer, 50, 600.),
        reading(Altimeter, 49, 1100.),
        reading(Gps, 50, 150.),
        Evaluate(53),
        reading(Variometer, 56, -700.),
        reading(Altimeter, 57, 1200.),
        reading(Gps, 56, 140.),
        Evaluate(59),
        reading(Altimeter, 62, 0.),
        reading(Gps, 62, 20.),
        Evaluate(65),
    ]
}
```

</details>

## 4. Follow the departure

A GPS message at 6 arrives before altitude at 5. A climb first registers at 10. Only GPS updates at 11. The deadline at 13 confirms departure from the three histories. At 22 GPS alone moves the speed above the cap. Compare the expected handoff times in the test before running the full replay.

## Check your work

Add the tests below at file scope. Keep one copy of each test. Run these commands from the workspace root.

```rust
#[test]
fn complete_flight() -> Result<(), InputError> {
    let mut engine = PolicyEngine::default();
    let mut changes = vec![];
    for msg in flight() {
        match msg {
            Observe(src, s) => engine.machine.observe(src, s)?,
            Evaluate(t) => {
                let r = engine.evaluate(t)?;
                if let Some(d) = r.handoff {
                    changes.push((t, d.to, d.kind));
                }
                match t {
                    6 => assert_eq!(r.checks["phase-taxi-speed"].0, Satisfied(20.)),
                    10 | 11 => assert_eq!(r.checks["phase-taxi-speed"].0, Paused),
                    13 => assert_eq!(r.checks["phase-dep-speed-cap"].0, WarmingUp),
                    21 => assert_eq!(r.checks["phase-dep-speed-cap"].0, Satisfied(40.)),
                    22 => assert_eq!(r.checks["phase-dep-speed-cap"].0, Violated(-15.)),
                    _ => {}
                }
            }
        }
    }
    assert_eq!(
        changes,
        [
            (13, DepartureClimb, Nominal),
            (26, EnrouteClimb, Nominal),
            (33, Cruise, Nominal),
            (40, EnrouteDescent, Nominal),
            (47, TerminalApproach, Nominal),
            (53, DepartureClimb, GoAround),
            (59, TerminalApproach, Nominal),
            (65, Surface, Nominal)
        ]
    );
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin typestate
cargo run -p x_stl_phases --bin typestate
```

The monitor pauses taxi checks at 10 and 11. Departure begins at 13. The speed cap has margin +40 at 21 and −15 at 22.

<details><summary>Hint · What to check first</summary>

Clear the handoff at the beginning of each decision. Otherwise a quiet timer tick repeats the previous transition.

</details>

<details><summary>Solution · Replay a complete flight</summary>

Make the three edits to `Core` in step 1 first. Keep the other machine methods and remove the empty main. The block includes this chapter’s tests and replaces its partial snippets.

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
    waiting: bool,
    phase: FlightPhase,
    pending: Option<FlightPhase>,
    handoff: Option<PolicyHandoff>,
    checks: BTreeMap<Name, (RuleEval, RuleActivity)>,
}
fn assess(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> RuleEval {
    match eval_at(f, h, t, epoch) {
        None if matches!(f, Historically(w,_)|Once(w,_) if t.saturating_sub(epoch)<*w) => WarmingUp,
        None => Unavailable,
        Some(r) if r < 0. => Violated(r),
        Some(r) => Satisfied(r),
    }
}
#[derive(Default)]
struct PolicyEngine {
    machine: Machine,
}
impl PolicyEngine {
    fn evaluate(&mut self, t: Timestamp) -> Result<StepReport, InputError> {
        self.machine.evaluate(t, 3)?;
        let (phase, c) = self.machine.view();
        let mut checks = BTreeMap::new();
        for (id, rule) in sessions(phase) {
            let value = if c.waiting || c.pending.is_some() {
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
        Ok(StepReport {
            waiting: c.waiting,
            phase,
            pending: c.pending,
            handoff: c.handoff.clone(),
            checks,
        })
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
fn flight() -> Vec<Message> {
    vec![
        reading(Gps, 0, 20.),
        reading(Altimeter, 0, 0.),
        reading(Variometer, 0, 0.),
        Evaluate(0),
        reading(Gps, 6, 25.),
        reading(Altimeter, 5, 0.),
        reading(Variometer, 6, 0.),
        Evaluate(6),
        reading(Variometer, 10, 1200.),
        reading(Altimeter, 10, 120.),
        reading(Gps, 10, 135.),
        Evaluate(10),
        reading(Gps, 11, 150.),
        Evaluate(11),
        Evaluate(13),
        reading(Altimeter, 18, 4000.),
        reading(Variometer, 17, 1200.),
        reading(Gps, 20, 210.),
        Evaluate(21),
        reading(Gps, 22, 265.),
        Evaluate(22),
        reading(Altimeter, 23, 10200.),
        reading(Variometer, 23, 1000.),
        Evaluate(23),
        Evaluate(26),
        reading(Gps, 29, 420.),
        reading(Altimeter, 30, 30000.),
        reading(Variometer, 30, 0.),
        Evaluate(30),
        Evaluate(33),
        reading(Altimeter, 37, 25000.),
        reading(Variometer, 37, -1200.),
        reading(Gps, 36, 350.),
        Evaluate(40),
        reading(Altimeter, 44, 8000.),
        reading(Gps, 44, 200.),
        reading(Variometer, 43, -700.),
        Evaluate(47),
        reading(Variometer, 50, 600.),
        reading(Altimeter, 49, 1100.),
        reading(Gps, 50, 150.),
        Evaluate(53),
        reading(Variometer, 56, -700.),
        reading(Altimeter, 57, 1200.),
        reading(Gps, 56, 140.),
        Evaluate(59),
        reading(Altimeter, 62, 0.),
        reading(Gps, 62, 20.),
        Evaluate(65),
    ]
}
fn main() -> Result<(), InputError> {
    let mut engine = PolicyEngine::default();
    for msg in flight() {
        if let Evaluate(t) = msg {
            let report = engine.evaluate(t)?;
            println!(
                "{t:>3}s {:?} pending {:?} waiting {}",
                report.phase, report.pending, report.waiting
            );
            if let Some(d) = report.handoff {
                println!(
                    "HANDOFF {:?} -> {:?} {:?} -{:?} +{:?} ({} standing)",
                    d.from, d.to, d.kind, d.retired, d.activated, d.always_on_standing
                );
            }
            for (id, (v, activity)) in report.checks {
                println!("  {id} {v:?} {activity:?}");
            }
        } else if let Observe(src, s) = msg {
            engine.machine.observe(src, s)?;
        }
    }
    Ok(())
}
#[test]
fn complete_flight() -> Result<(), InputError> {
    let mut engine = PolicyEngine::default();
    let mut changes = vec![];
    for msg in flight() {
        match msg {
            Observe(src, s) => engine.machine.observe(src, s)?,
            Evaluate(t) => {
                let r = engine.evaluate(t)?;
                if let Some(d) = r.handoff {
                    changes.push((t, d.to, d.kind));
                }
                match t {
                    6 => assert_eq!(r.checks["phase-taxi-speed"].0, Satisfied(20.)),
                    10 | 11 => assert_eq!(r.checks["phase-taxi-speed"].0, Paused),
                    13 => assert_eq!(r.checks["phase-dep-speed-cap"].0, WarmingUp),
                    21 => assert_eq!(r.checks["phase-dep-speed-cap"].0, Satisfied(40.)),
                    22 => assert_eq!(r.checks["phase-dep-speed-cap"].0, Violated(-15.)),
                    _ => {}
                }
            }
        }
    }
    assert_eq!(
        changes,
        [
            (13, DepartureClimb, Nominal),
            (26, EnrouteClimb, Nominal),
            (33, Cruise, Nominal),
            (40, EnrouteDescent, Nominal),
            (47, TerminalApproach, Nominal),
            (53, DepartureClimb, GoAround),
            (59, TerminalApproach, Nominal),
            (65, Surface, Nominal)
        ]
    );
    Ok(())
}
#[test]
fn stale_gap_and_unexpected_jump() -> Result<(), InputError> {
    let mut e = PolicyEngine::default();
    for (src, value) in [(Gps, 20.), (Altimeter, 0.)] {
        e.machine.observe(src, Sample { at: 0, value })?;
    }
    e.evaluate(0)?;
    let stale = e.evaluate(12)?;
    assert!(stale.waiting);
    assert_eq!(stale.checks["vertical-rate-envelope"].0, Unavailable);
    e.machine.observe(
        Altimeter,
        Sample {
            at: 13,
            value: 32000.,
        },
    )?;
    e.machine
        .observe(Variometer, Sample { at: 13, value: 0. })?;
    assert_eq!(e.evaluate(15)?.phase, Surface);
    let r = e.evaluate(16)?;
    assert_eq!(r.handoff.unwrap().kind, AnomalousJump);
    assert_eq!(r.phase, Cruise);
    Ok(())
}
```

</details>

---

← [04 · Choose policies for the visit](04-policies.md) · [Chapters](README.md) · [Complete program](complete.md) →
