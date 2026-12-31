# 06 · Calculate the margin

[Back](05-lookup.md) · [Chapters](README.md) · [Next](07-phases.md)

The sign tells us whether the rule passes. A combined flag and speed margin has no single physical unit.

**★ Build here** · [View in context](../visual-guide.md#rules)

```text
  at 2 s    red 1 → −0.5     speed 4 → −3.5
★ Or takes max → −0.5
★ evaluate_along → Signal of margins
```

## Build in `foundations.rs`

Implement Formula::robustness and evaluate_along. Use signed distance for comparisons, negate for Not, min for And and max for Or. Fold Always and Eventually over sample times with +∞ and −∞ as identities. Keep the demo’s −∞ for missing atoms here. The live track checks availability before evaluation.

## Check your work

```rust
#[test]
fn margins() {
    let s = evaluate_along(&red_stop(), &street(), &[sec(2), sec(4)]);
    assert_eq!(s.at(sec(2)), Some(-0.5));
    assert_eq!(s.at(sec(4)), Some(0.5));
}
```

Run `cargo test -p x_stl_phases --bin foundations`. The speed at 4 is held from 3.

<details>
<summary>Solution · compare after trying</summary>

```rust
impl Formula {
    /// The robustness of a formula at time `t` is a real number indicating how
    /// strongly the formula is satisfied or violated there. Positive means
    /// satisfied, negative means violated, and the magnitude is the margin.
    ///
    /// - **Atom**: signed distance of the signal value to the threshold. A missing
    ///   channel or sample yields `-inf` (definitively violated).
    /// - **Not**: negation of the child's robustness.
    /// - **And**: minimum over the children (weakest link).
    /// - **Or**: maximum over the children (strongest witness).
    /// - **Always**: minimum of the subformula over the sample times in the window;
    ///   `+inf` if the window is empty (vacuously satisfied).
    /// - **Eventually**: maximum of the subformula over the sample times in the
    ///   window; `-inf` if the window is empty.
    pub fn robustness(&self, tr: &Trace, t: DateTime<Utc>) -> f64 {
        match self {
            Formula::Atom { channel, op, bound } => {
                let Some(sig) = tr.0.get(channel) else {
                    return f64::NEG_INFINITY;
                };
                let Some(v) = sig.at(t) else {
                    return f64::NEG_INFINITY;
                };
                match op {
                    Op::Gt | Op::Ge => v - bound,
                    Op::Lt | Op::Le => bound - v,
                }
            }
            Formula::Not(f) => -f.robustness(tr, t),
            Formula::And(children) => children
                .iter()
                .map(|c| c.robustness(tr, t))
                .fold(f64::INFINITY, f64::min),
            Formula::Or(children) => children
                .iter()
                .map(|c| c.robustness(tr, t))
                .fold(f64::NEG_INFINITY, f64::max),
            Formula::Always { a, b, f } => {
                let times = tr.sample_times_in_window(t + *a, t + *b);
                if times.is_empty() {
                    return f64::INFINITY;
                }
                times
                    .into_iter()
                    .map(|tau| f.robustness(tr, tau))
                    .fold(f64::INFINITY, f64::min)
            }
            Formula::Eventually { a, b, f } => {
                let times = tr.sample_times_in_window(t + *a, t + *b);
                if times.is_empty() {
                    return f64::NEG_INFINITY;
                }
                times
                    .into_iter()
                    .map(|tau| f.robustness(tr, tau))
                    .fold(f64::NEG_INFINITY, f64::max)
            }
        }
    }
}
/// Evaluates the robustness of the formula at all sample times in the trace, and returns a signal of the robustness
/// values at those times.
pub fn evaluate_along(spec: &Formula, tr: &Trace, times: &[DateTime<Utc>]) -> Signal {
    let samples = times
        .iter()
        .map(|&t| Sample {
            t,
            v: spec.robustness(tr, t),
        })
        .collect();
    Signal(samples)
}
```

</details>

[Continue →](07-phases.md)
