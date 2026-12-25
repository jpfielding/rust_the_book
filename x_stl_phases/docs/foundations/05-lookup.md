# Foundations 05 — Look up a value between readings

← [04 · Retain a bounded history](04-history.md) · [Chapters](README.md) · [06 · Measure a rule over time](06-rules.md) →

**What you'll have at the end** — A lookup that distinguishes a held value, a missing channel and a query outside retained time.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Keep all previous code. Add this chapter’s items at file scope.

A query at second 1 falls between observations at 0 and 2. **Zero-order hold** gives the most recent reading at or before the requested time. The speed at 1 is 80. Looking ahead to the reading at 2 would let future data influence an earlier decision.

Here we assume a reading stays valid until replaced. Real sensors may need a separate expiry rule. Omission in this trace always means no update.

## 1. Reject unanswerable times

Find the newest timestamp. Return `None` for an empty buffer, a future request or a time older than the configured window. The predecessor supports interpolation by holding its value inside the window. Its presence does not extend the public query range.

Type this outline once. Replace each `todo!()` as you work through the steps.

```rust
impl History {
    fn at(&self, channel: Channel, t: u64) -> Option<u32> { todo!() }
}
```

## 2. Search backward

Walk from newest to oldest. Ignore frames later than the query. Skip frames without the channel and return the first value found. If no observation qualifies, return `None`.

## 3. Probe the gap

Use a separate two-frame test with only speed at 0 and only distance at 3. At second 1 you can answer speed but you cannot yet answer distance.

## Check your work

Add this test at file scope. Run the whole binary’s test suite from the workspace root.

```rust
#[test]
fn hold_only_inside_coverage() -> Result<(), OutOfOrder> {
    let mut h = History::new(2);
    h.push(Frame::new(0, None, Some(80)))?;
    h.push(Frame::new(3, Some(2), None))?;
    assert_eq!(h.at(Speed, 1), Some(80));
    assert_eq!(h.at(Distance, 1), None);
    assert_eq!(h.at(Speed, 0), None);
    assert_eq!(h.at(Speed, 4), None);
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

At second 1, speed is 80 and distance is missing. Both second 0 and second 4 are outside the query range for this test.

<details><summary>Hint · Which iterator stops at the first available value?</summary>

Use `iter().rev()` with `filter` and `find_map`. A final `copied()` turns a borrowed integer into an owned one.

</details>

<details><summary>Solution · Look up a value between readings</summary>

Keep the test above. Replace only this chapter’s implementation with the following code.

```rust
// 05 — Zero-order hold
impl History {
    fn at(&self, channel: Channel, t: u64) -> Option<u32> {
        let now = self.frames.back()?.at;
        if t > now || t < now.saturating_sub(self.horizon) {
            return None;
        }
        self.frames
            .iter()
            .rev()
            .filter(|f| f.at <= t)
            .find_map(|f| f.values.get(&channel).copied())
    }
}
```

</details>

---

← [04 · Retain a bounded history](04-history.md) · [Chapters](README.md) · [06 · Measure a rule over time](06-rules.md) →
