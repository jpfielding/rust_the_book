# 04 · Read across an entry boundary

[Back](03-guards.md) · [Chapters](README.md) · [Next](04b-policies.md)

The interstate approach check needs the two seconds leading up to entry. It can use speed collected while crossing.

**★ Build here** · [View in context](../visual-guide.md#history)

```text
  second           5     6     7     8
  speed            8 ───────── 52 ────
★ held at 8              [───────────] → min(62,18)
```

## Build in `streaming.rs`

Write held(f, tr, now, span, since). Reject negative spans or windows starting before since. Start with point at the left edge. Take the minimum at each change and one nanosecond before it to detect a stale gap, then include now. Use the drive origin for continuous history. Compare with an entry-local window in the test.

## Check your work

```rust
#[test]
fn boundary() {
    let tr = Trace(HashMap::from([(
        SPEED.into(),
        Signal(vec![sample(5, 8.), sample(7, 52.)]),
    )]));
    let f = lt(SPEED, 70.);
    let w = Duration::seconds(2);
    assert_eq!(held(&f, &tr, sec(8), w, sec(0)), Some(18.));
    assert_eq!(held(&f, &tr, sec(8), w, sec(8)), None);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. The same measurements give +18 with continuous history and None with a fresh visit.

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
