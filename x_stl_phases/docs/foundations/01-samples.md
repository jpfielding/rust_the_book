# 01 · Stamp one measurement

[Back](00-channels.md) · [Chapters](README.md) · [Next](02-signals.md)

Keep the channel name outside the observation. The same sample type works for metres and metres per second.

## Build in `foundations.rs`

Declare the public Sample from the demo with fields t and v. Derive Debug, Clone and Copy. Add a fixture constructor sample(seconds, value).

## Check your work

```rust
#[test]
fn timestamp() {
    let x = sample(3, 1.5);
    assert_eq!((x.t, x.v), (sec(3), 1.5));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. A measurement retains its own UTC time.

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
