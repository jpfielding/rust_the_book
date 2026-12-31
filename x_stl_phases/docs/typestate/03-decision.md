# 03 · Decide before checking

[Back](02-transitions.md) · [Chapters](README.md) · [Next](04-policies.md)

The driver must see the source phase. The local policies must see the destination.

**★ Build here** · [View in context](../visual-guide.md#pipeline)

```text
  Trace → request
★ decide → consume Route → return updated Route
  Trace remains borrowed and unchanged
```

## Build in `typestate.rs`

Write decide(route, driver, tr, t) returning Route. Borrow the trace. Save the proposal before consuming the route. Do not loop on a second matching detector.

## Check your work

```rust
#[test]
fn one_step() {
    let mut tr = street();
    tr.0.insert("inside".into(), Signal(vec![sample(2, 1.)]));
    let r = decide(Route::new(), Driver::Detectors, &tr, sec(2));
    assert_eq!(r.phase(), StopLight);
}
```

Run `cargo test -p x_stl_phases --bin typestate`. Even two positive detectors produce only one transition.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn decide(route: Route, driver: Driver, tr: &Trace, t: Time) -> Route {
    let want = driver.request(route.phase(), tr, t);
    route.advance(want)
}
```

</details>

[Continue →](04-policies.md)
