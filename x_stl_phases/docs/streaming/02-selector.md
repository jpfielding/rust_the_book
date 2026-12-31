# 02 · Let one zone signal request a phase

[Back](01-history.md) · [Chapters](README.md) · [Next](03-guards.md)

A map matcher publishes a zone code. A missing code provides no evidence for moving.

**★ Build here** · [View in context](../visual-guide.md#drivers)

```text
★ fresh(zone) → select → 0 Town       1 StopLight
                         2 Intersection  3 Interstate
```

## Build in `streaming.rs`

Define the four Phase variants. Implement fresh by finding the newest reading at or before t and rejecting ages over 20 seconds. Decode exactly 0 through 3 in select. Return None on unknown input. Legal edges are checked separately.

## Check your work

```rust
#[test]
fn zone() {
    let tr = Trace(HashMap::from([(
        "zone".into(),
        Signal(vec![sample(2, 1.)]),
    )]));
    assert_eq!(select(&tr, sec(1)), None);
    assert_eq!(select(&tr, sec(2)), Some(StopLight));
    assert_eq!(select(&tr, sec(23)), None);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. A stale zone cannot select a phase.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn fresh(tr: &Trace, key: &str, t: Time) -> Option<f64> {
    let s = tr.0.get(key)?;
    let last = s.0.iter().rev().find(|x| x.t <= t)?;
    let age = Duration::seconds(20);
    if t - last.t > age {
        return None;
    }
    s.at(t)
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Town,
    StopLight,
    Intersection,
    Interstate,
}
use Phase::*;
fn select(tr: &Trace, t: Time) -> Option<Phase> {
    match fresh(tr, "zone", t)? {
        0. => Some(Town),
        1. => Some(StopLight),
        2. => Some(Intersection),
        3. => Some(Interstate),
        _ => None,
    }
}
```

</details>

[Continue →](03-guards.md)
