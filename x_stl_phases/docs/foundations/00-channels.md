# 00 · Name the channels

[Object map](README.md#object-map) · [Chapters](README.md) · [Next](01-samples.md)

A channel is the string used to find a signal. Two devices can publish to different keys without agreeing on a sampling rate.

Use the familiar STL objects to build two policy sets. When the vehicle stops, replace travel checks with camera checks and keep separate results for speed and range.

Read the [dependency setup](../README.md) first.

## Build in `foundations.rs`

Import the same clock and map as the demo. Define DIST and SPEED as string constants. Write sec(i64) to turn fixture offsets into UTC instants. Only the test data uses whole seconds.

## Check your work

```rust
#[test]
fn clock() {
    assert_ne!(DIST, SPEED);
    assert_eq!(sec(4) - sec(1), Duration::seconds(3));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. The two keys differ and the timestamps are three seconds apart.

<details>
<summary>Solution · compare after trying</summary>

```rust
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
const DIST: &str = "distance";
const SPEED: &str = "speed";
fn sec(n: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(n, 0).unwrap()
}
```

</details>

[Continue →](01-samples.md)
