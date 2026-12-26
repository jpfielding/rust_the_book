# 04 · Find the decision times

[Back](03-trace.md) · [Chapters](README.md) · [Next](05-lookup.md)

A fixed clock can miss short changes. Replay the union of the observed times.

## Build in `foundations.rs`

Implement Trace::sample_times_in_window(from, to). Flatten the timestamps from every signal, filter inclusively, sort and deduplicate.

## Check your work

```rust
#[test]
fn union() {
    assert_eq!(
        yard().sample_times_in_window(sec(2), sec(4)),
        vec![sec(3), sec(4)]
    );
}
```

Run `cargo test -p x_stl_phases --bin foundations`. The interval includes its right endpoint.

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
