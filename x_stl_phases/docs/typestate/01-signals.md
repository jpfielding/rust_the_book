# 01 · Separate the driver from the route

[Back](00-setup.md) · [Chapters](README.md) · [Next](02-transitions.md)

Both drivers propose a destination. The route decides whether the edge exists.

**★ Build here** · [View in context](../visual-guide.md#drivers)

```text
★ Driver::Zone      → select  ─┐
★ Driver::Detectors → guarded ─┴─▶ Option<Phase>
```

## Build in `typestate.rs`

Define a copyable Driver enum. Dispatch request(self, phase, trace, t) to the corresponding Streaming function. Test a trace with a detector but no zone.

## Check your work

```rust
#[test]
fn requests() {
    assert_eq!(Driver::Zone.request(Town, &street(), sec(2)), None);
    assert_eq!(
        Driver::Detectors.request(Town, &street(), sec(2)),
        Some(StopLight)
    );
}
```

Run `cargo test -p x_stl_phases --bin typestate`. The two drivers can disagree when a source is unavailable.

<details>
<summary>Solution · compare after trying</summary>

```rust
#[derive(Clone, Copy)]
enum Driver {
    Zone,
    Detectors,
}
impl Driver {
    fn request(self, p: Phase, tr: &Trace, t: Time) -> Option<Phase> {
        match self {
            Self::Zone => select(tr, t),
            Self::Detectors => guarded(p, tr, t),
        }
    }
}
```

</details>

[Continue →](02-transitions.md)
