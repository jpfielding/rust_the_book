# 04b · Share policy sets across drivers

[Back](04-windows.md) · [Chapters](README.md) · [Next](05-replay.md)

The phase selects a list of policies. A standing policy runs alongside that list. Each result carries the policy name so you can distinguish a retired rule (absent) from an active rule with insufficient evidence (present with `None`).

## Build the evaluator

1. Give `Policy` a `name: &'static str`, a `formula: Formula` and a `window: Option<Duration>`. Write constructors `Policy::now(name, formula)` and `Policy::over(name, formula, seconds)`.
2. Define `Verdict` as `(&'static str, Option<f64>)`. In `check(rule, tr, t, start)` call `point` for an instantaneous policy or `held` for a window. Keep the name even when the margin is unknown. Use instantaneous formulas inside either constructor.
3. Implement `policies(p: Phase) -> Vec<Policy>` with one match arm per row below. This keeps the set visible in one place and lets Rust flag a missing phase. Only construct the selected row.
4. In `report`, map the selected policies through `check` using the visit entry time. Collect every verdict in order. Append the standing check using the replay origin, `sec(0)`. A failed rule must leave the remaining checks running.

| Phase | First policy | Second policy |
|---|---|---|
| Idle | parked · speed < 0.5 | idle-range · distance < 10 |
| Transit | travel-speed · speed < 5 | travel-range · distance < 10 |
| Inspecting | close-up · distance < 1.5 | steady · speed < 0.5 for the last 3 seconds of this visit |

The standing **speed-limit** checks speed < 8. Accept `Option<Phase>` in `report`. When the driver cannot decide, keep the last phase in memory, skip its local checks and still run speed-limit. Iterating over the option gives zero or one phase. Use `flat_map(policies)` to obtain its rules.

## Check your work

```rust
#[test]
fn sets() {
    let tr = yard();
    assert_eq!(
        report(Some(Inspecting), &tr, sec(4), sec(4)),
        vec![
            ("close-up", Some(-0.5)),
            ("steady", None),
            ("speed-limit", Some(8.))
        ]
    );
    assert_eq!(
        report(None, &tr, sec(4), sec(4)),
        vec![("speed-limit", Some(8.))]
    );
    assert_eq!(
        report(Some(Transit), &tr, sec(1), sec(1))[1],
        ("travel-range", None)
    );
}
```

Run `cargo test -p x_stl_phases --bin streaming`. A failing camera check, a warming window and a passing standing check coexist.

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
        Idle => vec![
            Policy::now("parked", lt(SPEED, 0.5)),
            Policy::now("idle-range", lt(DIST, 10.)),
        ],
        Transit => vec![
            Policy::now("travel-speed", lt(SPEED, 5.)),
            Policy::now("travel-range", lt(DIST, 10.)),
        ],
        Inspecting => vec![
            Policy::now("close-up", lt(DIST, 1.5)),
            Policy::over("steady", lt(SPEED, 0.5), 3),
        ],
    }
}
fn report(active: Option<Phase>, tr: &Trace, t: Time, entry: Time) -> Vec<Verdict> {
    let mut out: Vec<_> = active
        .into_iter()
        .flat_map(policies)
        .map(|r| check(r, tr, t, entry))
        .collect();
    out.push(check(
        Policy::now("speed-limit", lt(SPEED, 8.)),
        tr,
        t,
        sec(0),
    ));
    out
}
```

</details>

[Continue →](05-replay.md)
