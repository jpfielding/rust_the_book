# Foundations 04 — Retain a bounded history

← [03 · Read a trace by row or column](03-trace.md) · [Chapters](README.md) · [05 · Look up a value between readings](05-lookup.md) →

**What you'll have at the end** — A rolling two-second window that preserves a reading from before its left edge.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Keep all previous code. Add this chapter’s items at file scope.

The **trace** is the entire trip. The **history** is what the live monitor keeps. A rule looking back two seconds at second 5 needs the speed at second 3. The frame at 3 contains only distance. If you drop everything before 3, you lose the speed of 30 observed at 2.

| After receiving | Window | Frames retained | Speed at left edge |
|---|---|---|---|
| 3 | [1, 3] | 0, 2, 3 | 80 from second 0 |
| 4 | [2, 4] | 2, 3, 4 | 30 from second 2 |
| 5 | [3, 5] | 3, 4, 5 | 30 carried into frame 3 |

Only the history copy carries values forward. A carried value preserves the last known level and loses its original measurement time. Keep that timestamp too if you later need a freshness check.

## 1. Set the retention horizon

Use `VecDeque<Frame>` as a ring buffer. The horizon is the maximum lookback across rules. Here it is two seconds. Strictly increasing integer seconds bound the retained length to at most three frames after each push, including the boundary frame. A faster clock or multiple readings per timestamp changes that calculation.

Type this outline once. Replace each `todo!()` as you work through the steps.

```rust
use std::collections::VecDeque;
struct History {
    horizon: u64,
    frames: VecDeque<Frame>,
}
impl History {
    fn new(horizon: u64) -> Self { todo!() }
    fn push(&mut self, f: Frame) -> Result<(), OutOfOrder> { todo!() }
}
```

## 2. Validate and append

Reject duplicate or decreasing times before changing the deque. Compute `cutoff = f.at.saturating_sub(self.horizon)` before moving `f` into the back.

## 3. Evict without losing the boundary

While the second frame is at or before the cutoff, pop the front. Carry each of its values into the new front only when that channel is absent there. The second-frame condition keeps one predecessor if the window starts in a gap. Test the first five rows by hand before writing the loop.

## Check your work

Add this test at file scope. Run the whole binary’s test suite from the workspace root.

```rust
#[test]
fn preserve_the_left_boundary() -> Result<(), OutOfOrder> {
    let mut h = History::new(2);
    for f in trip().0.into_iter().take(5) {
        h.push(f)?;
    }
    let first = h.frames.front().unwrap();
    assert_eq!(first.at, 3);
    assert_eq!(first.values[&Speed], 30);
    assert_eq!(h.frames.len(), 3);
    assert_eq!(h.push(Frame::new(5, None, None)), Err(OutOfOrder));
    assert_eq!(h.frames.front().unwrap().at, 3);
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

At second 5 the first retained frame is at 3 and carries speed 30. A rejected duplicate leaves it there.

<details><summary>Hint · How do I preserve a newer observation?</summary>

`first.values.entry(channel).or_insert(value)` leaves an existing reading alone. `get(1)` looks at the second frame without removing the first.

</details>

<details><summary>Solution · Retain a bounded history</summary>

Keep the test above. Replace only this chapter’s implementation with the following code.

```rust
// 04 — History
use std::collections::VecDeque;
struct History {
    horizon: u64,
    frames: VecDeque<Frame>,
}
impl History {
    fn new(horizon: u64) -> Self {
        Self {
            horizon,
            frames: VecDeque::new(),
        }
    }
    fn push(&mut self, f: Frame) -> Result<(), OutOfOrder> {
        if self.frames.back().is_some_and(|last| f.at <= last.at) {
            return Err(OutOfOrder);
        }
        let cutoff = f.at.saturating_sub(self.horizon);
        self.frames.push_back(f);
        // Keep the last frame at or before the cutoff, including held sparse values.
        while self.frames.get(1).is_some_and(|next| next.at <= cutoff) {
            if let Some(old) = self.frames.pop_front()
                && let Some(first) = self.frames.front_mut()
            {
                for (channel, value) in old.values {
                    first.values.entry(channel).or_insert(value);
                }
            }
        }
        Ok(())
    }
}
```

</details>

---

← [03 · Read a trace by row or column](03-trace.md) · [Chapters](README.md) · [05 · Look up a value between readings](05-lookup.md) →
