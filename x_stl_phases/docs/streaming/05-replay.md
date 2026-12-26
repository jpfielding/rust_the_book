# 05 · Replay both drivers

[Back](04-windows.md) · [Chapters](README.md) · [Next](complete.md)

The operator requests inspection a second before the vehicle stops. See which rule each driver actually runs.

## Build in `streaming.rs`

Write replay(bool) to create one feed per run. At each tick choose select or guarded, record entry time on change and evaluate only the destination policy. Skip policy work on an unknown driver result. Print both reports. Use a three-second inspection hold and an instantaneous transit speed cap.

## Check your work

```rust
#[test]
fn compare() {
    let a = replay(true).unwrap();
    let b = replay(false).unwrap();
    assert_eq!(a[1], (Inspecting, None));
    assert_eq!(b[1], (Transit, Some(1.)));
    assert_eq!(a[3], (Inspecting, Some(1.)));
    assert_eq!(b[3], a[3]);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. At 3 the drivers disagree. At 7 both report Inspecting with margin +1.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn replay(command: bool) -> Result<Vec<(Phase, Option<f64>)>, Error> {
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
                let Some(next) = next else {
                    out.push((p, None));
                    continue;
                };
                if p != next {
                    p = next;
                    since = t;
                }
                let score = match p {
                    Idle => None,
                    Transit => point(&lt(SPEED, 5.), &tr, t),
                    Inspecting => held(&ready(), &tr, t, span, since),
                };
                out.push((p, score));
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
