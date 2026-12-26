# 04 · Switch the active policy

[Back](03-hysteresis.md) · [Chapters](README.md) · [Next](05-flight.md)

The speed limit changes at entry. A standing check can still use evidence from the previous visit.

## Build in `typestate.rs`

Return a pair of optional margins. Check speed below 250 in departure and approach, below 45 on the surface and below 500 elsewhere. Independently check speed below 500 over ten seconds. Use the replay start for that continuous window.

## Check your work

```rust
#[test]
fn handoff() {
    assert_eq!(
        policy(DepartureClimb, &departure(), sec(13)),
        (Some(100.), None)
    );
}
```

Run `cargo test -p x_stl_phases --bin typestate`. The new cap passes by 100. The fixture lacks ten seconds of speed history.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn policy(p: Phase, tr: &Trace, t: Time) -> (Option<f64>, Option<f64>) {
    let cap = match p {
        Surface => 45.,
        DepartureClimb | TerminalApproach => 250.,
        _ => 500.,
    };
    (
        point(&lt(GS, cap), tr, t),
        held(&lt(GS, 500.), tr, t, Duration::seconds(10), sec(0)),
    )
}
```

</details>

[Continue →](05-flight.md)
