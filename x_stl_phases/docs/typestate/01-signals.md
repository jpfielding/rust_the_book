# 01 · Describe targets with Formula

[Back](00-setup.md) · [Chapters](README.md) · [Next](02-transitions.md)

Only the outgoing edges matter. The same climb guard also handles a go-around.

## Build in `typestate.rs`

Write a guard for each target using And, lt and gt. Split the airspace at 50 and 10,000 feet and the rate at ±250. Surface also requires speed below 45. Use positive margins only. At a threshold wait for stronger evidence.

## Check your work

```rust
#[test]
fn candidate() {
    assert!(point(&guard(DepartureClimb), &departure(), sec(13)).unwrap() > 0.);
}
```

Run `cargo test -p x_stl_phases --bin typestate`. Departure climb has positive margin.

<details>
<summary>Solution · compare after trying</summary>

```rust
#[derive(Debug, Copy, Clone, PartialEq)]
enum Phase {
    Surface,
    DepartureClimb,
    EnrouteClimb,
    Cruise,
    EnrouteDescent,
    TerminalApproach,
}
use Phase::*;
fn guard(p: Phase) -> Formula {
    use Formula::And;
    And(match p {
        Surface => vec![lt(ALT, 50.), lt(GS, 45.)],
        DepartureClimb => vec![gt(ALT, 50.), lt(ALT, 10000.), gt(RATE, 250.)],
        EnrouteClimb => vec![gt(ALT, 10000.), gt(RATE, 250.)],
        Cruise => vec![gt(ALT, 10000.), gt(RATE, -250.), lt(RATE, 250.)],
        EnrouteDescent => vec![gt(ALT, 10000.), lt(RATE, -250.)],
        TerminalApproach => vec![gt(ALT, 50.), lt(ALT, 10000.), lt(RATE, 250.)],
    })
}
```

</details>

[Continue →](02-transitions.md)
