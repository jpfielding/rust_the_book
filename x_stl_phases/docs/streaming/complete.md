# Streaming · Compare two drivers · Completed example

[Chapters](README.md) · [All tracks](../README.md)

Run `cargo run -p x_stl_phases --bin streaming` after finishing the chapters. At 3 the drivers disagree. At 7 both report close-up −0.5, steady +0.5 and speed-limit +8.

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

#[derive(Clone, Copy)]
enum Message {
    Observe(&'static str, Sample),
    Evaluate(DateTime<Utc>),
}
use Message::*;
fn obs(key: &'static str, n: i64, v: f64) -> Message {
    Observe(key, sample(n, v))
}
fn tick(n: i64) -> Message {
    Evaluate(sec(n))
}
#[test]
fn separate() {
    assert!(matches!(obs(SPEED,4,0.),Observe("speed",s) if s.t==sec(4)));
    assert!(matches!(tick(3),Evaluate(t) if t==sec(3)));
}

use std::collections::VecDeque;
type Time = DateTime<Utc>;
#[derive(Debug, PartialEq)]
enum Error {
    Late,
    Order,
    Full,
    Invalid,
}
struct Feed {
    queues: HashMap<String, VecDeque<Sample>>,
    closed: Option<Time>,
    back: Duration,
    cap: usize,
}
impl Feed {
    fn new(back: Duration, cap: usize) -> Self {
        assert!(back >= Duration::zero() && cap > 0);
        Self {
            queues: HashMap::new(),
            closed: None,
            back,
            cap,
        }
    }
    fn push(&mut self, key: &str, s: Sample) -> Result<(), Error> {
        if !s.v.is_finite() {
            return Err(Error::Invalid);
        }
        if self.closed.is_some_and(|t| s.t <= t) {
            return Err(Error::Late);
        }
        let q = self.queues.entry(key.into()).or_default();
        if q.back().is_some_and(|x| s.t <= x.t) {
            return Err(Error::Order);
        }
        if q.len() >= self.cap {
            return Err(Error::Full);
        }
        q.push_back(s);
        Ok(())
    }
    fn close(&mut self, t: Time) -> Result<Trace, Error> {
        if self.closed.is_some_and(|last| t <= last) {
            return Err(Error::Late);
        }
        self.closed = Some(t);
        let mut tr = Trace(HashMap::new());
        for (key, q) in &mut self.queues {
            while q.get(1).is_some_and(|s| s.t <= t - self.back) {
                q.pop_front();
            }
            tr.0.insert(
                key.clone(),
                Signal(q.iter().take_while(|s| s.t <= t).copied().collect()),
            );
        }
        Ok(tr)
    }
}
#[test]
fn bounded() {
    let mut f = Feed::new(Duration::seconds(1), 2);
    f.push(SPEED, sample(1, 4.)).unwrap();
    f.push(SPEED, sample(4, 0.)).unwrap();
    assert_eq!(f.push(SPEED, sample(5, 1.)), Err(Error::Full));
    assert_eq!(f.close(sec(3)).unwrap().0[SPEED].at(sec(3)), Some(4.));
    assert_eq!(f.push(DIST, sample(3, 1.)), Err(Error::Late));
    f.close(sec(5)).unwrap();
    assert_eq!(f.queues[SPEED].len(), 1);
}

fn fresh(tr: &Trace, key: &str, t: Time) -> Option<f64> {
    let s = tr.0.get(key)?;
    let last = s.0.iter().rev().find(|x| x.t <= t)?;
    let age = Duration::seconds(if key == "gs" { 10 } else { 8 });
    if t - last.t > age {
        return None;
    }
    s.at(t)
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    Transit,
    Inspecting,
}
use Phase::*;
fn select(tr: &Trace, t: Time) -> Option<Phase> {
    match fresh(tr, "mode", t)? {
        0. => Some(Idle),
        1. => Some(Transit),
        2. => Some(Inspecting),
        _ => None,
    }
}
#[test]
fn command() {
    let mut tr = yard();
    tr.0.insert("mode".into(), Signal(vec![sample(3, 2.)]));
    assert_eq!(select(&tr, sec(2)), None);
    assert_eq!(select(&tr, sec(3)), Some(Inspecting));
    assert_eq!(select(&tr, sec(12)), None);
}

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
#[test]
fn one_hop() {
    let mut tr = yard();
    tr.0.insert("launch".into(), Signal(vec![sample(1, 1.)]));
    assert_eq!(guarded(Idle, &tr, sec(4)), Some(Transit));
    assert_eq!(guarded(Transit, &tr, sec(4)), Some(Inspecting));
    assert_eq!(guarded(Inspecting, &tr, sec(4)), None);
}

fn held(f: &Formula, tr: &Trace, now: Time, span: Duration, since: Time) -> Option<f64> {
    if span < Duration::zero() {
        return None;
    }
    let lo = now - span;
    if lo < since {
        return None;
    }
    let mut r = point(f, tr, lo)?;
    for t in tr.sample_times_in_window(lo, now) {
        if t > lo {
            r = r.min(point(f, tr, t - Duration::nanoseconds(1))?);
        }
        r = r.min(point(f, tr, t)?);
    }
    Some(r.min(point(f, tr, now)?))
}
#[test]
fn reentry() {
    let tr = yard();
    let w = Duration::seconds(3);
    assert_eq!(held(&ready(), &tr, sec(7), w, sec(1)), Some(1.));
    assert_eq!(held(&ready(), &tr, sec(7), w, sec(6)), None);
    assert_eq!(held(&ready(), &tr, sec(6), w, sec(1)), Some(-3.));
}

struct Policy {
    name: &'static str,
    formula: Formula,
    window: Option<Duration>,
}
impl Policy {
    fn now(name: &'static str, formula: Formula) -> Self {
        Self {
            name,
            formula,
            window: None,
        }
    }
    fn over(name: &'static str, formula: Formula, seconds: i64) -> Self {
        Self {
            name,
            formula,
            window: Some(Duration::seconds(seconds)),
        }
    }
}
type Verdict = (&'static str, Option<f64>);
fn check(rule: Policy, tr: &Trace, t: Time, start: Time) -> Verdict {
    let margin = match rule.window {
        None => point(&rule.formula, tr, t),
        Some(span) => held(&rule.formula, tr, t, span, start),
    };
    (rule.name, margin)
}

fn policies(p: Phase) -> Vec<Policy> {
    match p {
        Idle => vec![
            Policy::now("parked", lt(SPEED, 0.5)),
            Policy::now("idle-range", lt(DIST, 10.)),
        ],
        Transit => vec![
            Policy::now("travel-speed", lt(SPEED, 5.)),
            Policy::now("travel-range", lt(DIST, 10.)),
        ],
        Inspecting => vec![
            Policy::now("close-up", lt(DIST, 1.5)),
            Policy::over("steady", lt(SPEED, 0.5), 3),
        ],
    }
}
fn report(active: Option<Phase>, tr: &Trace, t: Time, entry: Time) -> Vec<Verdict> {
    let mut out: Vec<_> = active
        .into_iter()
        .flat_map(policies)
        .map(|r| check(r, tr, t, entry))
        .collect();
    out.push(check(
        Policy::now("speed-limit", lt(SPEED, 8.)),
        tr,
        t,
        sec(0),
    ));
    out
}
#[test]
fn sets() {
    let tr = yard();
    assert_eq!(
        report(Some(Inspecting), &tr, sec(4), sec(4)),
        vec![
            ("close-up", Some(-0.5)),
            ("steady", None),
            ("speed-limit", Some(8.))
        ]
    );
    assert_eq!(
        report(None, &tr, sec(4), sec(4)),
        vec![("speed-limit", Some(8.))]
    );
    assert_eq!(
        report(Some(Transit), &tr, sec(1), sec(1))[1],
        ("travel-range", None)
    );
}
fn replay(command: bool) -> Result<Vec<(Time, Phase, Vec<Verdict>)>, Error> {
    let span = Duration::seconds(3);
    let mut feed = Feed::new(span, 5);
    let mut p = Idle;
    let mut since = sec(0);
    let mut out = vec![];
    for m in [
        obs("launch", 1, 1.),
        obs("mode", 1, 1.),
        obs(SPEED, 1, 4.),
        tick(1),
        obs(SPEED, 4, 0.),
        obs(DIST, 3, 2.),
        obs("mode", 3, 2.),
        tick(3),
        tick(4),
        obs("done", 5, 0.),
        tick(7),
    ] {
        match m {
            Observe(k, s) => feed.push(k, s)?,
            Evaluate(t) => {
                let tr = feed.close(t)?;
                let next = if command {
                    select(&tr, t)
                } else {
                    guarded(p, &tr, t)
                };
                if let Some(target) = next {
                    if p != target {
                        p = target;
                        since = t;
                    }
                }
                out.push((t, p, report(next, &tr, t, since)));
            }
        }
    }
    Ok(out)
}
fn main() -> Result<(), Error> {
    for command in [true, false] {
        println!("command={command} {:?}", replay(command)?);
    }
    Ok(())
}
#[test]
fn compare() {
    let a = replay(true).unwrap();
    let b = replay(false).unwrap();
    assert_eq!(
        a[1],
        (
            sec(3),
            Inspecting,
            vec![
                ("close-up", Some(-0.5)),
                ("steady", None),
                ("speed-limit", Some(4.))
            ]
        )
    );
    assert_eq!(
        b[1],
        (
            sec(3),
            Transit,
            vec![
                ("travel-speed", Some(1.)),
                ("travel-range", Some(8.)),
                ("speed-limit", Some(4.))
            ]
        )
    );
    assert_eq!(a[3], b[3]);
    assert_eq!(a[3].2[1], ("steady", Some(0.5)));
}
```

</details>
