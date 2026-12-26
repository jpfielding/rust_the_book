# 02 · Select a phase with one signal

[Back](01-history.md) · [Chapters](README.md) · [Next](03-guards.md)

The operator requests Idle, Transit or Inspecting using 0, 1 or 2. A missing command cannot select a phase.

## Build in `streaming.rs`

Write fresh to find the last actual sample at or before t and check its age before calling at. Then decode mode with select. Invalid values return None. Use 10 seconds for GPS and 8 for other channels throughout the exercises.

## Check your work

```rust
#[test]
fn command() {
    let mut tr = yard();
    tr.0.insert("mode".into(), Signal(vec![sample(3, 2.)]));
    assert_eq!(select(&tr, sec(2)), None);
    assert_eq!(select(&tr, sec(3)), Some(Inspecting));
    assert_eq!(select(&tr, sec(12)), None);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. The command works at 3, never at 2 or 12.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn fresh(tr: &Trace, key: &str, t: Time) -> Option<f64> {
    let s = tr.0.get(key)?;
    let last = s.0.iter().rev().find(|x| x.t <= t)?;
    let age = Duration::seconds(if key == "gs" { 10 } else { 8 });
    if t - last.t > age {
        return None;
    }
    s.at(t)
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    Transit,
    Inspecting,
}
use Phase::*;
fn select(tr: &Trace, t: Time) -> Option<Phase> {
    match fresh(tr, "mode", t)? {
        0. => Some(Idle),
        1. => Some(Transit),
        2. => Some(Inspecting),
        _ => None,
    }
}
```

</details>

[Continue →](03-guards.md)
