# 00 · Name the channels

[Back](README.md) · [Chapters](README.md) · [Next](01-samples.md)

The speedometer and traffic light share a clock but publish independently.

**★ Build here** · [View in context](../visual-guide.md#trace)

```text
★ SPEED → "speed"    RED → "red"
★ sec(2) → UTC instant shared by both timelines
```

## Build in `foundations.rs`

Follow [setup](../README.md) first. Import the demo’s chrono types and HashMap. Define two string constants and a sec(i64) helper for fixture times. Red is 1, clear is 0. Speeds are in mph.

## Check your work

```rust
#[test]
fn clock() {
    assert_ne!(RED, SPEED);
    assert_eq!(sec(4) - sec(1), Duration::seconds(3));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. The keys differ and the clock advances by three seconds.

<details>
<summary>Solution · compare after trying</summary>

```rust
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
const RED: &str = "red";
const SPEED: &str = "speed";
fn sec(n: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(n, 0).unwrap()
}
```

</details>

[Continue →](01-samples.md)
