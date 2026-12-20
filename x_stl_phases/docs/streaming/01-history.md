# Streaming 01 — Keep the last three frames

← [00 · Build a ten-frame trace](00-frames.md) · [Chapters](README.md) · [02 · Switch rules with one signal](02-selector.md) →

**What you'll have at the end** — A bounded queue that rejects bad ticks without losing a frame.

**Before you start** — Continue from [00 · Build a ten-frame trace](00-frames.md).

**Where your code goes** — `x_stl_phases/src/bin/streaming.rs`. Keep the trace. Add `History` and `Error` at file scope. Run commands from the workspace root.

## 1. Define what a valid window means

Accept one owned frame at a time. Keep the most recent three for now. Reject a first tick other than zero, duplicates, reversals and gaps before changing anything. A missing second would invalidate our window arithmetic.

Give the caller a way to ask for the last N frames in chronological order. Require a full window. Distinguish a valid request still warming up from an impossible request larger than the logical limit. Reject zero widths.

## 2. Write the storage layer

```rust
#[derive(Debug, PartialEq, Eq)]
enum Error { BadWidth, BadTick, Overflow }

struct History {
    limit: usize,
    frames: VecDeque<Frame>,
}

impl History {
    fn new(limit: usize) -> Result<Self, Error> { todo!() }
    fn push(&mut self, frame: Frame) -> Result<(), Error> { todo!() }
    fn last(&self, n: usize) -> Result<Option<Vec<&Frame>>, Error> { todo!() }
}

#[test]
fn ring_wraps_without_losing_order() -> Result<(), Error> {
    let mut h = History::new(3)?;
    let frames = trace();
    h.push(frames[0].clone())?;
    assert_eq!(h.last(3)?, None);
    assert_eq!(h.last(4), Err(Error::BadWidth));
    for f in &frames[1..5] { h.push(f.clone())?; }
    assert_eq!(h.push(frames[6].clone()), Err(Error::BadTick));
    let ticks: Vec<_> = h.last(3)?.unwrap().iter().map(|f| f.tick).collect();
    assert_eq!(ticks, [2, 3, 4]);
    Ok(())
}
```

1. Implement `new`. Reject zero and reserve the requested space.
2. Implement `push`. Read the back tick and use `checked_add` to find the expected tick. Validate before eviction. Pop the oldest only when full, then move the frame into the deque.
3. Implement `last`. Validate the width first. Return `Ok(None)` during warm-up. Otherwise skip the older prefix and collect references in time order. This first version allocates a small vector per read. The frames stay in place.
4. Run the test, then add the boundary cases below. Keep the clones in the test fixture. The pipeline will consume each frame by value.

**Test** — After ticks 0 through 4, reading three gives 2, 3, 4. Reading two gives 3, 4. Reject tick 6, then accept 5. Verify the retained ticks are 3, 4, 5. Repeat with capacity one.

**Think** — Who owns a frame while a rule reads it? Can you append another while that borrow is live?

## Check your work

```sh
cargo test -p x_stl_phases --bin streaming ring_wraps_without_losing_order
```

Rejecting tick 6 leaves ticks 2, 3 and 4 in the ring.

## Compare your work

<details><summary>Hint 1 · Nudge</summary>

Imagine a queue with one entrance and one exit. Decide which end represents now.

</details>
<details><summary>Hint 2 · APIs</summary>

Look up `VecDeque`, `pop_front`, `push_back` and `iter`. Allocation capacity can exceed the requested limit. A deque can also grow. Enforce your own limit before pushing.

</details>
<details><summary>Hint 3 · Shape</summary>

Give History a logical limit and a deque of Frames. Let a window borrow Frames. Iterating across a wrapped deque avoids copying it into a contiguous vector.

</details>

<details><summary>Solution · Validate before eviction</summary>

Replace `impl History` and add the boundary test below. Keep the original wrap test. The tick check happens before `pop_front`, so even a full ring survives an invalid input unchanged.

```rust
impl History {
    fn new(limit: usize) -> Result<Self, Error> {
        if limit == 0 {
            return Err(Error::BadWidth);
        }
        Ok(Self {
            limit,
            frames: VecDeque::with_capacity(limit),
        })
    }
    fn push(&mut self, frame: Frame) -> Result<(), Error> {
        let expected = match self.frames.back() {
            None => 0,
            Some(prev) => prev.tick.checked_add(1).ok_or(Error::Overflow)?,
        };
        if frame.tick != expected {
            return Err(Error::BadTick);
        }
        if self.frames.len() == self.limit {
            self.frames.pop_front();
        }
        self.frames.push_back(frame);
        Ok(())
    }
    fn last(&self, n: usize) -> Result<Option<Vec<&Frame>>, Error> {
        if n == 0 || n > self.limit {
            return Err(Error::BadWidth);
        }
        let Some(start) = self.frames.len().checked_sub(n) else {
            return Ok(None);
        };
        Ok(Some(self.frames.range(start..).collect()))
    }
}
#[test]
fn limit_one_and_invalid_widths() -> Result<(), Error> {
    assert!(matches!(History::new(0), Err(Error::BadWidth)));
    let mut h = History::new(1)?;
    assert_eq!(h.last(0), Err(Error::BadWidth));
    for f in trace() {
        let t = f.tick;
        h.push(f)?;
        assert_eq!(h.frames.len(), 1);
        assert_eq!(h.last(1)?.unwrap()[0].tick, t);
    }
    Ok(())
}
```

</details>

---

← [00 · Build a ten-frame trace](00-frames.md) · [Chapters](README.md) · [02 · Switch rules with one signal](02-selector.md) →
