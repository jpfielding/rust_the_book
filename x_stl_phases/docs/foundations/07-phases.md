# 07 · Make the first transition

[Back](06-rules.md) · [Chapters](README.md) · [Next](complete.md)

A formula answers a question at one instant. A phase remembers the decision between instants.

## Build in `foundations.rs`

Define Phase with Transit and Inspecting. Write advance(phase, margin) with just one legal edge. In main, replay the two known decision times and print the phase after each. Keep the formula independent of the machine.

## Check your work

```rust
#[test]
fn one_edge() {
    assert_eq!(advance(Phase::Transit, 0.), Phase::Transit);
    assert_eq!(advance(Phase::Transit, 1.), Phase::Inspecting);
}
```

Run `cargo test -p x_stl_phases --bin foundations`. 3 Transit, then 4 Inspecting.

<details>
<summary>Solution · compare after trying</summary>

```rust
#[derive(Debug, PartialEq, Copy, Clone)]
enum Phase {
    Transit,
    Inspecting,
}
fn advance(p: Phase, r: f64) -> Phase {
    if p == Phase::Transit && r > 0. {
        Phase::Inspecting
    } else {
        p
    }
}
fn main() {
    let mut p = Phase::Transit;
    for s in evaluate_along(&ready(), &yard(), &[sec(3), sec(4)]).0 {
        p = advance(p, s.v);
        println!("{} {p:?}", s.t.timestamp());
    }
}
```

</details>

[Continue →](complete.md)
