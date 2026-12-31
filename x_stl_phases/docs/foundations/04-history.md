# 04 · Collect observation times

[Back](03-trace.md) · [Chapters](README.md) · [Next](05-lookup.md)

The recorded trace can be replayed at every observed change. Live decisions will use their own timer.

**★ Build here** · [View in context](../visual-guide.md#trace)

```text
  speed [0,1,3] + red [0] + at_light [0,2]
★ sample_times_in_window → [0,1,2,3]
```

## Build in `foundations.rs`

Flatten timestamps across the map. Keep the inclusive window, sort and deduplicate.

## Check your work

```rust
#[test]
fn union() {
    assert_eq!(
        street().sample_times_in_window(sec(0), sec(4)),
        vec![sec(0), sec(1), sec(2), sec(3)]
    );
}
```

Run `cargo test -p x_stl_phases --bin foundations`. Second 0 occurs once.

<details>
<summary>Solution · compare after trying</summary>

```rust
/// Returns a sorted list of all sample times in the trace that are within the given time window.
impl Trace {
    pub fn sample_times_in_window(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Vec<DateTime<Utc>> {
        let mut out: Vec<DateTime<Utc>> = self
            .0
            .values()
            .flat_map(|sig| sig.0.iter().map(|s| s.t))
            .filter(|&t| t >= from && t <= to)
            .collect();
        out.sort();
        out.dedup();
        out
    }
}
```

</details>

[Continue →](05-lookup.md)
