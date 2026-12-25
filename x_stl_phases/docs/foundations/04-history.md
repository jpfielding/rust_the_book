# Foundations 04 — Bound each signal’s history

← [03 · Route independent producers](03-trace.md) · [Chapters](README.md) · [05 · Read a signal as of a decision time](05-lookup.md) →

**What you'll have at the end** — Retain separate rolling histories and reject late or excess input explicitly.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Update `Signal` first, then add `History`.

## 1. Give each signal its own ring

Keep the `Signal` interface from chapter 02. In its implementation, import `std::collections::VecDeque`, change `Vec<Sample>` to `VecDeque<Sample>`, `Vec::new()` to `VecDeque::new()`, `last()` to `back()` and the inner vector’s `push(s)` to `push_back(s)`. Keep `Signal::push` itself. Run the first four tests before proceeding.

## 2. Decide when time is closed

`accept` buffers observations. `close(t)` is a separate instruction from the coordinator. It means “make the decision for t using what has arrived, and never revise it.” After closing t, reject any reading dated at or before t. Reject repeated or backward closes. A sender’s newest timestamp cannot close time on behalf of other senders.

This is an explicit deadline policy. It makes replay deterministic for a given message order, but a delayed reading can miss a decision. If you need to wait for complete data, advance only after every required producer has promised it is finished through t, or define a timeout. Never infer that promise from silence.

## 3. Bound memory without erasing evidence

Our longest rule looks back two seconds. With at most one sample per channel per integer second, that is three positions including both endpoints. Reserve a fourth position for input ahead of the current decision. This educational limit assumes the coordinator closes frequently. When a ring is full, return `Full` before mutation. The caller must handle overload. The final replay stops on an error.

At close, compute `cutoff = t.saturating_sub(LOOKBACK)`. For each signal separately, remove its oldest sample while its **second** sample is still at or before the cutoff. This preserves the last value at the left edge, including its real observation time. With range at 1 and speed at 2, 3, 4 and 5, closing 5 keeps range at 1 and speeds at 3, 4 and 5. Chapter 05 decides whether that old range is usable.

## Write the code

Add this outline at file scope and fill in each placeholder in the order described above.

```rust
// 04 — Bounded history
const LOOKBACK: u64 = 2;
const BUFFER_LIMIT: usize = LOOKBACK as usize + 2;
#[derive(Debug, PartialEq, Eq)]
enum InputError {
    Late,
    OutOfOrder,
    Full,
}
struct History {
    trace: Trace,
    closed: Option<u64>,
}
impl History {
    fn new() -> Self { todo!() }
    fn accept(&mut self, e: Event) -> Result<(), InputError> { todo!() }
    fn close(&mut self, t: u64) -> Result<(), InputError> { todo!() }
}
```

## Check your work

Add the following at file scope. Run the commands from the workspace root.

```rust
#[test]
fn prune_each_signal_separately() -> Result<(), InputError> {
    let mut h = History::new();
    h.accept(event(Rangefinder, 1, 2))?;
    for t in 2..=5 {
        h.accept(event(WheelEncoder, t, 5))?;
    }
    assert_eq!(h.accept(event(WheelEncoder, 6, 0)), Err(InputError::Full));
    h.close(5)?;
    assert_eq!(h.trace.speed.samples[0].at, 3);
    assert_eq!(h.trace.distance.samples[0].at, 1);
    assert_eq!(h.accept(event(Rangefinder, 4, 8)), Err(InputError::Late));
    h.accept(event(WheelEncoder, 6, 0))?;
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

The fifth speed update is refused until the coordinator frees space. A late range update cannot rewrite the prior decision.

<details><summary>Hint · What to watch for</summary>

Use `get(1)` before `pop_front`. Never rewrite a sample’s original time.

</details>

<details><summary>Solution · Update the chapter 02 signal first</summary>

Replace the chapter 02 implementation and keep its test.

```rust
// 02 — Signals
#[derive(Debug, PartialEq, Eq)]
struct OutOfOrder;

use std::collections::VecDeque;
struct Signal {
    channel: Channel,
    samples: VecDeque<Sample>,
}
impl Signal {
    fn new(channel: Channel) -> Self {
        Self {
            channel,
            samples: VecDeque::new(),
        }
    }
    fn push(&mut self, s: Sample) -> Result<(), OutOfOrder> {
        if self.samples.back().is_some_and(|last| s.at <= last.at) {
            return Err(OutOfOrder);
        }
        self.samples.push_back(s);
        Ok(())
    }
}
```

</details>

<details><summary>Solution · Bound each signal’s history</summary>

Keep the tests above. Replace this chapter’s outline with the following implementation.

```rust
// 04 — Bounded history
const LOOKBACK: u64 = 2;
const BUFFER_LIMIT: usize = LOOKBACK as usize + 2;
#[derive(Debug, PartialEq, Eq)]
enum InputError {
    Late,
    OutOfOrder,
    Full,
}
struct History {
    trace: Trace,
    closed: Option<u64>,
}
impl History {
    fn new() -> Self {
        Self {
            trace: Trace::new(),
            closed: None,
        }
    }
    fn accept(&mut self, e: Event) -> Result<(), InputError> {
        if self.closed.is_some_and(|t| e.sample.at <= t) {
            return Err(InputError::Late);
        }
        let signal = match e.source.channel() {
            Distance => &self.trace.distance,
            Speed => &self.trace.speed,
        };
        if signal.samples.len() >= BUFFER_LIMIT {
            return Err(InputError::Full);
        }
        self.trace.ingest(e).map_err(|_| InputError::OutOfOrder)
    }
    fn close(&mut self, t: u64) -> Result<(), InputError> {
        if self.closed.is_some_and(|last| t <= last) {
            return Err(InputError::Late);
        }
        let cutoff = t.saturating_sub(LOOKBACK);
        for signal in [&mut self.trace.distance, &mut self.trace.speed] {
            while signal.samples.get(1).is_some_and(|s| s.at <= cutoff) {
                signal.samples.pop_front();
            }
        }
        self.closed = Some(t);
        Ok(())
    }
}
```

</details>

---

← [03 · Route independent producers](03-trace.md) · [Chapters](README.md) · [05 · Read a signal as of a decision time](05-lookup.md) →
