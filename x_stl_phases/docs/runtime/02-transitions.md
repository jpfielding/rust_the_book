# 02 · Allow one legal move

[Back](01-signals.md) · [Chapters](README.md) · [Next](03-decision.md)

A map fix can jump ahead. For this loop we keep the last phase on a skipped edge. A deployed system would need explicit recovery.

**★ Build here** · [View in context](../visual-guide.md#model)

```text
★ Route(Town) + Some(StopLight)  → Route(StopLight)
  Route(Town) + Some(Interstate) → Route(Town)
```

## Build in `runtime.rs`

Wrap Phase in Route. Start in Town and expose phase(&self). In advance(self, want), match the current phase to its sole successor. Return the successor only on an exact request. Every other request keeps self. Use the [edge list](reference.md).

## Check your work

```rust
#[test]
fn edges() {
    let r = Route::new().advance(Some(Interstate));
    assert_eq!(r.phase(), Town);
    let r = r.advance(Some(StopLight));
    assert_eq!(r.advance(None).phase(), StopLight);
}
```

Run `cargo test -p x_stl_phases --bin runtime`. The route rejects the shortcut and accepts the adjacent move.

<details>
<summary>Solution · compare after trying</summary>

```rust
struct Route(Phase);
impl Route {
    fn new() -> Self {
        Self(Town)
    }
    fn phase(&self) -> Phase {
        self.0
    }
    fn advance(self, want: Option<Phase>) -> Self {
        let next = match self.0 {
            Town => StopLight,
            StopLight => Intersection,
            Intersection => Interstate,
            Interstate => Town,
        };
        if want == Some(next) { Self(next) } else { self }
    }
}
```

</details>

[Continue →](03-decision.md)
