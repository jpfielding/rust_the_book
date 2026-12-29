# Typestate · Prove each edge · Completed example

[Chapters](README.md) · [All tracks](../README.md)

Run `cargo run -p x_stl_phases --bin typestate` after finishing the chapters. Eight handoffs, ending on Surface at 65.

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

const ALT: &str = "alt_baro";
const RATE: &str = "baro_rate";
const GS: &str = "gs";
fn departure() -> Trace {
    Trace(HashMap::from([
        (ALT.into(), Signal(vec![sample(10, 120.)])),
        (RATE.into(), Signal(vec![sample(10, 1200.)])),
        (GS.into(), Signal(vec![sample(11, 150.)])),
    ]))
}
#[test]
fn gps() {
    assert_eq!(fresh(&departure(), GS, sec(13)), Some(150.));
    assert_eq!(fresh(&departure(), GS, sec(22)), None);
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Phase {
    Surface,
    DepartureClimb,
    EnrouteClimb,
    Cruise,
    EnrouteDescent,
    TerminalApproach,
}
use Phase::*;
fn guard(p: Phase) -> Formula {
    use Formula::And;
    And(match p {
        Surface => vec![lt(ALT, 50.), lt(GS, 45.)],
        DepartureClimb => vec![gt(ALT, 50.), lt(ALT, 10000.), gt(RATE, 250.)],
        EnrouteClimb => vec![gt(ALT, 10000.), gt(RATE, 250.)],
        Cruise => vec![gt(ALT, 10000.), gt(RATE, -250.), lt(RATE, 250.)],
        EnrouteDescent => vec![gt(ALT, 10000.), lt(RATE, -250.)],
        TerminalApproach => vec![gt(ALT, 50.), lt(ALT, 10000.), lt(RATE, 250.)],
    })
}
#[test]
fn candidate() {
    assert!(point(&guard(DepartureClimb), &departure(), sec(13)).unwrap() > 0.);
}

mod route {
    use super::Phase;
    pub struct State<P>(P);
    pub trait To<Q> {}
    impl<P> State<P> {
        fn go<Q>(self, q: Q) -> State<Q>
        where
            P: To<Q>,
        {
            State(q)
        }
    }
    struct Surface;
    struct DepartureClimb;
    struct EnrouteClimb;
    struct Cruise;
    struct EnrouteDescent;
    struct TerminalApproach;
    impl To<DepartureClimb> for Surface {}
    impl To<EnrouteClimb> for DepartureClimb {}
    impl To<Cruise> for EnrouteClimb {}
    impl To<EnrouteDescent> for Cruise {}
    impl To<TerminalApproach> for EnrouteDescent {}
    impl To<DepartureClimb> for TerminalApproach {}
    impl To<Surface> for TerminalApproach {}
    impl To<TerminalApproach> for DepartureClimb {}
    pub struct Flight(Node);
    enum Node {
        Surface(State<Surface>),
        DepartureClimb(State<DepartureClimb>),
        EnrouteClimb(State<EnrouteClimb>),
        Cruise(State<Cruise>),
        EnrouteDescent(State<EnrouteDescent>),
        TerminalApproach(State<TerminalApproach>),
    }
    impl Flight {
        pub fn new() -> Self {
            Self(Node::Surface(State(Surface)))
        }
        pub fn phase(&self) -> Phase {
            match &self.0 {
                Node::Surface(_) => Phase::Surface,
                Node::DepartureClimb(_) => Phase::DepartureClimb,
                Node::EnrouteClimb(_) => Phase::EnrouteClimb,
                Node::Cruise(_) => Phase::Cruise,
                Node::EnrouteDescent(_) => Phase::EnrouteDescent,
                Node::TerminalApproach(_) => Phase::TerminalApproach,
            }
        }
        pub fn advance(self, ok: impl Fn(Phase) -> bool) -> Self {
            Self(match self.0 {
                Node::Surface(s) if ok(Phase::DepartureClimb) => {
                    Node::DepartureClimb(s.go(DepartureClimb))
                }
                Node::DepartureClimb(s) if ok(Phase::EnrouteClimb) => {
                    Node::EnrouteClimb(s.go(EnrouteClimb))
                }
                Node::EnrouteClimb(s) if ok(Phase::Cruise) => Node::Cruise(s.go(Cruise)),
                Node::Cruise(s) if ok(Phase::EnrouteDescent) => {
                    Node::EnrouteDescent(s.go(EnrouteDescent))
                }
                Node::EnrouteDescent(s) if ok(Phase::TerminalApproach) => {
                    Node::TerminalApproach(s.go(TerminalApproach))
                }
                Node::TerminalApproach(s) if ok(Phase::DepartureClimb) => {
                    Node::DepartureClimb(s.go(DepartureClimb))
                }
                Node::TerminalApproach(s) if ok(Phase::Surface) => Node::Surface(s.go(Surface)),
                Node::DepartureClimb(s) if ok(Phase::TerminalApproach) => {
                    Node::TerminalApproach(s.go(TerminalApproach))
                }
                other => other,
            })
        }
    }
}
use route::Flight;
#[test]
fn edge() {
    assert_eq!(Flight::new().advance(|_| true).phase(), DepartureClimb);
    assert_eq!(Flight::new().advance(|p| p == Cruise).phase(), Surface);
}

fn decide(f: Flight, tr: &Trace, t: Time, entry: &mut Time) -> Flight {
    let before = f.phase();
    let next =
        f.advance(|p| held(&guard(p), tr, t, Duration::seconds(3), *entry).is_some_and(|r| r > 0.));
    if next.phase() != before {
        *entry = t;
    }
    next
}
#[test]
fn timer() {
    let mut e = sec(0);
    let f = decide(Flight::new(), &departure(), sec(11), &mut e);
    assert_eq!(f.phase(), Surface);
    assert_eq!(
        decide(f, &departure(), sec(13), &mut e).phase(),
        DepartureClimb
    );
    assert_eq!(e, sec(13));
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
        Surface => vec![
            Policy::now("taxi-speed", lt(GS, 45.)),
            Policy::now("ground-height", lt(ALT, 50.)),
        ],
        DepartureClimb => vec![
            Policy::now("departure-speed", lt(GS, 250.)),
            Policy::now("climb-rate", gt(RATE, 500.)),
        ],
        EnrouteClimb => vec![
            Policy::now("enroute-speed", lt(GS, 500.)),
            Policy::now("climb-ceiling", lt(RATE, 2500.)),
        ],
        Cruise => vec![
            Policy::now("cruise-speed", lt(GS, 480.)),
            Policy::now("level", Formula::And(vec![gt(RATE, -100.), lt(RATE, 100.)])),
        ],
        EnrouteDescent => vec![
            Policy::now("descent-speed", lt(GS, 450.)),
            Policy::now("sink-limit", gt(RATE, -2000.)),
        ],
        TerminalApproach => vec![
            Policy::now("approach-speed", lt(GS, 250.)),
            Policy::now("approach-sink", gt(RATE, -900.)),
        ],
    }
}
fn report(p: Phase, tr: &Trace, t: Time, entry: Time) -> Vec<Verdict> {
    let mut out: Vec<_> = policies(p)
        .into_iter()
        .map(|r| check(r, tr, t, entry))
        .collect();
    out.push(check(
        Policy::over("fleet-speed", lt(GS, 500.), 10),
        tr,
        t,
        sec(0),
    ));
    out
}
#[test]
fn handoff() {
    let mut tr = departure();
    assert_eq!(
        report(DepartureClimb, &tr, sec(13), sec(13)),
        vec![
            ("departure-speed", Some(100.)),
            ("climb-rate", Some(700.)),
            ("fleet-speed", None)
        ]
    );
    tr.0.remove(GS);
    assert_eq!(
        report(DepartureClimb, &tr, sec(13), sec(13))[1],
        ("climb-rate", Some(700.))
    );
}
fn flight() -> Vec<Message> {
    vec![
        obs("gs", 0, 20.),
        obs("alt_baro", 0, 0.),
        obs("baro_rate", 0, 0.),
        tick(0),
        obs("gs", 6, 25.),
        obs("alt_baro", 5, 0.),
        obs("baro_rate", 6, 0.),
        tick(6),
        obs("baro_rate", 10, 1200.),
        obs("alt_baro", 10, 120.),
        obs("gs", 10, 135.),
        tick(10),
        obs("gs", 11, 150.),
        tick(11),
        tick(13),
        obs("alt_baro", 18, 4000.),
        obs("baro_rate", 17, 1200.),
        obs("gs", 20, 210.),
        tick(21),
        obs("gs", 22, 265.),
        tick(22),
        obs("alt_baro", 23, 10200.),
        obs("baro_rate", 23, 1000.),
        tick(23),
        tick(26),
        obs("gs", 29, 420.),
        obs("alt_baro", 30, 30000.),
        obs("baro_rate", 30, 0.),
        tick(30),
        tick(33),
        obs("alt_baro", 37, 25000.),
        obs("baro_rate", 37, -1200.),
        obs("gs", 36, 350.),
        tick(40),
        obs("alt_baro", 44, 8000.),
        obs("gs", 44, 200.),
        obs("baro_rate", 43, -700.),
        tick(47),
        obs("baro_rate", 50, 600.),
        obs("alt_baro", 49, 1100.),
        obs("gs", 50, 150.),
        tick(53),
        obs("baro_rate", 56, -700.),
        obs("alt_baro", 57, 1200.),
        obs("gs", 56, 140.),
        tick(59),
        obs("alt_baro", 62, 0.),
        obs("gs", 62, 20.),
        tick(65),
    ]
}

fn run() -> Result<usize, Error> {
    let mut feed = Feed::new(Duration::seconds(10), 12);
    let mut f = Flight::new();
    let mut entry = sec(0);
    let mut changes = 0;
    for m in flight() {
        match m {
            Observe(k, s) => feed.push(k, s)?,
            Evaluate(t) => {
                let tr = feed.close(t)?;
                let old = f.phase();
                f = decide(f, &tr, t, &mut entry);
                let p = f.phase();
                if old != p {
                    changes += 1;
                }
                let scores = report(p, &tr, t, entry);
                println!("{} {p:?} {scores:?}", t.timestamp());
                if t == sec(22) {
                    assert_eq!(p, DepartureClimb);
                    assert_eq!(scores[0], ("departure-speed", Some(-15.)));
                    assert_eq!(scores[1].0, "climb-rate");
                }
                if t == sec(13) {
                    assert_eq!(scores[2].0, "fleet-speed");
                    assert!(scores[2].1.is_some());
                }
                if t == sec(26) {
                    assert_eq!(
                        scores.iter().map(|v| v.0).collect::<Vec<_>>(),
                        vec!["enroute-speed", "climb-ceiling", "fleet-speed"]
                    );
                }
                if t == sec(53) {
                    assert_eq!(p, DepartureClimb);
                }
            }
        }
    }
    Ok(changes)
}
fn main() -> Result<(), Error> {
    println!("{} changes", run()?);
    Ok(())
}
#[test]
fn route_test() {
    assert_eq!(run().unwrap(), 8);
}
```

</details>
