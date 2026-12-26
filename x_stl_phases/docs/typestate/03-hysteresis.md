# 03 · Confirm on a timer

[Back](02-transitions.md) · [Chapters](README.md) · [Next](04-policies.md)

At 11 the climb looks plausible. At 13 the full interval is available.

## Build in `typestate.rs`

Write decide using advance. Require held to return a positive minimum over three seconds within this visit. Update the entry instant only on a change. Unknown evidence keeps the current phase.

## Check your work

```rust
#[test]
fn timer() {
    let mut e = sec(0);
    let f = decide(Flight::new(), &departure(), sec(11), &mut e);
    assert_eq!(f.phase(), Surface);
    assert_eq!(
        decide(f, &departure(), sec(13), &mut e).phase(),
        DepartureClimb
    );
    assert_eq!(e, sec(13));
}
```

Run `cargo test -p x_stl_phases --bin typestate`. No sample at 13 is necessary.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn decide(f: Flight, tr: &Trace, t: Time, entry: &mut Time) -> Flight {
    let before = f.phase();
    let next =
        f.advance(|p| held(&guard(p), tr, t, Duration::seconds(3), *entry).is_some_and(|r| r > 0.));
    if next.phase() != before {
        *entry = t;
    }
    next
}
```

</details>

[Continue →](04-policies.md)
