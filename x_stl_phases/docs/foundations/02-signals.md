# 02 · Look up a held value

[Back](01-samples.md) · [Chapters](README.md) · [Next](03-trace.md)

The encoder is silent at second 3. Its last reading still describes the interval until second 4.

## Build in `foundations.rs`

Wrap Vec<Sample> in Signal. Implement at using partition_point on sorted samples. Match the offline demo, including its first-value fallback. Predict what happens before the first reading. Streaming will remove that fallback.

## Check your work

```rust
#[test]
fn hold() {
    let s = Signal(vec![sample(1, 4.), sample(4, 0.)]);
    assert_eq!(s.at(sec(3)), Some(4.));
    assert_eq!(s.at(sec(0)), Some(4.));
    assert_eq!(Signal(vec![]).at(sec(1)), None);
}
```

Run `cargo test -p x_stl_phases --bin foundations`. At 3 the speed is 4. The offline fallback also returns 4 at 0.

<details>
<summary>Solution · compare after trying</summary>

```rust
/// A signal is a sequence of samples, ordered by time. We assume zero-order hold semantics, so the value of the signal at any time t is the value of the most recent sample at or before t.
pub struct Signal(pub Vec<Sample>);
/// Returns the value of the signal at time t, using zero-order hold semantics. If t is before the first sample, returns the value of the first sample. If t is after the last sample, returns the value of the last sample. If there are no samples, returns None.
impl Signal {
    pub fn at(&self, t: DateTime<Utc>) -> Option<f64> {
        let s = &self.0;
        if s.is_empty() {
            return None;
        }
        if t < s[0].t {
            return Some(s[0].v);
        }
        // First index strictly after t; ZOH value is the one before it.
        let i = s.partition_point(|s| s.t <= t);
        if i == 0 {
            return Some(s[0].v);
        }
        Some(s[i - 1].v)
    }
}
```

</details>

[Continue →](03-trace.md)
