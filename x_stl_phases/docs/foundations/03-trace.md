# 03 · Join independent signals by name

[Back](02-signals.md) · [Chapters](README.md) · [Next](04-history.md)

The rangefinder first speaks at 3. There is no matching encoder row to assemble.

## Build in `foundations.rs`

Define Trace as the demo’s string-keyed map. Build yard() with distance 2 at second 3 and speed 4 then 0 at seconds 1 and 4. Query each signal at the same instant.

## Check your work

```rust
#[test]
fn independent() {
    let tr = yard();
    assert_eq!(tr.0[DIST].at(sec(3)), Some(2.));
    assert_eq!(tr.0[SPEED].at(sec(3)), Some(4.));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. Both values are available at 3 even though only distance changed.

<details>
<summary>Solution · compare after trying</summary>

```rust
/// A trace is a mapping from channel names to signals.
pub struct Trace(pub HashMap<String, Signal>);
fn yard() -> Trace {
    Trace(HashMap::from([
        (DIST.into(), Signal(vec![sample(3, 2.)])),
        (SPEED.into(), Signal(vec![sample(1, 4.), sample(4, 0.)])),
    ]))
}
```

</details>

[Continue →](04-history.md)
