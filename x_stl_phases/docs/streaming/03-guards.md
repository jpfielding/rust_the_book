# 03 · Use a different detector on each edge

[Back](02-selector.md) · [Chapters](README.md) · [Next](04-windows.md)

The second driver uses the current location to choose one test. A red light is evidence for a policy, never a reason to suppress entry.

**★ Build here** · [View in context](../visual-guide.md#drivers)

```text
★ Town → StopLight → Intersection → Interstate → Town
  at_light↑    inside↑      highway↑       highway low
```

## Build in `streaming.rs`

Write point to check every instantaneous formula leaf with fresh, then use robustness. Reject temporal children here. Add gt. In guarded match the current phase with the next detector and destination. Test flags above 0.5 for entry and highway below 0.5 for exit. Return the current phase on a known nonpositive result and None if unknown.

## Check your work

```rust
#[test]
fn detector() {
    assert_eq!(guarded(Town, &street(), sec(2)), Some(StopLight));
    assert_eq!(guarded(StopLight, &street(), sec(2)), None);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. The street fixture has no inside detector.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn point(f: &Formula, tr: &Trace, t: Time) -> Option<f64> {
    use Formula::*;
    fn known(f: &Formula, tr: &Trace, t: Time) -> bool {
        match f {
            Atom { channel, .. } => fresh(tr, channel, t).is_some(),
            Not(x) => known(x, tr, t),
            And(xs) | Or(xs) => xs.iter().all(|x| known(x, tr, t)),
            Always { .. } | Eventually { .. } => false,
        }
    }
    known(f, tr, t).then(|| f.robustness(tr, t))
}
fn gt(channel: &str, bound: f64) -> Formula {
    Formula::Atom {
        channel: channel.into(),
        op: Op::Gt,
        bound,
    }
}
fn guarded(p: Phase, tr: &Trace, t: Time) -> Option<Phase> {
    let (f, target) = match p {
        Town => (gt("at_light", 0.5), StopLight),
        StopLight => (gt("inside", 0.5), Intersection),
        Intersection => (gt("highway", 0.5), Interstate),
        Interstate => (lt("highway", 0.5), Town),
    };
    Some(if point(&f, tr, t)? > 0. { target } else { p })
}
```

</details>

[Continue →](04-windows.md)
