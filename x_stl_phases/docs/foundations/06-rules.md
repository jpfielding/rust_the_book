# Foundations 06 — Measure a rule over time

← [05 · Look up a value between readings](05-lookup.md) · [Chapters](README.md) · [07 · Switch phases and replay the trip](07-phases.md) →

**What you'll have at the end** — A signed speed margin for every frame, including an unknown first result.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Keep all previous code. Add this chapter’s items at file scope.

The vehicle may enter inspection only after speed has stayed at or below 10 cm/s for two seconds. For a single reading the **robustness margin** is `10 − speed` in cm/s. Positive means spare margin, negative means a violation, and zero satisfies this inclusive cap.

For a past-time **Historically** rule, take the smallest margin on the closed interval from `now − 2` to `now`. With held values, the only places to check are the left endpoint and subsequent changes.

| Now | Window | Speeds to consider | Worst margin |
|---|---|---|---|
| 3 | [1, 3] | 80, 30, 30 | −70 |
| 5 | [3, 5] | 30, 5, 0 | −20 |
| 6 | [4, 6] | 5, 0, 0 | +5 |

At second 5 the current speed is zero. The earlier speed of 30 still prevents entry.

## 1. Describe the predicate

Create `SLOW` with channel Speed, limit 10 and duration 2. Pass `SLOW.seconds` into the history constructor. When you add more rules, allocate for the largest required lookback.

Type this outline once. Replace each `todo!()` as you work through the steps.

```rust
#[derive(Clone, Copy)]
struct Cap {
    channel: Channel,
    limit: u32,
    seconds: u64,
}
const SLOW: Cap = Cap {
    channel: Speed,
    limit: 10,
    seconds: 2,
};
impl Cap {
    fn margin(self, h: &History) -> Option<i64> { todo!() }
}
```

## 2. Determine coverage

Use `checked_sub` to find the start of a full window. Before two seconds have elapsed, report `None`. A lookup outside the retained window or before the first reading also gives `None`.

## 3. Find the worst margin

Convert both operands to `i64` before subtracting so a violation can be negative. Score the held value at the left endpoint first. Then score each later frame through now and keep the minimum. Propagate missing evidence with `?`. This straightforward version may scan the deque more than once.

## Check your work

Add this test at file scope. Run the whole binary’s test suite from the workspace root.

```rust
#[test]
fn the_left_edge_controls_the_margin() -> Result<(), OutOfOrder> {
    let mut h = History::new(SLOW.seconds);
    let mut margins = Vec::new();
    for f in trip().0 {
        h.push(f)?;
        margins.push(SLOW.margin(&h));
    }
    assert_eq!(
        margins,
        [
            None,
            Some(-70),
            Some(-70),
            Some(-20),
            Some(-20),
            Some(5),
            Some(-50)
        ]
    );
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

The margin changes from −20 at second 5 to +5 at second 6. The final reading gives −50.

<details><summary>Hint · Why are there two different subtraction methods?</summary>

Retention can saturate at the start of time. A rule requires the full duration, so underflow during evaluation must yield `None`.

</details>

<details><summary>Solution · Measure a rule over time</summary>

Keep the test above. Replace only this chapter’s implementation with the following code.

```rust
// 06 — Temporal rules
#[derive(Clone, Copy)]
struct Cap {
    channel: Channel,
    limit: u32,
    seconds: u64,
}
const SLOW: Cap = Cap {
    channel: Speed,
    limit: 10,
    seconds: 2,
};
impl Cap {
    fn margin(self, h: &History) -> Option<i64> {
        let now = h.frames.back()?.at;
        let lo = now.checked_sub(self.seconds)?;
        let score = |t| Some(i64::from(self.limit) - i64::from(h.at(self.channel, t)?));
        let mut worst = score(lo)?;
        for f in h.frames.iter().filter(|f| f.at > lo) {
            worst = worst.min(score(f.at)?);
        }
        Some(worst)
    }
}
```

</details>

---

← [05 · Look up a value between readings](05-lookup.md) · [Chapters](README.md) · [07 · Switch phases and replay the trip](07-phases.md) →
