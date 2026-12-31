# 04b · Select the local set and append the standing check

[Back](04-windows.md) · [Chapters](README.md) · [Next](05-replay.md)

The evaluator sees a committed phase. It never needs to know which driver chose it.

**★ Build here** · [View in context](../visual-guide.md#rules)

```text
★ Phase → policies → local checks ──┐
  every phase → moving-limit ───────┴→ report → Vec<Verdict>
```

## Build in `streaming.rs`

1. Build Policy with a name, Formula and optional duration. Add now and over constructors. Define Verdict as a name and optional margin.
2. Implement check with point or held. Use sec(0) as the earliest available time in this drive.
3. Implement policies with one match arm per [route row](../visual-guide.md#rules). Preserve the listed order. Build only the selected set.
4. In report append moving-limit and collect checks independently. A missing input leaves a named None. An inactive policy has no row.

## Check your work

```rust
#[test]
fn sets() {
    let mut tr = street();
    tr.0.remove(RED);
    assert_eq!(
        report(Intersection, &tr, sec(2)),
        vec![
            ("clear-entry", None),
            ("crossing-speed", Some(11.)),
            ("moving-limit", Some(71.))
        ]
    );
}
```

Run `cargo test -p x_stl_phases --bin streaming`. Unknown red does not hide speed checks.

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
        Town => vec![Policy::now("town-speed", lt(SPEED, 25.))],
        StopLight => vec![Policy::now("red-stop", red_stop())],
        Intersection => vec![
            Policy::now("clear-entry", lt(RED, 0.5)),
            Policy::now("crossing-speed", lt(SPEED, 15.)),
        ],
        Interstate => vec![
            Policy::now("highway-speed", lt(SPEED, 65.)),
            Policy::over("approach-speed", lt(SPEED, 70.), 2),
        ],
    }
}
fn report(p: Phase, tr: &Trace, t: Time) -> Vec<Verdict> {
    let mut rules = policies(p);
    rules.push(Policy::now("moving-limit", lt(SPEED, 75.)));
    rules.into_iter().map(|r| check(r, tr, t, sec(0))).collect()
}
```

</details>

[Continue →](05-replay.md)
