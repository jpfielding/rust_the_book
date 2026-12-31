# Foundations · Complete town drive example

[Chapters](README.md) · [Visual guide](../visual-guide.md)

Run `cargo run -p x_stl_phases --bin foundations` from the workspace root after finishing the chapters. At 2 red-stop fails. At 4 it passes in the same phase.

<details>
<summary>Full program and tests</summary>

```rust
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
const RED: &str = "red";
const SPEED: &str = "speed";
fn sec(n: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(n, 0).unwrap()
}

#[test]
fn clock() {
    assert_ne!(RED, SPEED);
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
fn street() -> Trace {
    Trace(HashMap::from([
        (
            SPEED.into(),
            Signal(vec![sample(0, 20.), sample(1, 4.), sample(3, 0.)]),
        ),
        (RED.into(), Signal(vec![sample(0, 1.)])),
        (
            "at_light".into(),
            Signal(vec![sample(0, 0.), sample(2, 1.)]),
        ),
    ]))
}

#[test]
fn independent() {
    let tr = street();
    assert_eq!(tr.0[SPEED].at(sec(2)), Some(4.));
    assert_eq!(tr.0[RED].at(sec(2)), Some(1.));
    assert_eq!(tr.0["at_light"].at(sec(2)), Some(1.));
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
        street().sample_times_in_window(sec(0), sec(4)),
        vec![sec(0), sec(1), sec(2), sec(3)]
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
fn red_stop() -> Formula {
    Formula::Or(vec![lt(RED, 0.5), lt(SPEED, 0.5)])
}

#[test]
fn shape() {
    assert!(matches!(red_stop(),Formula::Or(xs) if xs.len()==2));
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
    let s = evaluate_along(&red_stop(), &street(), &[sec(2), sec(4)]);
    assert_eq!(s.at(sec(2)), Some(-0.5));
    assert_eq!(s.at(sec(4)), Some(0.5));
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Town,
    StopLight,
}
fn advance(p: Phase, tr: &Trace, t: DateTime<Utc>) -> Phase {
    if p == Phase::Town
        && tr
            .0
            .get("at_light")
            .and_then(|s| s.at(t))
            .is_some_and(|x| x > 0.5)
    {
        Phase::StopLight
    } else {
        p
    }
}

#[test]
fn enter() {
    assert_eq!(advance(Phase::Town, &street(), sec(2)), Phase::StopLight);
}

fn report(p: Phase, tr: &Trace, t: DateTime<Utc>) -> Vec<(&'static str, f64)> {
    let local = match p {
        Phase::Town => ("town-speed", lt(SPEED, 25.)),
        Phase::StopLight => ("red-stop", red_stop()),
    };
    [local, ("moving-limit", lt(SPEED, 75.))]
        .into_iter()
        .map(|(name, f)| (name, f.robustness(tr, t)))
        .collect()
}
fn main() {
    let tr = street();
    let mut p = Phase::Town;
    for n in [0, 2, 4] {
        let t = sec(n);
        p = advance(p, &tr, t);
        println!("{n} {p:?} {:?}", report(p, &tr, t));
    }
}

#[test]
fn handoff() {
    assert_eq!(
        report(Phase::StopLight, &street(), sec(2)),
        vec![("red-stop", -0.5), ("moving-limit", 71.)]
    );
}
```

</details>
