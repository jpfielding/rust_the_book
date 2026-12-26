# 03 · Give each phase a guard

[Back](02-selector.md) · [Chapters](README.md) · [Next](04-windows.md)

A declared mode may disagree with the instruments. Run exactly one outgoing test per decision.

## Build in `streaming.rs`

Write point to validate every leaf of an instantaneous formula before calling robustness. Reject temporal children here. Then match the source phase to one edge. Start on launch > 0.5, inspect on ready(), return on done > 0.5. Propagate None on missing evidence.

## Check your work

```rust
#[test]
fn one_hop() {
    let mut tr = yard();
    tr.0.insert("launch".into(), Signal(vec![sample(1, 1.)]));
    assert_eq!(guarded(Idle, &tr, sec(4)), Some(Transit));
    assert_eq!(guarded(Transit, &tr, sec(4)), Some(Inspecting));
    assert_eq!(guarded(Inspecting, &tr, sec(4)), None);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. Even when both guards pass, Idle advances only to Transit.

<details>
<summary>Solution · compare after trying</summary>

```rust
fn point(f: &Formula, tr: &Trace, t: Time) -> Option<f64> {
    use Formula::*;
    fn known(f: &Formula, tr: &Trace, t: Time) -> bool {
        match f {
            Atom { channel, .. } => fresh(tr, channel, t).is_some(),
            Not(x) => known(x, tr, t),
            And(xs) | Or(xs) => xs.iter().all(|x| known(x, tr, t)),
            Always { .. } | Eventually { .. } => false,
        }
    }
    known(f, tr, t).then(|| f.robustness(tr, t))
}
fn gt(channel: &str, bound: f64) -> Formula {
    Formula::Atom {
        channel: channel.into(),
        op: Op::Gt,
        bound,
    }
}
fn guarded(p: Phase, tr: &Trace, t: Time) -> Option<Phase> {
    let (guard, next) = match p {
        Idle => (gt("launch", 0.5), Transit),
        Transit => (ready(), Inspecting),
        Inspecting => (gt("done", 0.5), Idle),
    };
    Some(if point(&guard, tr, t)? > 0. { next } else { p })
}
```

</details>

[Continue →](04-windows.md)
