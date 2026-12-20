# Typestate 04 — Choose the active policies

← [03 · Wait for sustained evidence](03-hysteresis.md) · [Chapters](README.md) · [05 · Hand off policies in flight](05-flight.md) →

**What you'll have at the end** — A policy set for each phase and a way to explain inactive rules.

**Before you start** — Continue from [03 · Wait for sustained evidence](03-hysteresis.md).

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Add the policy definitions and gate analysis alongside the machine. Run commands from the workspace root.

## 1. Build two lists of formulas

At 235 knots on approach, the session cap of 250 passes by 15 knots. The standing approach cap of 220 fails by 15. Save both results. This is the first chapter where two policies can disagree about the same observation.

Use the [policy tables](reference.md) to implement `sessions(phase)` and `standing()`. Represent a rule as a name and a formula. Write `range`, `when` and `is_phase` to keep repeated expressions short. Start with the taxi rule and the four standing rules, then fill in the other five phases.

```rust
type Rules = Vec<(Name, Formula)>;
fn sessions(p: FlightPhase) -> Rules { todo!() }
fn standing() -> Rules { todo!() }
```

## 2. Derive gates from the tree

Implement `required_phases`. Intersect constrained children of And. Only union Or branches when every branch constrains the phase. For `rule_gate_of`, unwrap historical windows and inspect implication antecedents. A speed condition with no phase constraint is Conditional.

```rust
#[derive(Debug, PartialEq)]
enum RuleGate {
    Always,
    Conditional,
    Phases(Vec<FlightPhase>),
}
use RuleGate::*;
fn required_phases(f: &Formula) -> Option<Vec<FlightPhase>> { todo!() }
fn rule_gate_of(f: &Formula) -> RuleGate { todo!() }
```

## 3. Explain which rules apply

Build `PhasePolicySet` in `policies`. Preserve session order and append matching phase-gated IDs. Count always-on and conditional standing rules separately from those IDs. For `rule_activity`, check violations first, then dormant phases, then false antecedents on satisfied implications. This keeps an earlier violation visible after a switch.

```rust
struct PhasePolicySet {
    ids: Vec<Name>,
    always_on_standing: usize,
}
#[derive(Debug, PartialEq, Clone, Copy)]
enum RuleEval {
    Paused,
    WarmingUp,
    Satisfied(f64),
    Violated(f64),
}
use RuleEval::*;
#[derive(Debug, PartialEq, Clone, Copy)]
enum RuleActivity {
    Live,
    Armed,
    Dormant,
}
use RuleActivity::*;
fn policies(p: FlightPhase, rules: &Rules, enabled: bool) -> PhasePolicySet { todo!() }
fn rule_activity(f: &Formula, v: RuleEval, p: FlightPhase,
                 h: &History, t: Timestamp) -> RuleActivity { todo!() }
```

## 4. Add a regression test

Place this test at file scope. The folded solution includes it too. Keep one copy of each definition if you use the solution.

```rust
#[test]
fn gates() {
    let rules = standing();
    assert_eq!(
        FlightPhase::RIBBON.map(|p| policies(p, &rules, true).ids.len()),
        [1, 3, 1, 1, 1, 3]
    );
    assert_eq!(policies(DepartureClimb, &rules, false).ids.len(), 1);
    assert_eq!(policies(Cruise, &rules, true).always_on_standing, 2);
    let m = Machine::default().feed(frame(0, 30000., 0., 420.), 0);
    let (p, c) = m.view();
    let states: Vec<_> = rules
        .iter()
        .map(|(_, f)| rule_activity(f, Satisfied(1.), p, &c.history, sec(0)))
        .collect();
    assert_eq!(states, [Live, Armed, Dormant, Dormant]);
    assert_eq!(
        rule_activity(&rules[2].1, Violated(-1.), p, &c.history, sec(0)),
        Live
    );
    assert_eq!(
        rule_gate_of(&when(
            Or(vec![is_phase(DepartureClimb), Atom("emergency", Gt, 0.5)]),
            is_phase(Cruise)
        )),
        Conditional
    );
}
```

## Check your work

```sh
cargo test -p x_stl_phases --bin typestate
```

The six sets contain 1, 3, 1, 1, 1 and 3 IDs. Cruise activities are Live, Armed, Dormant and Dormant.

## Compare your work

<details><summary>Hint 1 · Reasoning</summary>

An unconstrained branch of Or can succeed outside the named phase.

</details>

<details><summary>Hint 2 · Rust APIs</summary>

Try `retain` for intersection and `sort` followed by `dedup` for union.

</details>

<details><summary>Hint 3 · Design</summary>

Return `Option<Vec<FlightPhase>>` from `required_phases`. An empty intersection and an unconstrained expression mean different things.

</details>

<details><summary>Solution · Derive active policies from formulas</summary>

Append this block. Inspect the two kinds of membership separately. Session rules belong to one visit. Standing rules can retain a violation across the change even when their phase gate is now dormant. The gate determines which IDs appear in a handoff, while the verdict also affects the activity shown to the reader.

```rust
type Rules = Vec<(Name, Formula)>;
fn range(low: f64, high: f64) -> Formula {
    And(vec![
        Atom("baro_rate", Gt, low),
        Atom("baro_rate", Lt, high),
    ])
}
fn sessions(p: FlightPhase) -> Rules {
    match p {
        Unknown => vec![],
        Surface => vec![("phase-taxi-speed", past(6, Atom("gs", Lt, 45.)))],
        DepartureClimb => vec![
            ("phase-dep-climb-rate", past(8, Atom("baro_rate", Gt, 200.))),
            ("phase-dep-speed-cap", past(8, Atom("gs", Lt, 250.))),
        ],
        EnrouteClimb => vec![("phase-enroute-climb-rate", past(8, range(100., 4500.)))],
        Cruise => vec![("phase-cruise-level-hold", past(10, range(-400., 400.)))],
        EnrouteDescent => vec![("phase-enroute-descent-rate", past(8, range(-3500., -100.)))],
        TerminalApproach => vec![
            ("phase-terminal-speed-cap", past(8, Atom("gs", Lt, 250.))),
            (
                "phase-terminal-descent-rate",
                past(8, Atom("baro_rate", Gt, -2500.)),
            ),
        ],
    }
}
fn when(a: Formula, b: Formula) -> Formula {
    Implies(Box::new(a), Box::new(b))
}
fn is_phase(p: FlightPhase) -> Formula {
    Atom("flight_phase_id", Eq, p.id())
}
fn standing() -> Rules {
    vec![
        ("vertical-rate-envelope", past(10, range(-4000., 4000.))),
        (
            "terminal-speed-cap",
            past(10, when(Atom("alt_baro", Lt, 10000.), Atom("gs", Lt, 250.))),
        ),
        (
            "phase-climb-positive-rate",
            past(
                6,
                when(is_phase(DepartureClimb), Atom("baro_rate", Gt, 200.)),
            ),
        ),
        (
            "phase-approach-speed-envelope",
            past(8, when(is_phase(TerminalApproach), Atom("gs", Lt, 220.))),
        ),
    ]
}
#[derive(Debug, PartialEq)]
enum RuleGate {
    Always,
    Conditional,
    Phases(Vec<FlightPhase>),
}
use RuleGate::*;
fn required_phases(f: &Formula) -> Option<Vec<FlightPhase>> {
    match f {
        Atom("flight_phase_id", Eq, k) => Some(
            FlightPhase::RIBBON
                .into_iter()
                .filter(|p| (p.id() - k).abs() < 1e-6)
                .collect(),
        ),
        Historically(_, x) => required_phases(x),
        And(xs) => xs.iter().filter_map(required_phases).reduce(|mut a, b| {
            a.retain(|p| b.contains(p));
            a
        }),
        Or(xs) => {
            let mut ps = vec![];
            for x in xs {
                ps.extend(required_phases(x)?);
            }
            ps.sort();
            ps.dedup();
            Some(ps)
        }
        _ => None,
    }
}
fn rule_gate_of(f: &Formula) -> RuleGate {
    match f {
        Historically(_, x) => rule_gate_of(x),
        Implies(a, _) => required_phases(a).map_or(Conditional, Phases),
        And(xs) => {
            let mut ps = vec![];
            let mut conditional = false;
            for x in xs {
                match rule_gate_of(x) {
                    Always => return Always,
                    Conditional => conditional = true,
                    Phases(v) => ps.extend(v),
                }
            }
            if conditional {
                Conditional
            } else if xs.is_empty() {
                Always
            } else {
                ps.sort();
                ps.dedup();
                Phases(ps)
            }
        }
        _ => Always,
    }
}
struct PhasePolicySet {
    ids: Vec<Name>,
    always_on_standing: usize,
}
fn policies(p: FlightPhase, rules: &Rules, enabled: bool) -> PhasePolicySet {
    let mut ids = Vec::new();
    if enabled {
        ids.extend(sessions(p).into_iter().map(|r| r.0));
    }
    let mut always_on_standing = 0;
    for (id, f) in rules {
        match rule_gate_of(f) {
            Phases(v) => {
                if v.contains(&p) {
                    ids.push(*id)
                }
            }
            _ => always_on_standing += 1,
        }
    }
    PhasePolicySet {
        ids,
        always_on_standing,
    }
}
#[derive(Debug, PartialEq, Clone, Copy)]
enum RuleEval {
    Paused,
    WarmingUp,
    Satisfied(f64),
    Violated(f64),
}
use RuleEval::*;
#[derive(Debug, PartialEq, Clone, Copy)]
enum RuleActivity {
    Live,
    Armed,
    Dormant,
}
use RuleActivity::*;
fn rule_activity(
    f: &Formula,
    v: RuleEval,
    p: FlightPhase,
    h: &History,
    t: Timestamp,
) -> RuleActivity {
    if matches!(v, Violated(_)) {
        return Live;
    }
    if matches!(rule_gate_of(f),Phases(ps) if p!=Unknown && !ps.contains(&p)) {
        return Dormant;
    }
    fn inactive(f: &Formula, h: &History, t: Timestamp) -> Option<bool> {
        match f {
            Historically(_, x) => inactive(x, h, t),
            Implies(a, _) => Some(eval_at(a, h, t, t).is_some_and(|r| r < 0.)),
            And(xs) => xs
                .iter()
                .filter_map(|x| inactive(x, h, t))
                .reduce(|a, b| a && b),
            _ => None,
        }
    }
    if matches!(v, Satisfied(_)) && inactive(f, h, t) == Some(true) {
        Armed
    } else {
        Live
    }
}
#[test]
fn gates() {
    let rules = standing();
    assert_eq!(
        FlightPhase::RIBBON.map(|p| policies(p, &rules, true).ids.len()),
        [1, 3, 1, 1, 1, 3]
    );
    assert_eq!(policies(DepartureClimb, &rules, false).ids.len(), 1);
    assert_eq!(policies(Cruise, &rules, true).always_on_standing, 2);
    let m = Machine::default().feed(frame(0, 30000., 0., 420.), 0);
    let (p, c) = m.view();
    let states: Vec<_> = rules
        .iter()
        .map(|(_, f)| rule_activity(f, Satisfied(1.), p, &c.history, sec(0)))
        .collect();
    assert_eq!(states, [Live, Armed, Dormant, Dormant]);
    assert_eq!(
        rule_activity(&rules[2].1, Violated(-1.), p, &c.history, sec(0)),
        Live
    );
    assert_eq!(
        rule_gate_of(&when(
            Or(vec![is_phase(DepartureClimb), Atom("emergency", Gt, 0.5)]),
            is_phase(Cruise)
        )),
        Conditional
    );
}
```

</details>

---

← [03 · Wait for sustained evidence](03-hysteresis.md) · [Chapters](README.md) · [05 · Hand off policies in flight](05-flight.md) →
