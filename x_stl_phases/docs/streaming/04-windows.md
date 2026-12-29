# 04 · Size history for a held guard

[Back](03-guards.md) · [Chapters](README.md) · [Next](04b-policies.md)

A timer can confirm a condition during silence. For a three-second hold ending at 7, include the value held at 4 even if nothing arrived there.

## Build in `streaming.rs`

Write held(f, tr, now, span, since) for an instantaneous formula. Return None if the window predates this visit. Fold the minimum over the left edge, sample times and right edge. Probe just before each update too, so a fresh arrival cannot hide an expired interval. Chrono instants here have nanosecond resolution.

This is the live counterpart of Always with offsets [−span, 0]. The demo’s sample-only Always can pass an empty window. Keep the original evaluator for replay. For these flat holds the maximum span across all phases sets Feed’s lookback.

## Check your work

```rust
#[test]
fn reentry() {
    let tr = yard();
    let w = Duration::seconds(3);
    assert_eq!(held(&ready(), &tr, sec(7), w, sec(1)), Some(1.));
    assert_eq!(held(&ready(), &tr, sec(7), w, sec(6)), None);
    assert_eq!(held(&ready(), &tr, sec(6), w, sec(1)), Some(-3.));
}
```

Run `cargo test -p x_stl_phases --bin streaming`. At 7 the continuous check passes. A visit beginning at 6 still lacks history.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn held(f: &Formula, tr: &Trace, now: Time, span: Duration, since: Time) -> Option<f64> {
    if span < Duration::zero() {
        return None;
    }
    let lo = now - span;
    if lo < since {
        return None;
    }
    let mut r = point(f, tr, lo)?;
    for t in tr.sample_times_in_window(lo, now) {
        if t > lo {
            r = r.min(point(f, tr, t - Duration::nanoseconds(1))?);
        }
        r = r.min(point(f, tr, t)?);
    }
    Some(r.min(point(f, tr, now)?))
}
```

</details>

[Continue →](04b-policies.md)
