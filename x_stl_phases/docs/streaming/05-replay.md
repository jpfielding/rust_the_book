# 05 · Replay both drivers

[Back](04b-policies.md) · [Chapters](README.md) · [Next](complete.md)

Predict which policy names will appear at second 3. Both drivers see exactly the same trace.

## Build in `streaming.rs`

1. Write `replay(command: bool)` returning `Result<Vec<(Time, Phase, Vec<Verdict>)>, Error>`. Start Idle at 0. The longest window across all sets is three seconds. Use five slots per channel under the chapter 01 rate assumption.
2. Send these messages in the listed arrival order. Queue the speed at 4 before closing 3 to exercise causal lookup.

| Arrivals as channel(time, value) | Then evaluate at |
|---|---|
| launch(1, 1), mode(1, 1), speed(1, 4) | 1 |
| speed(4, 0), distance(3, 2), mode(3, 2) | 3, then 4 |
| done(5, 0) | 7 |

3. Push each observation. At each tick, close the trace and use `select` for the command run or `guarded` for the sensor run. Update phase and entry time only on a confirmed change.
4. Pass the driver’s option to `report`. Record the time, remembered phase and named verdicts. Keep all channels buffered through handoffs. In `main`, print both runs.

At 3, the commanded run retires both travel checks immediately. The sensor run waits until 4. At 7 both visits have enough history to check steadiness.

## Check your work

```rust
#[test]
fn compare() {
    let a = replay(true).unwrap();
    let b = replay(false).unwrap();
    assert_eq!(
        a[1],
        (
            sec(3),
            Inspecting,
            vec![
                ("close-up", Some(-0.5)),
                ("steady", None),
                ("speed-limit", Some(4.))
            ]
        )
    );
    assert_eq!(
        b[1],
        (
            sec(3),
            Transit,
            vec![
                ("travel-speed", Some(1.)),
                ("travel-range", Some(8.)),
                ("speed-limit", Some(4.))
            ]
        )
    );
    assert_eq!(a[3], b[3]);
    assert_eq!(a[3].2[1], ("steady", Some(0.5)));
}
```

Run `cargo test -p x_stl_phases --bin streaming`. Both runs end with a failed close-up check, a passing steady check and a passing speed-limit check.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn replay(command: bool) -> Result<Vec<(Time, Phase, Vec<Verdict>)>, Error> {
    let span = Duration::seconds(3);
    let mut feed = Feed::new(span, 5);
    let mut p = Idle;
    let mut since = sec(0);
    let mut out = vec![];
    for m in [
        obs("launch", 1, 1.),
        obs("mode", 1, 1.),
        obs(SPEED, 1, 4.),
        tick(1),
        obs(SPEED, 4, 0.),
        obs(DIST, 3, 2.),
        obs("mode", 3, 2.),
        tick(3),
        tick(4),
        obs("done", 5, 0.),
        tick(7),
    ] {
        match m {
            Observe(k, s) => feed.push(k, s)?,
            Evaluate(t) => {
                let tr = feed.close(t)?;
                let next = if command {
                    select(&tr, t)
                } else {
                    guarded(p, &tr, t)
                };
                if let Some(target) = next {
                    if p != target {
                        p = target;
                        since = t;
                    }
                }
                out.push((t, p, report(next, &tr, t, since)));
            }
        }
    }
    Ok(out)
}
fn main() -> Result<(), Error> {
    for command in [true, false] {
        println!("command={command} {:?}", replay(command)?);
    }
    Ok(())
}
```

</details>

[Continue →](complete.md)
