# Foundations 03 — Read a trace by row or column

← [02 · Build a signal](02-signals.md) · [Chapters](README.md) · [04 · Retain a bounded history](04-history.md) →

**What you'll have at the end** — Seven frames that you can also read as five speed samples.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Keep all previous code. Add this chapter’s items at file scope.

A **frame** groups the observations that arrived together. A **trace** is the sequence of frames in time order. Read across a row to see one frame. Read down a column, skipping blanks, to see one sampled signal.

| Second | Distance (m) | Speed (cm/s) |
|---:|---:|---:|
| 0 | 9 | 80 |
| 2 | 3 | 30 |
| 3 | 2 | — |
| 4 | — | 5 |
| 5 | 1 | 0 |
| 6 | 1 | — |
| 8 | 5 | 60 |

A dash means no update. The zero at second 5 is a real reading. Times are whole seconds from the start of this trip.

## 1. Construct the rows

Store only present values in each frame. Implement `Frame::new` with two `if let Some(value)` checks. Build `trip` from the table. For second 3 write `Frame::new(3, Some(2), None)`.

Type this outline once. Replace each `todo!()` as you work through the steps.

```rust
use std::collections::BTreeMap;
#[derive(Debug, PartialEq, Eq)]
struct Frame {
    at: u64,
    values: BTreeMap<Channel, u32>,
}
impl Frame {
    fn new(at: u64, distance: Option<u32>, speed: Option<u32>) -> Self { todo!() }
}
struct Trace(Vec<Frame>);
impl Trace {
    fn signal(&self, channel: Channel) -> Result<Signal, OutOfOrder> { todo!() }
}
fn trip() -> Trace { todo!() }
```

## 2. Extract the column

In `Trace::signal`, borrow each frame in order. When the requested key exists, pair the frame time with the value and call the checked `Signal::push`. Propagate an ordering error with `?`. Keep the trace available for a second projection.

## 3. Compare the two views

Print or assert the speed times, then repeat for distance. The raw trace is a fixture. Each projection checks its own time order. The live history in the next chapter checks every frame, even if different channels arrive.

## Check your work

Add this test at file scope. Run the whole binary’s test suite from the workspace root.

```rust
#[test]
fn project_one_column() -> Result<(), OutOfOrder> {
    let speed = trip().signal(Speed)?;
    let times: Vec<_> = speed.samples.iter().map(|s| s.at).collect();
    assert_eq!(times, [0, 2, 4, 5, 8]);
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

The speed timestamps are 0, 2, 4, 5 and 8. Distance has six observations, with no update at 4.

<details><summary>Hint · What does the map return?</summary>

`get(&channel)` gives `Option<&u32>`. Pattern-match `Some(&value)` to copy only the integer.

</details>

<details><summary>Solution · Read a trace by row or column</summary>

Keep the test above. Replace only this chapter’s implementation with the following code.

```rust
// 03 — Frames and traces
use std::collections::BTreeMap;
#[derive(Debug, PartialEq, Eq)]
struct Frame {
    at: u64,
    values: BTreeMap<Channel, u32>,
}
impl Frame {
    fn new(at: u64, distance: Option<u32>, speed: Option<u32>) -> Self {
        let mut values = BTreeMap::new();
        if let Some(d) = distance {
            values.insert(Distance, d);
        }
        if let Some(s) = speed {
            values.insert(Speed, s);
        }
        Self { at, values }
    }
}
struct Trace(Vec<Frame>);
impl Trace {
    fn signal(&self, channel: Channel) -> Result<Signal, OutOfOrder> {
        let mut result = Signal::new(channel);
        for f in &self.0 {
            if let Some(&value) = f.values.get(&channel) {
                result.push(Sample { at: f.at, value })?;
            }
        }
        Ok(result)
    }
}
fn trip() -> Trace {
    Trace(vec![
        Frame::new(0, Some(9), Some(80)),
        Frame::new(2, Some(3), Some(30)),
        Frame::new(3, Some(2), None),
        Frame::new(4, None, Some(5)),
        Frame::new(5, Some(1), Some(0)),
        Frame::new(6, Some(1), None),
        Frame::new(8, Some(5), Some(60)),
    ])
}
```

</details>

---

← [02 · Build a signal](02-signals.md) · [Chapters](README.md) · [04 · Retain a bounded history](04-history.md) →
