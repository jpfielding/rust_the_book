# Foundations 05 — Read a signal as of a decision time

← [04 · Bound each signal’s history](04-history.md) · [Chapters](README.md) · [06 · Combine evidence across signals](06-rules.md) →

**What you'll have at the end** — Distinguish missing, fresh and stale evidence without looking ahead.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Add a second `impl Signal` block.

## 1. Pick a time before picking a value

Suppose the coordinator is evaluating second 5. The speed ring contains a reading at 4 and another at 8. A plain “latest value” lookup would use the future. Search backward for the newest sample with `at <= t`. If none qualifies, return `Missing`.

## 2. Give each producer a freshness budget

Use **zero-order hold** between updates, with an expiry. For this exercise distance can be two seconds old and speed one second old. Age equal to the limit is valid. Preserve the actual sample inside `Fresh` or `Stale` so the caller can explain the decision.

| Speed readings | Query | Answer |
|---|---|---|
| 4 → 5, 8 → 60 | 3 | Missing |
| same | 5 | Fresh, observed at 4 |
| same | 6 | Stale, observed at 4 |

## 3. Respect retention

`Signal::at` answers from retained evidence. After a close, only ask it about times inside that decision’s lookback. A sample just before the left edge may supply the held value. The ring cannot reconstruct arbitrary earlier history.

## Write the code

Add this outline at file scope and fill in each placeholder in the order described above.

```rust
// 05 — As-of lookup
#[derive(Debug, PartialEq, Eq)]
enum Reading {
    Missing,
    Stale(Sample),
    Fresh(Sample),
}
impl Signal {
    fn at(&self, t: u64) -> Reading { todo!() }
}
```

## Check your work

Add the following at file scope. Run the commands from the workspace root.

```rust
#[test]
fn no_future_or_expired_values() -> Result<(), OutOfOrder> {
    let mut speed = Signal::new(Speed);
    let s = Sample { at: 4, value: 5 };
    speed.push(s)?;
    speed.push(Sample { at: 8, value: 60 })?;
    assert_eq!(speed.at(3), Reading::Missing);
    assert_eq!(speed.at(5), Reading::Fresh(s));
    assert_eq!(speed.at(6), Reading::Stale(s));
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

The same observation is fresh at 5 and stale at 6. The future reading cannot change either answer.

<details><summary>Hint · What to watch for</summary>

Filter out the future before subtracting timestamps. `find` returns a reference and `copied` gives an owned sample.

</details>

<details><summary>Solution · Read a signal as of a decision time</summary>

Keep the tests above. Replace this chapter’s outline with the following implementation.

```rust
// 05 — As-of lookup
#[derive(Debug, PartialEq, Eq)]
enum Reading {
    Missing,
    Stale(Sample),
    Fresh(Sample),
}
impl Signal {
    fn at(&self, t: u64) -> Reading {
        let max_age = match self.channel {
            Distance => 2,
            Speed => 1,
        };
        match self.samples.iter().rev().find(|s| s.at <= t).copied() {
            None => Reading::Missing,
            Some(s) if t - s.at > max_age => Reading::Stale(s),
            Some(s) => Reading::Fresh(s),
        }
    }
}
```

</details>

---

← [04 · Bound each signal’s history](04-history.md) · [Chapters](README.md) · [06 · Combine evidence across signals](06-rules.md) →
