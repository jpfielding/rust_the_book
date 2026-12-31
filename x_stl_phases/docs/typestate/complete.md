# Typestate · Complete town drive example

[Chapters](README.md) · [Visual guide](../visual-guide.md)

Run `cargo run -p x_stl_phases --bin typestate` from the workspace root after finishing the chapters. Compare all seven rows with the route reference.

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
    assert_eq!(f.push(RED, sample(3, 1.)), Err(Error::Late));
    f.close(sec(5)).unwrap();
    assert_eq!(f.queues[SPEED].len(), 1);
}

fn fresh(tr: &Trace, key: &str, t: Time) -> Option<f64> {
    let s = tr.0.get(key)?;
    let last = s.0.iter().rev().find(|x| x.t <= t)?;
    let age = Duration::seconds(20);
    if t - last.t > age {
        return None;
    }
    s.at(t)
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Town,
    StopLight,
    Intersection,
    Interstate,
}
use Phase::*;
fn select(tr: &Trace, t: Time) -> Option<Phase> {
    match fresh(tr, "zone", t)? {
        0. => Some(Town),
        1. => Some(StopLight),
        2. => Some(Intersection),
        3. => Some(Interstate),
        _ => None,
    }
}

#[test]
fn zone() {
    let tr = Trace(HashMap::from([(
        "zone".into(),
        Signal(vec![sample(2, 1.)]),
    )]));
    assert_eq!(select(&tr, sec(1)), None);
    assert_eq!(select(&tr, sec(2)), Some(StopLight));
    assert_eq!(select(&tr, sec(23)), None);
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
    let (f, target) = match p {
        Town => (gt("at_light", 0.5), StopLight),
        StopLight => (gt("inside", 0.5), Intersection),
        Intersection => (gt("highway", 0.5), Interstate),
        Interstate => (lt("highway", 0.5), Town),
    };
    Some(if point(&f, tr, t)? > 0. { target } else { p })
}

#[test]
fn detector() {
    assert_eq!(guarded(Town, &street(), sec(2)), Some(StopLight));
    assert_eq!(guarded(StopLight, &street(), sec(2)), None);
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
fn boundary() {
    let tr = Trace(HashMap::from([(
        SPEED.into(),
        Signal(vec![sample(5, 8.), sample(7, 52.)]),
    )]));
    let f = lt(SPEED, 70.);
    let w = Duration::seconds(2);
    assert_eq!(held(&f, &tr, sec(8), w, sec(0)), Some(18.));
    assert_eq!(held(&f, &tr, sec(8), w, sec(8)), None);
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
        Town => vec![Policy::now("town-speed", lt(SPEED, 25.))],
        StopLight => vec![Policy::now("red-stop", red_stop())],
        Intersection => vec![
            Policy::now("clear-entry", lt(RED, 0.5)),
            Policy::now("crossing-speed", lt(SPEED, 15.)),
        ],
        Interstate => vec![
            Policy::now("highway-speed", lt(SPEED, 65.)),
            Policy::over("approach-speed", lt(SPEED, 70.), 2),
        ],
    }
}
fn report(p: Phase, tr: &Trace, t: Time) -> Vec<Verdict> {
    let mut rules = policies(p);
    rules.push(Policy::now("moving-limit", lt(SPEED, 75.)));
    rules.into_iter().map(|r| check(r, tr, t, sec(0))).collect()
}

#[test]
fn sets() {
    let mut tr = street();
    tr.0.remove(RED);
    assert_eq!(
        report(Intersection, &tr, sec(2)),
        vec![
            ("clear-entry", None),
            ("crossing-speed", Some(11.)),
            ("moving-limit", Some(71.))
        ]
    );
}

fn drive() -> Vec<Message> {
    vec![
        obs(SPEED, 0, 20.),
        obs(RED, 0, 1.),
        obs("zone", 0, 0.),
        obs("at_light", 0, 0.),
        obs("inside", 0, 0.),
        obs("highway", 0, 0.),
        tick(0),
        obs(SPEED, 1, 4.),
        obs("zone", 2, 1.),
        obs("at_light", 2, 1.),
        tick(2),
        obs(SPEED, 3, 0.),
        tick(4),
        obs(SPEED, 5, 8.),
        obs(RED, 5, 0.),
        obs("at_light", 5, 0.),
        obs("zone", 6, 2.),
        obs("inside", 6, 1.),
        tick(6),
        obs(SPEED, 7, 52.),
        obs("zone", 8, 3.),
        obs("inside", 8, 0.),
        obs("highway", 8, 1.),
        tick(8),
        obs(SPEED, 9, 68.),
        tick(10),
        obs(SPEED, 11, 22.),
        obs("zone", 12, 0.),
        obs("highway", 12, 0.),
        tick(12),
    ]
}

#[test]
fn ticks() {
    assert_eq!(
        drive()
            .into_iter()
            .filter_map(|m| if let Evaluate(t) = m {
                Some(t.timestamp())
            } else {
                None
            })
            .collect::<Vec<_>>(),
        vec![0, 2, 4, 6, 8, 10, 12]
    );
}

#[derive(Clone, Copy)]
enum Driver {
    Zone,
    Detectors,
}
impl Driver {
    fn request(self, p: Phase, tr: &Trace, t: Time) -> Option<Phase> {
        match self {
            Self::Zone => select(tr, t),
            Self::Detectors => guarded(p, tr, t),
        }
    }
}

#[test]
fn requests() {
    assert_eq!(Driver::Zone.request(Town, &street(), sec(2)), None);
    assert_eq!(
        Driver::Detectors.request(Town, &street(), sec(2)),
        Some(StopLight)
    );
}

mod route {
    use super::Phase;
    struct Local;
    struct Light;
    struct Crossing;
    struct Freeway;
    struct State<P>(P);
    trait To<Q> {}
    impl To<Light> for Local {}
    impl To<Crossing> for Light {}
    impl To<Freeway> for Crossing {}
    impl To<Local> for Freeway {}
    impl<P> State<P> {
        fn go<Q>(self, next: Q) -> State<Q>
        where
            P: To<Q>,
        {
            State(next)
        }
    }
    enum Node {
        Town(State<Local>),
        StopLight(State<Light>),
        Intersection(State<Crossing>),
        Interstate(State<Freeway>),
    }
    pub struct Route(Node);
    impl Route {
        pub fn new() -> Self {
            Self(Node::Town(State(Local)))
        }
        pub fn phase(&self) -> Phase {
            match &self.0 {
                Node::Town(_) => Phase::Town,
                Node::StopLight(_) => Phase::StopLight,
                Node::Intersection(_) => Phase::Intersection,
                Node::Interstate(_) => Phase::Interstate,
            }
        }
        pub fn advance(self, want: Option<Phase>) -> Self {
            Self(match (self.0, want) {
                (Node::Town(s), Some(Phase::StopLight)) => Node::StopLight(s.go(Light)),
                (Node::StopLight(s), Some(Phase::Intersection)) => {
                    Node::Intersection(s.go(Crossing))
                }
                (Node::Intersection(s), Some(Phase::Interstate)) => Node::Interstate(s.go(Freeway)),
                (Node::Interstate(s), Some(Phase::Town)) => Node::Town(s.go(Local)),
                (node, _) => node,
            })
        }
    }
}
use route::Route;

#[test]
fn edges() {
    let r = Route::new().advance(Some(Interstate));
    assert_eq!(r.phase(), Town);
    let r = r.advance(Some(StopLight));
    assert_eq!(r.advance(None).phase(), StopLight);
}

fn decide(route: Route, driver: Driver, tr: &Trace, t: Time) -> Route {
    let want = driver.request(route.phase(), tr, t);
    route.advance(want)
}

#[test]
fn one_step() {
    let mut tr = street();
    tr.0.insert("inside".into(), Signal(vec![sample(2, 1.)]));
    let r = decide(Route::new(), Driver::Detectors, &tr, sec(2));
    assert_eq!(r.phase(), StopLight);
}

type Row = (Time, Phase, Vec<Verdict>);
struct Monitor {
    feed: Feed,
    route: Route,
    driver: Driver,
}
impl Monitor {
    fn new(driver: Driver) -> Self {
        Self {
            feed: Feed::new(Duration::seconds(2), 5),
            route: Route::new(),
            driver,
        }
    }
    fn accept(mut self, m: Message) -> Result<(Self, Option<Row>), Error> {
        let row = match m {
            Observe(k, s) => {
                self.feed.push(k, s)?;
                None
            }
            Evaluate(t) => {
                let tr = self.feed.close(t)?;
                self.route = decide(self.route, self.driver, &tr, t);
                let p = self.route.phase();
                Some((t, p, report(p, &tr, t)))
            }
        };
        Ok((self, row))
    }
}

#[test]
fn continuous() {
    let (m, row) = Monitor::new(Driver::Zone)
        .accept(obs(SPEED, 0, 20.))
        .unwrap();
    assert!(row.is_none());
    let (_, row) = m.accept(tick(0)).unwrap();
    assert_eq!(row.unwrap().2[0], ("town-speed", Some(5.)));
}

fn run(driver: Driver, messages: Vec<Message>) -> Result<Vec<Row>, Error> {
    let mut m = Monitor::new(driver);
    let mut rows = vec![];
    for msg in messages {
        let (next, row) = m.accept(msg)?;
        m = next;
        if let Some(r) = row {
            rows.push(r);
        }
    }
    Ok(rows)
}
fn main() -> Result<(), Error> {
    for (t, p, v) in run(Driver::Detectors, drive())? {
        println!("{} {p:?} {v:?}", t.timestamp());
    }
    Ok(())
}

#[test]
fn drive_test() {
    let rows = run(Driver::Zone, drive()).unwrap();
    assert_eq!(rows, run(Driver::Detectors, drive()).unwrap());
    assert_eq!(
        rows.iter().map(|r| r.1).collect::<Vec<_>>(),
        vec![
            Town,
            StopLight,
            StopLight,
            Intersection,
            Interstate,
            Interstate,
            Town
        ]
    );
    assert_eq!(rows[3].2[0], ("clear-entry", Some(0.5)));
    assert_eq!(rows[4].2[1], ("approach-speed", Some(18.)));
    assert_eq!(rows[5].2[0], ("highway-speed", Some(-3.)));
    let mut red = drive();
    red.retain(|m| !matches!(m,Observe("red",s) if s.t==sec(5)));
    let changed = run(Driver::Detectors, red).unwrap();
    assert_eq!(
        changed[3],
        (
            sec(6),
            Intersection,
            vec![
                ("clear-entry", Some(-0.5)),
                ("crossing-speed", Some(7.)),
                ("moving-limit", Some(67.))
            ]
        )
    );
}
```

</details>
