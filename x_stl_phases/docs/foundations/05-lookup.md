# 05 · Express the red-light rule

[Back](04-history.md) · [Chapters](README.md) · [Next](06-rules.md)

For this exercise, stopping means speed below 0.5 mph. A clear light also satisfies the rule.

**★ Build here** · [View in context](../visual-guide.md#rules)

```text
★ red_stop() → Formula::Or
                 ├─ red < 0.5
                 └─ speed < 0.5
```

## Build in `foundations.rs`

Recreate Op and the recursive Formula from x_stl_demo. Keep boxed unary children, vectors for And and Or, and Duration bounds for Always and Eventually. Add implies, lt and red_stop. Use a strict positive margin. This is a synthetic rule for one instant.

## Check your work

```rust
#[test]
fn shape() {
    assert!(matches!(red_stop(),Formula::Or(xs) if xs.len()==2));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. The rule contains two alternatives.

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
fn red_stop() -> Formula {
    Formula::Or(vec![lt(RED, 0.5), lt(SPEED, 0.5)])
}
```

</details>

[Continue →](06-rules.md)
