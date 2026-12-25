# Streaming 04 — Size history for nested windows

← [03 · Give each phase its own guard](03-guards.md) · [Chapters](README.md) · [05 · Replay both drivers](05-replay.md) →

**Goal** — Compare a visit-local rule with a continuous rule across re-entry.

Work in `x_stl_phases/src/bin/streaming.rs`. Keep the earlier tests and apply the edits below.

## 1. Replace the provisional bound

Delete only `const LOOKBACK: u64 = 5;` from chapter 01. Keep `RANGE_AGE` and `LIMIT`. Add the constants below. Settled needs two elapsed seconds, including both endpoints. Recent pause asks whether any such run ended in the last four integer instants. The earliest ending is three seconds back. Add the nested spans and take the maximum with the distance guard's lookback. The two endpoints are included once. At 9 s the possible runs cover 4–6, 5–7, 6–8 and 7–9.

The oldest retained sample also covers point lookups for infrequent channels. Its real timestamp determines freshness. Here every queue shares the largest bound. Shorter per-channel bounds are an optional refinement.

## 2. Check every second of evidence

Implement `slow_window`. The first required instant is `t - (SLOW_SECONDS + span)`. Use checked arithmetic. Return Warming on underflow or if that instant precedes `entered`. Visit each integer second through `t` with speed freshness 1 s. Missing or stale evidence anywhere gives Unknown, even after a qualifying run. Count consecutive speeds ≤ 10 cm/s. Reset the count above 10. Remember whether any run reaches three instants, then return Pass or Fail after checking the full window.

For Settled, use the current entry time and zero outer span. For Recent pause, use epoch 0 and `ENDING_SPAN`. A local window limits the times evaluated. A still-fresh value held at entry can supply the first instant.

## 3. Switch the rule set

In `handle`, replace the assignment that builds a vector containing only `base_rule` with `let rules = active_rules(&self.h, self.visit, t);`. Always run the base rule. Append Settled and Recent pause in that order only while Inspecting. At second 5, Selector sees the fast reading from 2 s still fresh at 3 s, but Guards entered at 4 and is warming. At second 6 the timer alone makes Settled pass. At 9, Guards starts a fresh visit and can still prove the earlier pause.

## Write the code

Add the following items at file scope, replacing the items identified above. Fill each `todo!()` yourself.

```rust
// 04 — Local and continuous windows
const SLOW_SECONDS: u64 = 2;
const ENDING_SPAN: u64 = 3;
const NESTED: u64 = SLOW_SECONDS + ENDING_SPAN;
const LOOKBACK: u64 = if RANGE_AGE > NESTED {
    RANGE_AGE
} else {
    NESTED
};
fn slow_window(h: &History, t: u64, entered: u64, span: u64) -> Verdict {
    todo!()
}
fn active_rules(h: &History, visit: Visit, t: u64) -> Vec<Rule> {
    todo!()
}
```

## Check your work

Add these checks at file scope.

```rust
#[test]
fn timer_and_reentry() -> Result<(), InputError> {
    let mut p = Pipeline::new(guards);
    let mut reports = Vec::new();
    for m in trip() {
        if let Some(r) = p.handle(m)? {
            reports.push(r);
        }
    }
    assert_eq!(reports[5].rules[1], ("Settled", Warming));
    assert_eq!(reports[6].rules[1], ("Settled", Pass));
    assert_eq!(
        reports[9].rules,
        [
            ("Camera", Fail),
            ("Settled", Warming),
            ("Recent pause", Pass)
        ]
    );
    Ok(())
}
#[test]
fn a_gap_in_the_middle_matters() -> Result<(), InputError> {
    let mut h = History::new();
    h.accept(0, Speed(0))?;
    h.accept(3, Speed(0))?;
    h.close(3)?;
    assert_eq!(slow_window(&h, 3, 1, 0), Unknown);
    Ok(())
}
```

From the workspace root, run `cargo test -p x_stl_phases --bin streaming`. Expect 8 passing tests.

<details><summary>Hint · Where to look</summary>

Three consecutive integer instants span two seconds. The two windows differ only in where counting may start.

</details>

<details><summary>Solution · Size history for nested windows</summary>

A full speed scan can prove a pause from a previous visit. Settled checks only the current visit.

```rust
// 04 — Local and continuous windows
const SLOW_SECONDS: u64 = 2;
const ENDING_SPAN: u64 = 3;
const NESTED: u64 = SLOW_SECONDS + ENDING_SPAN;
const LOOKBACK: u64 = if RANGE_AGE > NESTED {
    RANGE_AGE
} else {
    NESTED
};
fn slow_window(h: &History, t: u64, entered: u64, span: u64) -> Verdict {
    let Some(first) = t.checked_sub(
        SLOW_SECONDS
            .checked_add(span)
            .expect("fixed window spans fit u64"),
    ) else {
        return Warming;
    };
    if first < entered {
        return Warming;
    }
    let mut run = 0;
    let mut found = false;
    for second in first..=t {
        let Fresh(s) = h.speed.at(second, 1) else {
            return Unknown;
        };
        if s.value <= 10 {
            run += 1;
        } else {
            run = 0;
        }
        if run > SLOW_SECONDS {
            found = true;
        }
    }
    if found { Pass } else { Fail }
}
fn active_rules(h: &History, visit: Visit, t: u64) -> Vec<Rule> {
    let mut rules = vec![base_rule(h, visit.phase, t)];
    if visit.phase == Inspecting {
        rules.push(("Settled", slow_window(h, t, visit.entered, 0)));
        rules.push(("Recent pause", slow_window(h, t, 0, ENDING_SPAN)));
    }
    rules
}
```

</details>

← [03 · Give each phase its own guard](03-guards.md) · [Chapters](README.md) · [05 · Replay both drivers](05-replay.md) →
