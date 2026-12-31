# 02 · Hold the last known speed

[Back](01-samples.md) · [Chapters](README.md) · [Next](03-trace.md)

Try a small lookup test before loading the route. A stopped vehicle has a known speed of zero.

**★ Build here** · [View in context](../visual-guide.md#trace)

```text
  time          0     1     2     3     4
★ Signal::at    ·     4 ─────────────── 0
```

## Build in `foundations.rs`

Wrap Vec<Sample> in Signal. Partition sorted readings at the first timestamp after t. Return None if the prefix is empty, otherwise return its last value. Never extend the first reading backward.

## Check your work

```rust
#[test]
fn hold() {
    let s = Signal(vec![sample(1, 4.), sample(4, 0.)]);
    assert_eq!(s.at(sec(0)), None);
    assert_eq!(s.at(sec(1)), Some(4.));
    assert_eq!(s.at(sec(3)), Some(4.));
    assert_eq!(s.at(sec(4)), Some(0.));
    assert_eq!(s.at(sec(5)), Some(0.));
    assert_eq!(Signal(vec![]).at(sec(1)), None);
}
```

Run `cargo test -p x_stl_phases --bin foundations`. Check before, on, between and after observations.

<details>
<summary>Solution · compare after trying</summary>

```rust
/// A signal is a sequence of samples, ordered by time. We assume zero-order hold semantics, so the value of the signal at any time t is the value of the most recent sample at or before t.
pub struct Signal(pub Vec<Sample>);
impl Signal {
    /// Hold the latest value at or before t. Return None if none exists.
    pub fn at(&self, t: DateTime<Utc>) -> Option<f64> {
        let s = &self.0;
        if s.is_empty() {
            return None;
        }
        let i = s.partition_point(|s| s.t <= t);
        if i == 0 {
            return None;
        }
        Some(s[i - 1].v)
    }
}
```

</details>

[Continue →](03-trace.md)
