# 02 · Commit one legal edge

[Back](01-signals.md) · [Chapters](README.md) · [Next](03-hysteresis.md)

Even a predicate that always passes must move only one step.

## Build in `typestate.rs`

In a private route module define marker types, State<P> and To<Q>. Implement To only for the eight edges in the [route](reference.md). Require P: To<Q> on consuming go. Wrap the possible states in Node and expose Flight with new, phase and advance. Dispatch once using a predicate. Try removing one To implementation and watch its call fail to compile, then restore it.

## Check your work

```rust
#[test]
fn edge() {
    assert_eq!(Flight::new().advance(|_| true).phase(), DepartureClimb);
    assert_eq!(Flight::new().advance(|p| p == Cruise).phase(), Surface);
}
```

Run `cargo test -p x_stl_phases --bin typestate`. Surface can reach DepartureClimb. It cannot jump to Cruise.

<details>
<summary>Solution · compare after trying</summary>

```rust
mod route {
    use super::Phase;
    pub struct State<P>(P);
    pub trait To<Q> {}
    impl<P> State<P> {
        fn go<Q>(self, q: Q) -> State<Q>
        where
            P: To<Q>,
        {
            State(q)
        }
    }
    struct Surface;
    struct DepartureClimb;
    struct EnrouteClimb;
    struct Cruise;
    struct EnrouteDescent;
    struct TerminalApproach;
    impl To<DepartureClimb> for Surface {}
    impl To<EnrouteClimb> for DepartureClimb {}
    impl To<Cruise> for EnrouteClimb {}
    impl To<EnrouteDescent> for Cruise {}
    impl To<TerminalApproach> for EnrouteDescent {}
    impl To<DepartureClimb> for TerminalApproach {}
    impl To<Surface> for TerminalApproach {}
    impl To<TerminalApproach> for DepartureClimb {}
    pub struct Flight(Node);
    enum Node {
        Surface(State<Surface>),
        DepartureClimb(State<DepartureClimb>),
        EnrouteClimb(State<EnrouteClimb>),
        Cruise(State<Cruise>),
        EnrouteDescent(State<EnrouteDescent>),
        TerminalApproach(State<TerminalApproach>),
    }
    impl Flight {
        pub fn new() -> Self {
            Self(Node::Surface(State(Surface)))
        }
        pub fn phase(&self) -> Phase {
            match &self.0 {
                Node::Surface(_) => Phase::Surface,
                Node::DepartureClimb(_) => Phase::DepartureClimb,
                Node::EnrouteClimb(_) => Phase::EnrouteClimb,
                Node::Cruise(_) => Phase::Cruise,
                Node::EnrouteDescent(_) => Phase::EnrouteDescent,
                Node::TerminalApproach(_) => Phase::TerminalApproach,
            }
        }
        pub fn advance(self, ok: impl Fn(Phase) -> bool) -> Self {
            Self(match self.0 {
                Node::Surface(s) if ok(Phase::DepartureClimb) => {
                    Node::DepartureClimb(s.go(DepartureClimb))
                }
                Node::DepartureClimb(s) if ok(Phase::EnrouteClimb) => {
                    Node::EnrouteClimb(s.go(EnrouteClimb))
                }
                Node::EnrouteClimb(s) if ok(Phase::Cruise) => Node::Cruise(s.go(Cruise)),
                Node::Cruise(s) if ok(Phase::EnrouteDescent) => {
                    Node::EnrouteDescent(s.go(EnrouteDescent))
                }
                Node::EnrouteDescent(s) if ok(Phase::TerminalApproach) => {
                    Node::TerminalApproach(s.go(TerminalApproach))
                }
                Node::TerminalApproach(s) if ok(Phase::DepartureClimb) => {
                    Node::DepartureClimb(s.go(DepartureClimb))
                }
                Node::TerminalApproach(s) if ok(Phase::Surface) => Node::Surface(s.go(Surface)),
                Node::DepartureClimb(s) if ok(Phase::TerminalApproach) => {
                    Node::TerminalApproach(s.go(TerminalApproach))
                }
                other => other,
            })
        }
    }
}
use route::Flight;
```

</details>

[Continue →](03-hysteresis.md)
