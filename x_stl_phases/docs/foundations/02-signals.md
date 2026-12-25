# Foundations 02 — Build a signal

← [01 · Record a sample](01-samples.md) · [Chapters](README.md) · [03 · Read a trace by row or column](03-trace.md) →

**What you'll have at the end** — A time-ordered sequence for one channel that rejects duplicate and reversed timestamps.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Keep all previous code. Add this chapter’s items at file scope.

A **signal** describes one quantity over time. Our sampled representation records only the times when the sensor spoke. Later we’ll decide what its value means between those observations. For now, two readings at the same time would make the ordering ambiguous.

## 1. Start an empty signal

Define `OutOfOrder` and `Signal`. Implement `new` with one channel and an empty vector. The sequence owns each sample it accepts.

Type this outline once. Replace each `todo!()` as you work through the steps.

```rust
#[derive(Debug, PartialEq, Eq)]
struct OutOfOrder;

struct Signal {
    channel: Channel,
    samples: Vec<Sample>,
}
impl Signal {
    fn new(channel: Channel) -> Self { todo!() }
    fn push(&mut self, s: Sample) -> Result<(), OutOfOrder> { todo!() }
}
```

## 2. Validate before appending

In `push`, borrow the last sample. If its time is greater than or equal to the incoming time, return `Err(OutOfOrder)` before mutating the vector. An empty signal accepts its first reading at any time. Otherwise append and return `Ok(())`.

## Check your work

Add this test at file scope. Run the whole binary’s test suite from the workspace root.

```rust
#[test]
fn reject_backwards_time() -> Result<(), OutOfOrder> {
    let mut speed = Signal::new(Speed);
    speed.push(Sample { at: 2, value: 30 })?;
    for at in [2, 1] {
        assert_eq!(speed.push(Sample { at, value: 5 }), Err(OutOfOrder));
    }
    assert_eq!(speed.samples.len(), 1);
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

Both rejected inputs leave the original sample intact.

<details><summary>Hint · How do I borrow the last sample?</summary>

`Vec::last` gives `Option<&Sample>`. Use `is_some_and` to check the time without removing the sample.

</details>

<details><summary>Solution · Build a signal</summary>

Keep the test above. Replace only this chapter’s implementation with the following code.

```rust
// 02 — Signals
#[derive(Debug, PartialEq, Eq)]
struct OutOfOrder;

struct Signal {
    channel: Channel,
    samples: Vec<Sample>,
}
impl Signal {
    fn new(channel: Channel) -> Self {
        Self {
            channel,
            samples: Vec::new(),
        }
    }
    fn push(&mut self, s: Sample) -> Result<(), OutOfOrder> {
        if self.samples.last().is_some_and(|last| s.at <= last.at) {
            return Err(OutOfOrder);
        }
        self.samples.push(s);
        Ok(())
    }
}
```

</details>

---

← [01 · Record a sample](01-samples.md) · [Chapters](README.md) · [03 · Read a trace by row or column](03-trace.md) →
