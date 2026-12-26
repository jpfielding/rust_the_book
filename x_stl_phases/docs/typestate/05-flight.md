# 05 · Replay the flight

[Back](04-policies.md) · [Chapters](README.md) · [Next](complete.md)

Run both implementations against identical inputs. The trace is the contract between the instruments and the machine.

## Build in `typestate.rs`

Use the fixture in the solution as input. Set the lookback to max(3, 10) and reserve 12 slots per channel. On Observe only push. On Evaluate close, decide once, then score the new phase. Print each report and count changes. Check the speed violation at 22 and the second climb at 53.

### Replay input

```rust
fn flight() -> Vec<Message> {
    vec![
        obs("gs", 0, 20.),
        obs("alt_baro", 0, 0.),
        obs("baro_rate", 0, 0.),
        tick(0),
        obs("gs", 6, 25.),
        obs("alt_baro", 5, 0.),
        obs("baro_rate", 6, 0.),
        tick(6),
        obs("baro_rate", 10, 1200.),
        obs("alt_baro", 10, 120.),
        obs("gs", 10, 135.),
        tick(10),
        obs("gs", 11, 150.),
        tick(11),
        tick(13),
        obs("alt_baro", 18, 4000.),
        obs("baro_rate", 17, 1200.),
        obs("gs", 20, 210.),
        tick(21),
        obs("gs", 22, 265.),
        tick(22),
        obs("alt_baro", 23, 10200.),
        obs("baro_rate", 23, 1000.),
        tick(23),
        tick(26),
        obs("gs", 29, 420.),
        obs("alt_baro", 30, 30000.),
        obs("baro_rate", 30, 0.),
        tick(30),
        tick(33),
        obs("alt_baro", 37, 25000.),
        obs("baro_rate", 37, -1200.),
        obs("gs", 36, 350.),
        tick(40),
        obs("alt_baro", 44, 8000.),
        obs("gs", 44, 200.),
        obs("baro_rate", 43, -700.),
        tick(47),
        obs("baro_rate", 50, 600.),
        obs("alt_baro", 49, 1100.),
        obs("gs", 50, 150.),
        tick(53),
        obs("baro_rate", 56, -700.),
        obs("alt_baro", 57, 1200.),
        obs("gs", 56, 140.),
        tick(59),
        obs("alt_baro", 62, 0.),
        obs("gs", 62, 20.),
        tick(65),
    ]
}
```

## Check your work

```rust
#[test]
fn route_test() {
    assert_eq!(run().unwrap(), 8);
}
```

Run `cargo test -p x_stl_phases --bin typestate`. Eight handoffs, ending on Surface at 65.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn run() -> Result<usize, Error> {
    let mut feed = Feed::new(Duration::seconds(10), 12);
    let mut f = Flight::new();
    let mut entry = sec(0);
    let mut changes = 0;
    for m in flight() {
        match m {
            Observe(k, s) => feed.push(k, s)?,
            Evaluate(t) => {
                let tr = feed.close(t)?;
                let old = f.phase();
                f = decide(f, &tr, t, &mut entry);
                let p = f.phase();
                if old != p {
                    changes += 1;
                }
                let scores = policy(p, &tr, t);
                println!("{} {p:?} {scores:?}", t.timestamp());
                if t == sec(22) {
                    assert_eq!(scores.0, Some(-15.));
                }
                if t == sec(53) {
                    assert_eq!(p, DepartureClimb);
                }
            }
        }
    }
    Ok(changes)
}
fn main() -> Result<(), Error> {
    println!("{} changes", run()?);
    Ok(())
}
```

</details>

[Continue →](complete.md)
