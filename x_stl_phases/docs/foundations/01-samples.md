# 01 · Stamp a reading

[Back](00-channels.md) · [Chapters](README.md) · [Next](02-signals.md)

The timestamp belongs to the measurement. The channel name belongs to the trace.

**★ Build here** · [View in context](../visual-guide.md#trace)

```text
  speedometer → 4 mph at 1 s
★ sample(1, 4.) → Sample { t, v } → Signal
```

## Build in `foundations.rs`

Give Sample public fields t (DateTime<Utc>) and v (f64). Derive Debug, Clone and Copy. Write sample(seconds, value) using sec.

## Check your work

```rust
#[test]
fn timestamp() {
    let x = sample(3, 1.5);
    assert_eq!((x.t, x.v), (sec(3), 1.5));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. The constructor preserves the timestamp and value.

<details>
<summary>Solution · compare after trying</summary>

```rust
/// A sample is a timestamped value.
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub t: DateTime<Utc>,
    pub v: f64,
}
fn sample(n: i64, v: f64) -> Sample {
    Sample { t: sec(n), v }
}
```

</details>

[Continue →](02-signals.md)
