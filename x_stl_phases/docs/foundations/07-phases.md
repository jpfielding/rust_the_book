# 07 · Enter the stop-light phase

[Back](06-rules.md) · [Chapters](README.md) · [Next](08-policies.md)

The car reaches the light while moving. Waiting for a successful stop before activating the rule would hide the violation.

**★ Build here** · [View in context](../visual-guide.md#drivers)

```text
★ Town ── at_light > 0.5 ──▶ StopLight
  red and speed are policy inputs
```

## Build in `foundations.rs`

Define Phase with Town and StopLight. Write advance(p, tr, t) for the single edge. Keep p if the detector is absent or low.

## Check your work

```rust
#[test]
fn enter() {
    assert_eq!(advance(Phase::Town, &street(), sec(2)), Phase::StopLight);
}
```

Run `cargo test -p x_stl_phases --bin foundations`. At 2 the car is in StopLight even at 4 mph.

<details>
<summary>Solution · compare after trying</summary>

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Town,
    StopLight,
}
fn advance(p: Phase, tr: &Trace, t: DateTime<Utc>) -> Phase {
    if p == Phase::Town
        && tr
            .0
            .get("at_light")
            .and_then(|s| s.at(t))
            .is_some_and(|x| x > 0.5)
    {
        Phase::StopLight
    } else {
        p
    }
}
```

</details>

[Continue →](08-policies.md)
