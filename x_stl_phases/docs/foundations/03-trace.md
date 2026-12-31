# 03 · Build the street trace

[Back](02-signals.md) · [Chapters](README.md) · [Next](04-history.md)

At second 2 only the approach detector changes. The speed reading comes from second 1.

**★ Build here** · [View in context](../visual-guide.md#trace)

```text
★ street() → Trace
              ├─ speed     0→20  1→4  3→0
              ├─ red       0→1
              └─ at_light  0→0   2→1
```

## Build in `foundations.rs`

Use the demo’s HashMap<String, Signal> wrapper. Build street() from the diagram. Each pair is seconds → value. Query all three channels at the same time.

## Check your work

```rust
#[test]
fn independent() {
    let tr = street();
    assert_eq!(tr.0[SPEED].at(sec(2)), Some(4.));
    assert_eq!(tr.0[RED].at(sec(2)), Some(1.));
    assert_eq!(tr.0["at_light"].at(sec(2)), Some(1.));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. The future stop at 3 is invisible at 2.

<details>
<summary>Solution · compare after trying</summary>

```rust
/// A trace is a mapping from channel names to signals.
pub struct Trace(pub HashMap<String, Signal>);
fn street() -> Trace {
    Trace(HashMap::from([
        (
            SPEED.into(),
            Signal(vec![sample(0, 20.), sample(1, 4.), sample(3, 0.)]),
        ),
        (RED.into(), Signal(vec![sample(0, 1.)])),
        (
            "at_light".into(),
            Signal(vec![sample(0, 0.), sample(2, 1.)]),
        ),
    ]))
}
```

</details>

[Continue →](04-history.md)
