# 05 · Build a guard as a formula

[Back](04-history.md) · [Chapters](README.md) · [Next](06-rules.md)

Inspection requires distance below 3 and speed below 1. The syntax tree can express that before a phase machine exists.

## Build in `foundations.rs`

Bring over Op and Formula from the demo. Use Box for a single recursive child and Vec for several. Add lt(channel, bound) and ready() using And. Keep implies as the demo’s derived operation.

## Check your work

```rust
#[test]
fn shape() {
    assert!(matches!(ready(),Formula::And(xs) if xs.len()==2));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. One guard contains two atomic comparisons.

<details>
<summary>Solution · compare after trying</summary>

```rust
/// The comparison operator for an atomic formula.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Gt,
    Lt,
    Ge,
    Le,
}

/// An STL formula is a closed, recursive syntax tree. The variants cover atomic
/// comparisons, the boolean connectives (negation, conjunction, disjunction), and
/// the bounded temporal operators (always, eventually). Implication is a derived
/// operator built from negation and disjunction (see [`implies`]).
///
/// Recursive variants box their children so the enum has a finite size.
#[derive(Clone, Debug)]
pub enum Formula {
    /// `channel op bound`, e.g. `speed > 60`.
    Atom { channel: String, op: Op, bound: f64 },
    /// Logical negation of a subformula.
    Not(Box<Formula>),
    /// Conjunction: satisfied iff every child is satisfied.
    And(Vec<Formula>),
    /// Disjunction: satisfied iff at least one child is satisfied.
    Or(Vec<Formula>),
    /// `always` over the relative window `[a, b]`: the subformula must hold at
    /// every sample time in the window.
    Always {
        a: Duration,
        b: Duration,
        f: Box<Formula>,
    },
    /// `eventually` over the relative window `[a, b]`: the subformula must hold at
    /// some sample time in the window.
    Eventually {
        a: Duration,
        b: Duration,
        f: Box<Formula>,
    },
}
/// `p -> q` is equivalent to `!p || q`.
pub fn implies(p: Formula, q: Formula) -> Formula {
    Formula::Or(vec![Formula::Not(Box::new(p)), q])
}
fn lt(channel: &str, bound: f64) -> Formula {
    Formula::Atom {
        channel: channel.into(),
        op: Op::Lt,
        bound,
    }
}
fn ready() -> Formula {
    Formula::And(vec![lt(DIST, 3.), lt(SPEED, 1.)])
}
```

</details>

[Continue →](06-rules.md)
