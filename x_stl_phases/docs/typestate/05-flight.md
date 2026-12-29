# 05 · Replay the flight

[Back](04-policies.md) · [Chapters](README.md) · [Next](complete.md)

At 22 the aircraft exceeds its departure speed limit. Predict whether that observation changes the phase.

## Build in `typestate.rs`

1. Add the input below. Create a feed for the largest window across guards (3 seconds) and policies (10 seconds). Reserve 12 slots per channel for this fixture.
2. In `run() -> Result<usize, Error>`, start on Surface at 0. Push observations. At each tick, close the trace and call `decide` once. Count changes.
3. Pass the committed phase and entry time to `report`. Print the time, phase and verdicts. Keep the standing window intact. Return the handoff count and print it from `main`.
4. Assert that fleet-speed already has history at 13. At 22 departure-speed fails by 15 knots while climb-rate still runs. At 26 both local names change and fleet-speed remains. At 53 the go-around restores the departure set.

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

Run `cargo test -p x_stl_phases --bin typestate`. Eight changes end on Surface. Compare the two flight tracks line by line.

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
                let scores = report(p, &tr, t, entry);
                println!("{} {p:?} {scores:?}", t.timestamp());
                if t == sec(22) {
                    assert_eq!(p, DepartureClimb);
                    assert_eq!(scores[0], ("departure-speed", Some(-15.)));
                    assert_eq!(scores[1].0, "climb-rate");
                }
                if t == sec(13) {
                    assert_eq!(scores[2].0, "fleet-speed");
                    assert!(scores[2].1.is_some());
                }
                if t == sec(26) {
                    assert_eq!(
                        scores.iter().map(|v| v.0).collect::<Vec<_>>(),
                        vec!["enroute-speed", "climb-ceiling", "fleet-speed"]
                    );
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
