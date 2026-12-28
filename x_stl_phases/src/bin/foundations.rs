use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;

const DIST: &str = "distance";
const SPEED: &str = "speed";

fn main() {
    let mut p = Phase::Transit;
    for s in evaluate_along(&ready(), &yard(), &[sec(3), sec(4)]).0 {
        p = advance(p, s.v);
        println!("{} {p:?}", s.t.timestamp());
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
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

fn sec(n: i64) -> DateTime<Utc> {
    DateTime::<Utc>::from_timestamp(n, 0).unwrap()
}

pub struct Sample {
    pub t: DateTime<Utc>,
    pub v: f64,
}

fn sample(n: i64, v: f64) -> Sample {
    Sample { t: sec(n), v }
}

// A signal is a sequence of samples, ordered by time. We assume zero-order hold semantics, so the value of the signal at any time t is the value of the most recent sample at or before t.
pub struct Signal(Vec<Sample>);
/// Returns the value of the signal at time t, using zero-order hold semantics. If t is before the first sample, returns the value of the first sample. If t is after the last sample, returns the value of the last sample. If there are no samples, returns None.
impl Signal {
    pub fn at(&self, t: DateTime<Utc>) -> Option<f64> {
        let s = &self.0;
        if s.is_empty() {
            return None;
        }
        let i = s.partition_point(|s| s.t <= t);
        if i == 0 {
            // zoh: if t < s.t, return None
            return None;
        }
        Some(s[i - 1].v)
    }
}

pub struct Trace(HashMap<String, Signal>);

impl Trace {
    fn sample_times_in_window(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<DateTime<Utc>> {
        let mut times: Vec<DateTime<Utc>> = self
            .0
            .values()
            .flat_map(|sig| sig.0.iter().map(|sample| sample.t))
            .filter(|&t| t >= start && t <= end)
            .collect();
        times.sort_unstable();
        times.dedup();
        times
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Gt,
    Lt,
    Ge,
    Le,
}

#[derive(Clone, Debug)]
pub enum Formula {
    /// degenerative case
    Atom { channel: String, op: Op, bound: f64 },
    /// logical negation
    Not(Box<Formula>),
    /// logical conjunction
    And(Vec<Formula>),
    /// logical disjunction
    Or(Vec<Formula>),
    /// temparal conjunction
    Always {
        a: Duration,
        b: Duration,
        f: Box<Formula>,
    },
    // temporal disjunction
    Eventually {
        a: Duration,
        b: Duration,
        f: Box<Formula>,
    },
}

impl Formula {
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
            Formula::And(kids) => kids
                .iter()
                .map(|k| k.robustness(tr, t))
                .fold(f64::INFINITY, f64::min),
            Formula::Or(kids) => kids
                .iter()
                .map(|k| k.robustness(tr, t))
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

/// evaluate the forumula along this trace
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
fn clock() {
    assert_ne!(DIST, SPEED);
    assert_eq!(sec(4) - sec(1), Duration::seconds(3));
}

#[test]
fn timestamp() {
    let x = sample(3, 1.5);
    assert_eq!((x.t, x.v), (sec(3), 1.5));
}

#[test]
fn hold() {
    let s = Signal(vec![sample(1, 4.), sample(4, 0.)]);
    assert_eq!(s.at(sec(0)), None);
    assert_eq!(s.at(sec(1)), Some(4.));
    assert_eq!(s.at(sec(2)), Some(4.));
    assert_eq!(s.at(sec(3)), Some(4.));
    assert_eq!(s.at(sec(4)), Some(0.));
    assert_eq!(s.at(sec(5)), Some(0.));
    assert_eq!(Signal(vec![]).at(sec(1)), None);
}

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

#[test]
fn union() {
    assert_eq!(
        yard().sample_times_in_window(sec(2), sec(4)),
        vec![sec(3), sec(4)]
    );
}

#[test]
fn shape() {
    assert!(matches!(ready(), Formula::And(xs) if xs.len()==2));
}

#[test]
fn margins() {
    let r = evaluate_along(&ready(), &yard(), &[sec(3), sec(4)]);
    assert_eq!(r.at(sec(3)), Some(-3.));
    assert_eq!(r.at(sec(4)), Some(1.));
}

#[test]
fn one_edge() {
    assert_eq!(advance(Phase::Transit, 0.), Phase::Transit);
    assert_eq!(advance(Phase::Transit, 1.), Phase::Inspecting);
}
