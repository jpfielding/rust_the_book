# 02 · Look up a held value

[Back](01-samples.md) · [Chapters](README.md) · [Next](03-trace.md)

The encoder is silent at second 3. Its last reading still describes the interval until second 4.

## Build in `foundations.rs`

Wrap `Vec<Sample>` in `Signal`. Use `partition_point` to count samples at or before `t`. If the count is zero, return `None`. Otherwise the last eligible sample is at index `count - 1`.

This changes one boundary from `x_stl_demo`. Zero-order hold carries observations forward only. Before the first observation there is nothing to hold. A measured zero is still a valid `Some(0.0)`.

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

Run `cargo test -p x_stl_phases --bin foundations`. At second 0 the speed is unknown. It holds at 4 from second 1 until the reading at second 4 changes it to zero.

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
