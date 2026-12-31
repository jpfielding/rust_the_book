# 02 · Allow one legal move

[Back](01-signals.md) · [Chapters](README.md) · [Next](03-decision.md)

A map fix can jump ahead. For this loop we keep the last phase on a skipped edge. A deployed system would need explicit recovery.

**★ Build here** · [View in context](../visual-guide.md#model)

```text
  Route → Node::Town(State<Local>)
★ go(Light) requires Local: To<Light> → State<Light>
  no Local: To<Freeway> implementation
```

## Build in `typestate.rs`

1. In a private route module define four marker types Local, Light, Crossing and Freeway. Put only a marker inside State<P>. Keep telemetry outside it.
2. Implement To<Q> for the four [direct edges](reference.md). Require P: To<Q> on go(self, next: Q) returning State<Q>. Consuming self prevents reuse of the old state.
3. Wrap the four possible states in a private Node enum. Expose Route with new, phase and consuming advance. Match the node and request together. Keep the old node on every unmatched pair.
4. Temporarily remove `impl To<Light> for Local {}`. Run the chapter test and look for E0277 at `s.go(Light)`. Restore the implementation and rerun. A runtime request for Interstate is still a valid input value. The dispatcher declines it.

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

Run `cargo test -p x_stl_phases --bin typestate`. The route rejects the shortcut and accepts the adjacent move.

<details>
<summary>Solution · compare after trying</summary>

```rust
mod route {
    use super::Phase;
    struct Local;
    struct Light;
    struct Crossing;
    struct Freeway;
    struct State<P>(P);
    trait To<Q> {}
    impl To<Light> for Local {}
    impl To<Crossing> for Light {}
    impl To<Freeway> for Crossing {}
    impl To<Local> for Freeway {}
    impl<P> State<P> {
        fn go<Q>(self, next: Q) -> State<Q>
        where
            P: To<Q>,
        {
            State(next)
        }
    }
    enum Node {
        Town(State<Local>),
        StopLight(State<Light>),
        Intersection(State<Crossing>),
        Interstate(State<Freeway>),
    }
    pub struct Route(Node);
    impl Route {
        pub fn new() -> Self {
            Self(Node::Town(State(Local)))
        }
        pub fn phase(&self) -> Phase {
            match &self.0 {
                Node::Town(_) => Phase::Town,
                Node::StopLight(_) => Phase::StopLight,
                Node::Intersection(_) => Phase::Intersection,
                Node::Interstate(_) => Phase::Interstate,
            }
        }
        pub fn advance(self, want: Option<Phase>) -> Self {
            Self(match (self.0, want) {
                (Node::Town(s), Some(Phase::StopLight)) => Node::StopLight(s.go(Light)),
                (Node::StopLight(s), Some(Phase::Intersection)) => {
                    Node::Intersection(s.go(Crossing))
                }
                (Node::Intersection(s), Some(Phase::Interstate)) => Node::Interstate(s.go(Freeway)),
                (Node::Interstate(s), Some(Phase::Town)) => Node::Town(s.go(Local)),
                (node, _) => node,
            })
        }
    }
}
use route::Route;
```

</details>

[Continue →](03-decision.md)
