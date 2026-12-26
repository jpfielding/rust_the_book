# 02 · Commit one legal edge

[Back](01-signals.md) · [Chapters](README.md) · [Next](03-hysteresis.md)

Even a predicate that always passes must move only one step.

## Build in `runtime.rs`

Wrap Phase in Flight. Implement new starting at Surface and phase returning the current value. Write consuming advance with one match arm per [legal edge](reference.md). Call the supplied predicate on the target. Fall through to the current phase.

## Check your work

```rust
#[test]
fn edge() {
    assert_eq!(Flight::new().advance(|_| true).phase(), DepartureClimb);
    assert_eq!(Flight::new().advance(|p| p == Cruise).phase(), Surface);
}
```

Run `cargo test -p x_stl_phases --bin runtime`. Surface can reach DepartureClimb. It cannot jump to Cruise.

<details>
<summary>Solution · compare after trying</summary>

```rust
struct Flight(Phase);
impl Flight {
    fn new() -> Self {
        Self(Surface)
    }
    fn phase(&self) -> Phase {
        self.0
    }
    fn advance(self, ok: impl Fn(Phase) -> bool) -> Self {
        Self(match self.0 {
            Surface if ok(DepartureClimb) => DepartureClimb,
            DepartureClimb if ok(EnrouteClimb) => EnrouteClimb,
            EnrouteClimb if ok(Cruise) => Cruise,
            Cruise if ok(EnrouteDescent) => EnrouteDescent,
            EnrouteDescent if ok(TerminalApproach) => TerminalApproach,
            TerminalApproach if ok(DepartureClimb) => DepartureClimb,
            TerminalApproach if ok(Surface) => Surface,
            DepartureClimb if ok(TerminalApproach) => TerminalApproach,
            p => p,
        })
    }
}
```

</details>

[Continue →](03-hysteresis.md)
