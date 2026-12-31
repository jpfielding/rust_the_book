# 05 · Drive the loop twice

[Back](04b-policies.md) · [Chapters](README.md) · [Next](complete.md)

Compare both drivers on one recording. The location can change even while a rule is failing.

**★ Build here** · [View in context](../visual-guide.md#pipeline)

```text
★ replay → close → select OR guarded → advance → report
  Feed ──────────────────────────────────────────▶ next tick
```

## Build in `streaming.rs`

Use the supplied drive. Start in Town with one two-second Feed of five slots per channel. On Observe only push. On Evaluate close once, request a target, take at most one legal edge and report immediately. An absent or illegal target keeps the last phase and its rules. Collect (time, phase, verdicts). Print both runs in main.

### Input for this step

```rust
fn drive() -> Vec<Message> {
    vec![
        obs(SPEED, 0, 20.),
        obs(RED, 0, 1.),
        obs("zone", 0, 0.),
        obs("at_light", 0, 0.),
        obs("inside", 0, 0.),
        obs("highway", 0, 0.),
        tick(0),
        obs(SPEED, 1, 4.),
        obs("zone", 2, 1.),
        obs("at_light", 2, 1.),
        tick(2),
        obs(SPEED, 3, 0.),
        tick(4),
        obs(SPEED, 5, 8.),
        obs(RED, 5, 0.),
        obs("at_light", 5, 0.),
        obs("zone", 6, 2.),
        obs("inside", 6, 1.),
        tick(6),
        obs(SPEED, 7, 52.),
        obs("zone", 8, 3.),
        obs("inside", 8, 0.),
        obs("highway", 8, 1.),
        tick(8),
        obs(SPEED, 9, 68.),
        tick(10),
        obs(SPEED, 11, 22.),
        obs("zone", 12, 0.),
        obs("highway", 12, 0.),
        tick(12),
    ]
}
```

## Check your work

```rust
#[test]
fn compare() {
    let rows = replay(true).unwrap();
    assert_eq!(rows, replay(false).unwrap());
    assert_eq!(advance(Town, Some(Interstate)), Town);
    assert_eq!(rows[1].2[0], ("red-stop", Some(-0.5)));
    assert_eq!(rows[4].2[1], ("approach-speed", Some(18.)));
    assert_eq!(rows[5].2[0], ("highway-speed", Some(-3.)));
    assert_eq!(rows[6].1, Town);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. Both runs produce the same seven reports.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn advance(p: Phase, want: Option<Phase>) -> Phase {
    let next = match p {
        Town => StopLight,
        StopLight => Intersection,
        Intersection => Interstate,
        Interstate => Town,
    };
    if want == Some(next) { next } else { p }
}
fn replay(zone: bool) -> Result<Vec<(Time, Phase, Vec<Verdict>)>, Error> {
    let mut feed = Feed::new(Duration::seconds(2), 5);
    let mut p = Town;
    let mut rows = vec![];
    for m in drive() {
        match m {
            Observe(k, s) => feed.push(k, s)?,
            Evaluate(t) => {
                let tr = feed.close(t)?;
                let want = if zone {
                    select(&tr, t)
                } else {
                    guarded(p, &tr, t)
                };
                p = advance(p, want);
                rows.push((t, p, report(p, &tr, t)));
            }
        }
    }
    Ok(rows)
}
fn main() -> Result<(), Error> {
    for zone in [true, false] {
        for (t, p, v) in replay(zone)? {
            println!("{} {p:?} {v:?}", t.timestamp());
        }
    }
    Ok(())
}
```

</details>

[Continue →](complete.md)
