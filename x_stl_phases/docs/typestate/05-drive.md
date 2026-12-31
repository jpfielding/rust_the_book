# 05 · Cross on red and inspect the report

[Back](04-policies.md) · [Chapters](README.md) · [Next](complete.md)

A traffic violation should be visible in the correct location. Keep the recorded path fixed and change the light.

**★ Build here** · [View in context](../visual-guide.md#rules)

```text
★ Same location at 6 s → Intersection
  red = 0 → clear-entry +0.5     red = 1 → clear-entry −0.5
  crossing-speed and moving-limit continue
```

## Build in `typestate.rs`

Write run(driver, messages) to thread the returned monitor through the input. Collect only emitted rows. Print the detector replay in main. Test both drivers against the [expected reports](reference.md), then drop the green update. Compare the output of both route implementations with the same input.

## Check your work

```rust
#[test]
fn drive_test() {
    let rows = run(Driver::Zone, drive()).unwrap();
    assert_eq!(rows, run(Driver::Detectors, drive()).unwrap());
    assert_eq!(
        rows.iter().map(|r| r.1).collect::<Vec<_>>(),
        vec![
            Town,
            StopLight,
            StopLight,
            Intersection,
            Interstate,
            Interstate,
            Town
        ]
    );
    assert_eq!(rows[3].2[0], ("clear-entry", Some(0.5)));
    assert_eq!(rows[4].2[1], ("approach-speed", Some(18.)));
    assert_eq!(rows[5].2[0], ("highway-speed", Some(-3.)));
    let mut red = drive();
    red.retain(|m| !matches!(m,Observe("red",s) if s.t==sec(5)));
    let changed = run(Driver::Detectors, red).unwrap();
    assert_eq!(
        changed[3],
        (
            sec(6),
            Intersection,
            vec![
                ("clear-entry", Some(-0.5)),
                ("crossing-speed", Some(7.)),
                ("moving-limit", Some(67.))
            ]
        )
    );
}
```

Run `cargo test -p x_stl_phases --bin typestate`. The red light changes one margin at 6. The state remains Intersection.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn run(driver: Driver, messages: Vec<Message>) -> Result<Vec<Row>, Error> {
    let mut m = Monitor::new(driver);
    let mut rows = vec![];
    for msg in messages {
        let (next, row) = m.accept(msg)?;
        m = next;
        if let Some(r) = row {
            rows.push(r);
        }
    }
    Ok(rows)
}
fn main() -> Result<(), Error> {
    for (t, p, v) in run(Driver::Detectors, drive())? {
        println!("{} {p:?} {v:?}", t.timestamp());
    }
    Ok(())
}
```

</details>

[Continue →](complete.md)
