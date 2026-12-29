# 07 · Make the first transition

[Back](06-rules.md) · [Chapters](README.md) · [Next](08-policies.md)

A formula answers a question at one instant. A phase remembers the decision between instants.

## Build in `foundations.rs`

Define Phase with Transit and Inspecting. Write advance(phase, margin) with just one legal edge. Leave `main` for the policy replay in chapter 08. Keep the formula independent of the machine.

## Check your work

```rust
#[test]
fn one_edge() {
    assert_eq!(advance(Phase::Transit, 0.), Phase::Transit);
    assert_eq!(advance(Phase::Transit, 1.), Phase::Inspecting);
}
```

Run `cargo test -p x_stl_phases --bin foundations`. A zero margin keeps Transit. A positive one starts inspection.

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

```

</details>

[Continue →](08-policies.md)
