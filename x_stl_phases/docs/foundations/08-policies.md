# 08 · Switch the active checklist

[Back](07-phases.md) · [Chapters](README.md) · [Next](complete.md)

One standing check runs throughout the drive. The local check changes on the same tick as the phase.

**★ Build here** · [View in context](../visual-guide.md#rules)

```text
★ Town → town-speed       StopLight → red-stop
  both → moving-limit → named margins
```

## Build in `foundations.rs`

Write report to select speed < 25 in Town or red_stop in StopLight, then append speed < 75. Map names and formulas to margins. In main borrow one street trace, advance once per tick at 0, 2 and 4, then print the report.

## Check your work

```rust
#[test]
fn handoff() {
    assert_eq!(
        report(Phase::StopLight, &street(), sec(2)),
        vec![("red-stop", -0.5), ("moving-limit", 71.)]
    );
}
```

Run `cargo test -p x_stl_phases --bin foundations`. The local rule fails while the standing check passes.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn report(p: Phase, tr: &Trace, t: DateTime<Utc>) -> Vec<(&'static str, f64)> {
    let local = match p {
        Phase::Town => ("town-speed", lt(SPEED, 25.)),
        Phase::StopLight => ("red-stop", red_stop()),
    };
    [local, ("moving-limit", lt(SPEED, 75.))]
        .into_iter()
        .map(|(name, f)| (name, f.robustness(tr, t)))
        .collect()
}
fn main() {
    let tr = street();
    let mut p = Phase::Town;
    for n in [0, 2, 4] {
        let t = sec(n);
        p = advance(p, &tr, t);
        println!("{n} {p:?} {:?}", report(p, &tr, t));
    }
}
```

</details>

[Continue →](complete.md)
