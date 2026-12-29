# 08 · Activate a set of named policies

[Back](07-phases.md) · [Chapters](README.md) · [Next](complete.md)

At second 4 the vehicle is close enough to **start** inspecting. Is it close enough for a sharp picture? Those are separate questions. The entry guard allows 3 metres. The camera needs less than 1.5 metres.

## Build in `foundations.rs`

1. Define `Policy` with a static string `name` and a `formula: Formula`. The name identifies a verdict even when several formulas read the same channel.
2. Implement `policies(phase) -> Vec<Policy>` with an exhaustive match. Build only the selected row, in the order shown.
3. Write `report(phase, trace, t)`. Borrow the trace and map each policy to its name and signed robustness. Collect every result, even after a failure. Both channels are known at these two replay times.
4. In `main`, build `yard()` once. Start in Transit. Loop over `evaluate_along(&ready(), &tr, &[sec(3), sec(4)]).0`. Call `advance` first, then print the timestamp, committed phase and report.

| Phase | First policy | Second policy |
|---|---|---|
| Transit | travel-speed · speed < 5 | travel-range · distance < 10 |
| Inspecting | steady · speed < 0.5 | close-up · distance < 1.5 |

A negative camera margin gives the operator a warning. Only an explicit transition guard can change the phase. Keeping both margins also avoids comparing metres with metres per second.

## Check your work

```rust
#[test]
fn switch_sets() {
    let tr = yard();
    let p = Phase::Transit;
    assert_eq!(
        report(p, &tr, sec(3)),
        vec![("travel-speed", 1.), ("travel-range", 8.)]
    );
    let next = advance(p, ready().robustness(&tr, sec(4)));
    assert_eq!(
        report(next, &tr, sec(4)),
        vec![("steady", 0.5), ("close-up", -0.5)]
    );
}
```

Run `cargo test -p x_stl_phases --bin foundations`. At 4 the two travel names disappear. The camera misses its target by 0.5 metres while the speed check passes.

<details>
<summary>Solution · compare after trying</summary>

```rust
struct Policy {
    name: &'static str,
    formula: Formula,
}
fn policies(p: Phase) -> Vec<Policy> {
    match p {
        Phase::Transit => vec![
            Policy {
                name: "travel-speed",
                formula: lt(SPEED, 5.),
            },
            Policy {
                name: "travel-range",
                formula: lt(DIST, 10.),
            },
        ],
        Phase::Inspecting => vec![
            Policy {
                name: "steady",
                formula: lt(SPEED, 0.5),
            },
            Policy {
                name: "close-up",
                formula: lt(DIST, 1.5),
            },
        ],
    }
}
fn report(p: Phase, tr: &Trace, t: DateTime<Utc>) -> Vec<(&'static str, f64)> {
    policies(p)
        .into_iter()
        .map(|rule| (rule.name, rule.formula.robustness(tr, t)))
        .collect()
}
fn main() {
    let tr = yard();
    let mut p = Phase::Transit;
    for s in evaluate_along(&ready(), &tr, &[sec(3), sec(4)]).0 {
        p = advance(p, s.v);
        println!("{} {p:?} {:?}", s.t.timestamp(), report(p, &tr, s.t));
    }
}
```

</details>

[Continue →](complete.md)
