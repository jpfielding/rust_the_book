# Streaming 01 — Bound each signal independently

← [00 · Separate observations from decisions](00-events.md) · [Chapters](README.md) · [02 · Select a phase with one signal](02-selector.md) →

**Goal** — Keep fresh evidence without peeking ahead or accepting late readings.

Work in `x_stl_phases/src/bin/streaming.rs`. Keep the earlier tests and apply the edits below.

## 1. Generalize the Foundations signal

Keep chapter 00. Add `Sample<T>` and `Signal<T>` so a queue can carry a phase, flag or number. The tuple struct’s `.0` is its deque. Implement `push` by checking the newest sample in **that queue**, rejecting duplicate or earlier timestamps, then checking capacity before appending. Implement `at` by searching backwards for the newest sample at or before the requested time. Return Missing if absent and Stale if its age exceeds `max_age`. Equality is fresh. Preserve the original timestamp.

## 2. Retain the left boundary

In `prune`, discard the oldest observation while the second observation is at or before the cutoff. A reading at 0 may be the last known value at 1. Keep its original time so a later lookup can still detect expiry. Only query times covered by the retained history.

## 3. Route one event and close one deadline

Initialize six empty signals and `closed: None`. In `accept`, reject any observation at or before the last deadline with `Late`, then route the value into just its own queue. In `close`, reject duplicate or backward deadlines first. Prune each queue at `t.saturating_sub(LOOKBACK)`, then record the deadline. A future speed must never evict another producer’s evidence.

Use five seconds of lookback for now. With distinct integer timestamps a queue needs at most six samples for the inclusive window, counting its left anchor. Reserve a seventh slot for one arrival before the next close. If a producer gets further ahead and fills the ring, report `Full` without dropping evidence. This is a hard limit, not a promise that every arrival schedule fits. Chapter 04 derives the five.

## Write the code

Add the following items at file scope, replacing the items identified above. Fill each `todo!()` yourself.

```rust
// 01 — One bounded queue per channel
use std::collections::VecDeque;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sample<T> {
    at: u64,
    value: T,
}
#[derive(Debug, PartialEq, Eq)]
enum Reading<T> {
    Missing,
    Stale(Sample<T>),
    Fresh(Sample<T>),
}
use Reading::*;
#[derive(Debug, PartialEq, Eq)]
enum InputError {
    Late,
    OutOfOrder,
    Full,
}

#[derive(Debug, PartialEq, Eq)]
struct Signal<T>(VecDeque<Sample<T>>);
impl<T: Copy> Signal<T> {
    fn new() -> Self {
        todo!()
    }
    fn push(&mut self, at: u64, value: T, limit: usize) -> Result<(), InputError> {
        todo!()
    }
    fn prune(&mut self, cutoff: u64) {
        todo!()
    }
    fn at(&self, t: u64, max_age: u64) -> Reading<T> {
        todo!()
    }
}

const RANGE_AGE: u64 = 2;
const LOOKBACK: u64 = 5;
const LIMIT: usize = LOOKBACK as usize + 2;
struct History {
    closed: Option<u64>,
    mode: Signal<Phase>,
    start: Signal<bool>,
    distance: Signal<u32>,
    done: Signal<bool>,
    speed: Signal<u32>,
    camera: Signal<bool>,
}
impl History {
    fn new() -> Self {
        todo!()
    }
    fn accept(&mut self, at: u64, event: Event) -> Result<(), InputError> {
        todo!()
    }
    fn close(&mut self, t: u64) -> Result<(), InputError> {
        todo!()
    }
}
```

## Check your work

Add these checks at file scope.

```rust
#[test]
fn observations_are_ordered_per_channel() -> Result<(), InputError> {
    let mut h = History::new();
    h.accept(4, Speed(5))?;
    h.accept(3, Distance(2))?;
    assert_eq!(h.accept(3, Speed(0)), Err(InputError::OutOfOrder));
    assert_eq!(h.accept(4, Speed(0)), Err(InputError::OutOfOrder));
    h.close(3)?;
    assert_eq!(h.speed.at(3, 1), Missing);
    assert_eq!(h.accept(3, Camera(true)), Err(InputError::Late));
    assert_eq!(h.close(3), Err(InputError::Late));
    h.close(6)?;
    assert!(matches!(h.speed.at(6, 1), Stale(Sample { at: 4, .. })));
    Ok(())
}

#[test]
fn preserve_an_anchor_and_reject_overflow() -> Result<(), InputError> {
    let mut h = History::new();
    for t in 0..LIMIT as u64 {
        h.accept(t, Speed(0))?;
    }
    assert_eq!(h.accept(LIMIT as u64, Speed(1)), Err(InputError::Full));
    assert_eq!(h.speed.0.len(), LIMIT);
    h.accept(0, Distance(8))?;
    h.close(6)?;
    assert_eq!(h.speed.0[0].at, 1);
    assert_eq!(h.distance.0[0].at, 0);
    h.accept(7, Speed(1))?;
    Ok(())
}
```

From the workspace root, run `cargo test -p x_stl_phases --bin streaming`. Expect 3 passing tests.

<details><summary>Hint · Where to look</summary>

The second-oldest timestamp tells you whether removing the front would lose the anchor.

</details>

<details><summary>Solution · Bound each signal independently</summary>

Each producer has its own ordering check. The deadline is the only shared time boundary.

```rust
// 01 — One bounded queue per channel
use std::collections::VecDeque;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sample<T> {
    at: u64,
    value: T,
}
#[derive(Debug, PartialEq, Eq)]
enum Reading<T> {
    Missing,
    Stale(Sample<T>),
    Fresh(Sample<T>),
}
use Reading::*;
#[derive(Debug, PartialEq, Eq)]
enum InputError {
    Late,
    OutOfOrder,
    Full,
}

#[derive(Debug, PartialEq, Eq)]
struct Signal<T>(VecDeque<Sample<T>>);
impl<T: Copy> Signal<T> {
    fn new() -> Self {
        Self(VecDeque::new())
    }
    fn push(&mut self, at: u64, value: T, limit: usize) -> Result<(), InputError> {
        if self.0.back().is_some_and(|s| s.at >= at) {
            return Err(InputError::OutOfOrder);
        }
        if self.0.len() >= limit {
            return Err(InputError::Full);
        }
        self.0.push_back(Sample { at, value });
        Ok(())
    }
    fn prune(&mut self, cutoff: u64) {
        while self.0.get(1).is_some_and(|next| next.at <= cutoff) {
            self.0.pop_front();
        }
    }
    fn at(&self, t: u64, max_age: u64) -> Reading<T> {
        match self.0.iter().rev().find(|s| s.at <= t).copied() {
            None => Missing,
            Some(s) if t - s.at > max_age => Stale(s),
            Some(s) => Fresh(s),
        }
    }
}

const RANGE_AGE: u64 = 2;
const LOOKBACK: u64 = 5;
const LIMIT: usize = LOOKBACK as usize + 2;
struct History {
    closed: Option<u64>,
    mode: Signal<Phase>,
    start: Signal<bool>,
    distance: Signal<u32>,
    done: Signal<bool>,
    speed: Signal<u32>,
    camera: Signal<bool>,
}
impl History {
    fn new() -> Self {
        Self {
            closed: None,
            mode: Signal::new(),
            start: Signal::new(),
            distance: Signal::new(),
            done: Signal::new(),
            speed: Signal::new(),
            camera: Signal::new(),
        }
    }
    fn accept(&mut self, at: u64, event: Event) -> Result<(), InputError> {
        if self.closed.is_some_and(|t| at <= t) {
            return Err(InputError::Late);
        }
        match event {
            Mode(v) => self.mode.push(at, v, LIMIT),
            Start(v) => self.start.push(at, v, LIMIT),
            Distance(v) => self.distance.push(at, v, LIMIT),
            Done(v) => self.done.push(at, v, LIMIT),
            Speed(v) => self.speed.push(at, v, LIMIT),
            Camera(v) => self.camera.push(at, v, LIMIT),
        }
    }
    fn close(&mut self, t: u64) -> Result<(), InputError> {
        if self.closed.is_some_and(|last| t <= last) {
            return Err(InputError::Late);
        }
        let cutoff = t.saturating_sub(LOOKBACK);
        self.mode.prune(cutoff);
        self.start.prune(cutoff);
        self.distance.prune(cutoff);
        self.done.prune(cutoff);
        self.speed.prune(cutoff);
        self.camera.prune(cutoff);
        self.closed = Some(t);
        Ok(())
    }
}
```

</details>

← [00 · Separate observations from decisions](00-events.md) · [Chapters](README.md) · [02 · Select a phase with one signal](02-selector.md) →
