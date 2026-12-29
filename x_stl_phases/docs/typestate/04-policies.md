# 04 · Activate the flight policy set

[Back](03-hysteresis.md) · [Chapters](README.md) · [Next](05-flight.md)

The phase selects a list of policies. A standing policy runs alongside that list. Each result carries the policy name so you can distinguish a retired rule (absent) from an active rule with insufficient evidence (present with `None`).

## Build the evaluator

1. Give `Policy` a `name: &'static str`, a `formula: Formula` and a `window: Option<Duration>`. Write constructors `Policy::now(name, formula)` and `Policy::over(name, formula, seconds)`.
2. Define `Verdict` as `(&'static str, Option<f64>)`. In `check(rule, tr, t, start)` call `point` for an instantaneous policy or `held` for a window. Keep the name even when the margin is unknown. Use instantaneous formulas inside either constructor.
3. Implement `policies(p: Phase) -> Vec<Policy>` with one match arm per row below. This keeps the set visible in one place and lets Rust flag a missing phase. Only construct the selected row.
4. In `report`, map the selected policies through `check` using the visit entry time. Collect every verdict in order. Append the standing check using the replay origin, `sec(0)`. A failed rule must leave the remaining checks running.

| Phase | First policy (knots) | Second policy (feet or feet/minute) |
|---|---|---|
| Surface | taxi-speed · GS < 45 | ground-height · ALT < 50 |
| DepartureClimb | departure-speed · GS < 250 | climb-rate · RATE > 500 |
| EnrouteClimb | enroute-speed · GS < 500 | climb-ceiling · RATE < 2500 |
| Cruise | cruise-speed · GS < 480 | level · −100 < RATE < 100 |
| EnrouteDescent | descent-speed · GS < 450 | sink-limit · RATE > −2000 |
| TerminalApproach | approach-speed · GS < 250 | approach-sink · RATE > −900 |

Use `Formula::And` for level flight. The standing **fleet-speed** policy requires GS < 500 over the last ten seconds, across phase boundaries. All local checks here are instantaneous. These limits are for the exercise.

Take a committed `Phase` in `report`. If a guard lacks evidence the machine stays in the current phase. Each policy still checks its own inputs. For example, a missing GPS fix does not prevent evaluating climb rate.

## Check your work

```rust
#[test]
fn handoff() {
    let mut tr = departure();
    assert_eq!(
        report(DepartureClimb, &tr, sec(13), sec(13)),
        vec![
            ("departure-speed", Some(100.)),
            ("climb-rate", Some(700.)),
            ("fleet-speed", None)
        ]
    );
    tr.0.remove(GS);
    assert_eq!(
        report(DepartureClimb, &tr, sec(13), sec(13))[1],
        ("climb-rate", Some(700.))
    );
}
```

Run `cargo test -p x_stl_phases --bin typestate`. Departure has two known margins. The short fixture lacks ten seconds of standing history.

<details>
<summary>Solution · compare after trying</summary>

```rust
struct Policy {
    name: &'static str,
    formula: Formula,
    window: Option<Duration>,
}
impl Policy {
    fn now(name: &'static str, formula: Formula) -> Self {
        Self {
            name,
            formula,
            window: None,
        }
    }
    fn over(name: &'static str, formula: Formula, seconds: i64) -> Self {
        Self {
            name,
            formula,
            window: Some(Duration::seconds(seconds)),
        }
    }
}
type Verdict = (&'static str, Option<f64>);
fn check(rule: Policy, tr: &Trace, t: Time, start: Time) -> Verdict {
    let margin = match rule.window {
        None => point(&rule.formula, tr, t),
        Some(span) => held(&rule.formula, tr, t, span, start),
    };
    (rule.name, margin)
}

fn policies(p: Phase) -> Vec<Policy> {
    match p {
        Surface => vec![
            Policy::now("taxi-speed", lt(GS, 45.)),
            Policy::now("ground-height", lt(ALT, 50.)),
        ],
        DepartureClimb => vec![
            Policy::now("departure-speed", lt(GS, 250.)),
            Policy::now("climb-rate", gt(RATE, 500.)),
        ],
        EnrouteClimb => vec![
            Policy::now("enroute-speed", lt(GS, 500.)),
            Policy::now("climb-ceiling", lt(RATE, 2500.)),
        ],
        Cruise => vec![
            Policy::now("cruise-speed", lt(GS, 480.)),
            Policy::now("level", Formula::And(vec![gt(RATE, -100.), lt(RATE, 100.)])),
        ],
        EnrouteDescent => vec![
            Policy::now("descent-speed", lt(GS, 450.)),
            Policy::now("sink-limit", gt(RATE, -2000.)),
        ],
        TerminalApproach => vec![
            Policy::now("approach-speed", lt(GS, 250.)),
            Policy::now("approach-sink", gt(RATE, -900.)),
        ],
    }
}
fn report(p: Phase, tr: &Trace, t: Time, entry: Time) -> Vec<Verdict> {
    let mut out: Vec<_> = policies(p)
        .into_iter()
        .map(|r| check(r, tr, t, entry))
        .collect();
    out.push(check(
        Policy::over("fleet-speed", lt(GS, 500.), 10),
        tr,
        t,
        sec(0),
    ));
    out
}
```

</details>

[Continue →](05-flight.md)
