# Foundations 06 — Combine evidence across signals

← [05 · Read a signal as of a decision time](05-lookup.md) · [Chapters](README.md) · [07 · Orchestrate phase changes](07-phases.md) →

**What you'll have at the end** — Require a current range and two seconds of low speed for arrival.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Add the decision type and two free functions.

## 1. Specify what each input must prove

**Arrival** requires distance ≤ 2 m at the decision time and speed ≤ 10 cm/s throughout the previous two seconds. The rangefinder only needs a fresh current value. The encoder needs coverage at three integer instants. Neither producer knows the other exists.

## 2. Compute the worst speed margin

Start at `t.checked_sub(LOOKBACK)?`. For each second through t, use `speed.at(second)`. Require fresh evidence at every point. Return `None` for incomplete coverage. Otherwise return the smallest signed `10 − speed` margin. Convert to `i64` before subtraction. A margin of zero passes. This exercise evaluates discrete seconds. Finer timestamps need a corresponding time model.

## 3. Combine the answers

Check distance first. A fresh reading above 2 already rules out arrival, so return `Stay` without reading speed. If distance is missing or stale, return `Wait`. For a fresh near reading, use the speed margin to choose `Switch`, `Stay` or `Wait`. Both Stay and Wait preserve the phase. Only Stay gives a definite negative answer.

At second 6, a speed of 5 observed at 4 is stale by itself. Add a zero at 5 and the three speed values become 5, 0, 0. The worst margin is +5. A range observation at 5 can authorize the decision at 6.

## Write the code

Add this outline at file scope and fill in each placeholder in the order described above.

```rust
// 06 — Coordinate a decision
#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Wait,
    Stay,
    Switch,
}
fn slow_margin(speed: &Signal, t: u64) -> Option<i64> { todo!() }
fn arrival(trace: &Trace, t: u64) -> Decision { todo!() }
```

## Check your work

Add the following at file scope. Run the commands from the workspace root.

```rust
#[test]
fn evidence_must_cover_the_window() -> Result<(), OutOfOrder> {
    let mut trace = Trace::new();
    trace.ingest(event(Rangefinder, 5, 1))?;
    trace.ingest(event(WheelEncoder, 4, 5))?;
    assert_eq!(arrival(&trace, 6), Decision::Wait);
    trace.ingest(event(WheelEncoder, 5, 0))?;
    assert_eq!(slow_margin(&trace.speed, 6), Some(5));
    assert_eq!(arrival(&trace, 6), Decision::Switch);
    assert_eq!(arrival(&trace, 8), Decision::Wait);
    Ok(())
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

Incomplete speed coverage yields Wait. With the added reading the same query has margin +5 and yields Switch.

<details><summary>Hint · What to watch for</summary>

Use a `let ... else` pattern to leave the loop immediately when a lookup is missing or stale.

</details>

<details><summary>Solution · Combine evidence across signals</summary>

Keep the tests above. Replace this chapter’s outline with the following implementation.

```rust
// 06 — Coordinate a decision
#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Wait,
    Stay,
    Switch,
}
fn slow_margin(speed: &Signal, t: u64) -> Option<i64> {
    let start = t.checked_sub(LOOKBACK)?;
    let mut worst = i64::MAX;
    for second in start..=t {
        let Reading::Fresh(sample) = speed.at(second) else {
            return None;
        };
        worst = worst.min(10 - i64::from(sample.value));
    }
    Some(worst)
}
fn arrival(trace: &Trace, t: u64) -> Decision {
    match trace.distance.at(t) {
        Reading::Fresh(d) if d.value > 2 => Decision::Stay,
        Reading::Fresh(_) => match slow_margin(&trace.speed, t) {
            Some(m) if m >= 0 => Decision::Switch,
            Some(_) => Decision::Stay,
            None => Decision::Wait,
        },
        _ => Decision::Wait,
    }
}
```

</details>

---

← [05 · Read a signal as of a decision time](05-lookup.md) · [Chapters](README.md) · [07 · Orchestrate phase changes](07-phases.md) →
