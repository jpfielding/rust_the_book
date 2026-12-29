# Foundations · Replay a trace · Completed example

[Chapters](README.md) · [All tracks](../README.md)

Run `cargo run -p x_stl_phases --bin foundations` after finishing the chapters. 3 Transit, then 4 Inspecting.

<details>
<summary>Full program and tests</summary>

```rust
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
const DIST: &str = "distance";
const SPEED: &str = "speed";
fn sec(n: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(n, 0).unwrap()
}
#[test]
fn clock() {
    assert_ne!(DIST, SPEED);
    assert_eq!(sec(4) - sec(1), Duration::seconds(3));
}

/// A sample is a timestamped value.
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub t: DateTime<Utc>,
    pub v: f64,
}
fn sample(n: i64, v: f64) -> Sample {
    Sample { t: sec(n), v }
}
#[test]
fn timestamp() {
    let x = sample(3, 1.5);
    assert_eq!((x.t, x.v), (sec(3), 1.5));
}

/// A signal is a sequence of samples, ordered by time. We assume zero-order hold semantics, so the value of the signal at any time t is the value of the most recent sample at or before t.
pub struct Signal(pub Vec<Sample>);
impl Signal {
    /// Hold the latest value at or before t. Return None if none exists.
    pub fn at(&self, t: DateTime<Utc>) -> Option<f64> {
        let s = &self.0;
        if s.is_empty() {
            return None;
        }
        let i = s.partition_point(|s| s.t <= t);
        if i == 0 {
            return None;
        }
        Some(s[i - 1].v)
    }
}
#[test]
fn hold() {
    let s = Signal(vec![sample(1, 4.), sample(4, 0.)]);
    assert_eq!(s.at(sec(0)), None);
    assert_eq!(s.at(sec(1)), Some(4.));
    assert_eq!(s.at(sec(3)), Some(4.));
    assert_eq!(s.at(sec(4)), Some(0.));
    assert_eq!(s.at(sec(5)), Some(0.));
    assert_eq!(Signal(vec![]).at(sec(1)), None);
}

/// A trace is a mapping from channel names to signals.
pub struct Trace(pub HashMap<String, Signal>);
fn yard() -> Trace {
    Trace(HashMap::from([
        (DIST.into(), Signal(vec![sample(3, 2.)])),
        (SPEED.into(), Signal(vec![sample(1, 4.), sample(4, 0.)])),
    ]))
}
#[test]
fn independent() {
    let tr = yard();
    assert_eq!(tr.0[DIST].at(sec(3)), Some(2.));
    assert_eq!(tr.0[SPEED].at(sec(3)), Some(4.));
}

/// Returns a sorted list of all sample times in the trace that are within the given time window.
impl Trace {
    pub fn sample_times_in_window(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Vec<DateTime<Utc>> {
        let mut out: Vec<DateTime<Utc>> = self
            .0
            .values()
            .flat_map(|sig| sig.0.iter().map(|s| s.t))
            .filter(|&t| t >= from && t <= to)
            .collect();
        out.sort();
        out.dedup();
        out
    }
}
#[test]
fn union() {
    assert_eq!(
        yard().sample_times_in_window(sec(2), sec(4)),
        vec![sec(3), sec(4)]
    );
}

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
#[test]
fn shape() {
    assert!(matches!(ready(),Formula::And(xs) if xs.len()==2));
}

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
#[test]
fn margins() {
    let r = evaluate_along(&ready(), &yard(), &[sec(3), sec(4)]);
    assert_eq!(r.at(sec(3)), Some(-3.));
    assert_eq!(r.at(sec(4)), Some(1.));
}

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
#[test]
fn one_edge() {
    assert_eq!(advance(Phase::Transit, 0.), Phase::Transit);
    assert_eq!(advance(Phase::Transit, 1.), Phase::Inspecting);
}

struct Policy {
    name: &'static str,
    formula: Formula,
}
fn policies(p: Phase) -> Vec<Policy> {
    match p {
        Phase::Transit => vec![
            Policy {
                name: "travel-speed",
                formula: lt(SPEED, 5.),
            },
            Policy {
                name: "travel-range",
                formula: lt(DIST, 10.),
            },
        ],
        Phase::Inspecting => vec![
            Policy {
                name: "steady",
                formula: lt(SPEED, 0.5),
            },
            Policy {
                name: "close-up",
                formula: lt(DIST, 1.5),
            },
        ],
    }
}
fn report(p: Phase, tr: &Trace, t: DateTime<Utc>) -> Vec<(&'static str, f64)> {
    policies(p)
        .into_iter()
        .map(|rule| (rule.name, rule.formula.robustness(tr, t)))
        .collect()
}
fn main() {
    let tr = yard();
    let mut p = Phase::Transit;
    for s in evaluate_along(&ready(), &tr, &[sec(3), sec(4)]).0 {
        p = advance(p, s.v);
        println!("{} {p:?} {:?}", s.t.timestamp(), report(p, &tr, s.t));
    }
}
#[test]
fn switch_sets() {
    let tr = yard();
    let p = Phase::Transit;
    assert_eq!(
        report(p, &tr, sec(3)),
        vec![("travel-speed", 1.), ("travel-range", 8.)]
    );
    let next = advance(p, ready().robustness(&tr, sec(4)));
    assert_eq!(
        report(next, &tr, sec(4)),
        vec![("steady", 0.5), ("close-up", -0.5)]
    );
}
```

</details>
