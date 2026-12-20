# Typestate — Complete program

← [05 · Hand off policies in flight](05-flight.md) · [Chapters](README.md) · [Further exercises](further.md)


<details><summary>Solution · Full typestate aircraft monitor and tests</summary>

This is the entire [runnable example](../../examples/typestate.rs). From the workspace root, run `cargo test -p x_stl_phases --example typestate` and `cargo run -p x_stl_phases --example typestate`. Compare the handoffs with the other aircraft edition. Both should print the same eight changes, including a go-around.

```rust
use std::{
    collections::{BTreeMap, VecDeque},
    time::Duration,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Timestamp(Duration);
fn sec(n: u64) -> Timestamp {
    Timestamp(Duration::from_secs(n))
}
type Name = &'static str;
struct SampleFrame {
    t: Timestamp,
    values: BTreeMap<Name, f64>,
}
fn frame(t: u64, alt: f64, rate: f64, speed: f64) -> SampleFrame {
    SampleFrame {
        t: sec(t),
        values: BTreeMap::from([("alt_baro", alt), ("baro_rate", rate), ("gs", speed)]),
    }
}

#[derive(Default)]
struct History(VecDeque<SampleFrame>);
impl History {
    fn push(&mut self, f: SampleFrame, horizon: Duration) {
        assert!(self.0.back().is_none_or(|prev| prev.t < f.t));
        let cutoff = Timestamp(f.t.0.saturating_sub(horizon));
        self.0.push_back(f);
        // Carry the last observation of each sparse channel to the retained boundary.
        while self.0.get(1).is_some_and(|next| next.t <= cutoff) {
            let old = self.0.pop_front().unwrap();
            let first = self.0.front_mut().unwrap();
            for (key, v) in old.values {
                first.values.entry(key).or_insert(v);
            }
        }
    }
    fn get(&self, t: Timestamp, key: Name) -> Option<f64> {
        self.0
            .iter()
            .rev()
            .filter(|f| f.t <= t)
            .find_map(|f| f.values.get(key).copied())
    }
}
#[derive(Clone, Copy)]
enum Op {
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
}
use Op::*;
#[derive(Clone)]
enum Formula {
    Atom(Name, Op, f64),
    #[cfg_attr(not(test), allow(dead_code))]
    Not(Box<Formula>),
    And(Vec<Formula>),
    Or(Vec<Formula>),
    Implies(Box<Formula>, Box<Formula>),
    Historically(Duration, Box<Formula>),
    #[cfg_attr(not(test), allow(dead_code))]
    Once(Duration, Box<Formula>),
}
use Formula::*;
fn past(seconds: u64, f: Formula) -> Formula {
    Historically(sec(seconds).0, Box::new(f))
}
fn eval_at(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> Option<f64> {
    let eval = |x: &Formula| eval_at(x, h, t, epoch);
    let inf = f64::INFINITY;
    Some(match f {
        Atom(key, op, k) => {
            let d = h.get(t, key)? - k;
            match op {
                Gt | Ge => d,
                Lt | Le => -d,
                Eq if d.abs() < 1e-6 => inf,
                Eq => -inf,
            }
        }
        Not(x) => -eval(x)?,
        Implies(a, b) => (-eval(a)?).max(eval(b)?),
        And(xs) => xs.iter().try_fold(inf, |v, x| Some(v.min(eval(x)?)))?,
        Or(xs) => xs.iter().try_fold(-inf, |v, x| Some(v.max(eval(x)?)))?,
        Historically(w, x) | Once(w, x) => {
            let lo = Timestamp(t.0.checked_sub(*w)?);
            if lo < epoch {
                return None;
            }
            let mut v = eval_at(x, h, lo, epoch)?;
            for s in h.0.iter().filter(|s| lo < s.t && s.t <= t) {
                let r = eval_at(x, h, s.t, epoch)?;
                v = if matches!(f, Historically(..)) {
                    v.min(r)
                } else {
                    v.max(r)
                };
            }
            v
        }
    })
}
#[test]
fn held_boundary() {
    let mut h = History::default();
    for (t, v) in [(0, 50.), (2, 25.)] {
        h.push(frame(t, 0., 0., v), sec(10).0);
    }
    let slow = Atom("gs", Lt, 45.);
    let rule = past(3, slow.clone());
    assert_eq!(eval_at(&rule, &h, sec(4), sec(0)), Some(-5.));
    assert_eq!(eval_at(&rule, &h, sec(4), sec(2)), None);
    assert_eq!(eval_at(&rule, &h, sec(5), sec(2)), Some(20.));
    assert_eq!(
        eval_at(&Once(sec(3).0, Box::new(slow)), &h, sec(4), sec(0)),
        Some(20.)
    );
    assert_eq!(
        eval_at(&Not(Box::new(Atom("missing", Eq, 1.))), &h, sec(4), sec(0)),
        None
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
enum FlightPhase {
    #[default]
    Unknown = -1,
    Surface,
    DepartureClimb,
    EnrouteClimb,
    Cruise,
    EnrouteDescent,
    TerminalApproach,
}
use FlightPhase::*;
impl FlightPhase {
    const RIBBON: [Self; 6] = [
        Surface,
        DepartureClimb,
        EnrouteClimb,
        Cruise,
        EnrouteDescent,
        TerminalApproach,
    ];
    fn id(self) -> f64 {
        self as i8 as f64
    }
}
fn phase_guard(p: FlightPhase) -> Formula {
    let alt = |op, k| Atom("alt_baro", op, k);
    let vertical = |op, k| Atom("baro_rate", op, k);
    let airborne = Or(vec![alt(Ge, 50.), Atom("gs", Ge, 45.)]);
    And(match p {
        Surface => vec![alt(Lt, 50.), Atom("gs", Lt, 45.)],
        DepartureClimb => vec![airborne, alt(Lt, 10000.), vertical(Gt, 250.)],
        EnrouteClimb => vec![alt(Ge, 10000.), vertical(Gt, 250.)],
        Cruise => vec![alt(Ge, 10000.), vertical(Ge, -250.), vertical(Le, 250.)],
        EnrouteDescent => vec![alt(Ge, 10000.), vertical(Lt, -250.)],
        TerminalApproach => vec![airborne, alt(Lt, 10000.), vertical(Le, 250.)],
        Unknown => return Or(vec![]),
    })
}
fn classify_phase(h: &History, t: Timestamp) -> FlightPhase {
    let mut tie = Unknown;
    for p in [
        Cruise,
        EnrouteClimb,
        EnrouteDescent,
        TerminalApproach,
        DepartureClimb,
        Surface,
    ] {
        if let Some(r) = eval_at(&phase_guard(p), h, t, t) {
            if r > 0. {
                return p;
            }
            if r == 0. && tie == Unknown {
                tie = p
            }
        }
    }
    tie
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TransitionKind {
    Nominal,
    GoAround,
    StepClimb,
    AnomalousJump,
}
use TransitionKind::*;
fn classify_transition(a: FlightPhase, b: FlightPhase) -> TransitionKind {
    match (a, b) {
        (TerminalApproach, DepartureClimb) => GoAround,
        (EnrouteDescent, EnrouteClimb | Cruise) => StepClimb,
        (Unknown, _)
        | (_, Unknown)
        | (Surface, DepartureClimb | TerminalApproach)
        | (DepartureClimb, EnrouteClimb | Cruise | TerminalApproach)
        | (EnrouteClimb, Cruise | DepartureClimb | EnrouteDescent)
        | (Cruise, EnrouteDescent | EnrouteClimb)
        | (EnrouteDescent, TerminalApproach)
        | (TerminalApproach, Surface | EnrouteDescent) => Nominal,
        _ => AnomalousJump,
    }
}
#[derive(Default)]
struct Core {
    handoff: Option<PolicyHandoff>,
    history: History,
    start: Option<Timestamp>,
    entered: Option<Timestamp>,
    previous: Option<FlightPhase>,
    pending: Option<FlightPhase>,
    transitions: Vec<(Timestamp, FlightPhase, FlightPhase, TransitionKind, f64)>,
}
impl Core {
    fn ingest(&mut self, f: SampleFrame, hold: u64) -> FlightPhase {
        let t = f.t;
        self.start.get_or_insert(t);
        let has_alt = f.values.contains_key("alt_baro");
        self.history.push(f, sec(10.max(hold)).0);
        self.pending = None;
        self.handoff = None;
        if has_alt {
            classify_phase(&self.history, t)
        } else {
            Unknown
        }
    }
    fn enter(&mut self, from: FlightPhase, to: FlightPhase, rho: f64) {
        let t = self.history.0.back().unwrap().t;
        self.entered = Some(t);
        if from != Unknown {
            self.handoff = Some(compute_policy_handoff(from, to, &standing()));
            self.previous = Some(from);
            self.transitions
                .push((t, from, to, classify_transition(from, to), rho));
        }
    }
    fn stamp(&mut self, p: FlightPhase) {
        let f = self.history.0.back_mut().unwrap();
        f.values.insert("flight_phase_id", p.id());
        f.values.insert(
            "flight_phase_prev_id",
            self.previous.unwrap_or(Unknown).id(),
        );
    }
}
#[test]
fn boundaries_and_edges() {
    for (alt, r, gs, p) in [
        (10000., 250., 200., Cruise),
        (10000., 251., 200., EnrouteClimb),
        (50., 0., 40., TerminalApproach),
    ] {
        assert_eq!(Core::default().ingest(frame(0, alt, r, gs), 0), p);
    }
    let mut counts = [0; 4];
    for a in FlightPhase::RIBBON {
        for b in FlightPhase::RIBBON {
            if a != b {
                counts[classify_transition(a, b) as usize] += 1;
            }
        }
    }
    assert_eq!(counts, [13, 1, 2, 14]);
}
mod typed {
    use super::*;
    use std::{
        marker::PhantomData,
        ops::ControlFlow::{self, Break, Continue},
    };
    mod sealed {
        pub trait Sealed {}
    }
    pub(super) trait PhaseState: sealed::Sealed {
        const ID: FlightPhase;
    }
    pub(super) trait CanTransitionTo<N: PhaseState>: PhaseState {
        const KIND: TransitionKind;
    }
    pub(super) struct Monitor<S: PhaseState> {
        core: Core,
        state: PhantomData<S>,
    }
    // The proof owns the source so it cannot be used with a different flight.
    pub(super) struct GuardProof<S: PhaseState, N: PhaseState> {
        source: Monitor<S>,
        rho: f64,
        target: PhantomData<N>,
    }
    impl<S: PhaseState> Monitor<S> {
        fn wrap(core: Core) -> Self {
            Self {
                core,
                state: PhantomData,
            }
        }
        fn check_guard<N: PhaseState>(self, hold: u64) -> ControlFlow<Self, GuardProof<S, N>>
        where
            S: CanTransitionTo<N>,
        {
            match self.core.evidence(N::ID, hold) {
                Some(rho) => Continue(GuardProof {
                    source: self,
                    rho,
                    target: PhantomData,
                }),
                None => Break(self),
            }
        }
        fn transition<N: PhaseState>(proof: GuardProof<S, N>) -> Monitor<N>
        where
            S: CanTransitionTo<N>,
        {
            let mut core = proof.source.core;
            debug_assert_eq!(S::KIND, classify_transition(S::ID, N::ID));
            core.enter(S::ID, N::ID, proof.rho);
            Monitor::wrap(core)
        }
        fn anomalous_jump_to<N: PhaseState>(mut self, rho: f64) -> Monitor<N> {
            assert_eq!(classify_transition(S::ID, N::ID), AnomalousJump);
            self.core.enter(S::ID, N::ID, rho);
            Monitor::wrap(self.core)
        }
    }
    impl Monitor<TerminalApproach> {
        fn go_around(
            proof: GuardProof<TerminalApproach, DepartureClimb>,
        ) -> Monitor<DepartureClimb> {
            Self::transition(proof)
        }
    }
    macro_rules! phases {
        ($($p:ident),+) => {
            $(
                pub(super) struct $p;
                impl sealed::Sealed for $p {}
                impl PhaseState for $p { const ID: FlightPhase = FlightPhase::$p; }
            )+
            pub(super) enum FlightMonitor {
                AwaitingPhase(Core),
                $($p(Monitor<$p>)),+
            }
            impl Default for FlightMonitor {
                fn default() -> Self { Self::AwaitingPhase(Core::default()) }
            }
            impl FlightMonitor {
                pub(super) fn phase(&self) -> FlightPhase {
                    match self {
                        Self::AwaitingPhase(_) => Unknown,
                        $(Self::$p(_) => FlightPhase::$p),+
                    }
                }
                pub(super) fn core(&self) -> &Core {
                    match self {
                        Self::AwaitingPhase(c) => c,
                        $(Self::$p(m) => &m.core),+
                    }
                }
                fn core_mut(&mut self) -> &mut Core {
                    match self {
                        Self::AwaitingPhase(c) => c,
                        $(Self::$p(m) => &mut m.core),+
                    }
                }
                fn acquire(mut c: Core, p: FlightPhase) -> Self {
                    c.enter(Unknown, p, 0.);
                    match p {
                        Unknown => unreachable!(),
                        $(FlightPhase::$p => Self::$p(Monitor::wrap(c))),+
                    }
                }
                fn jump<S: PhaseState>(m: Monitor<S>, p: FlightPhase, rho: f64) -> Self {
                    match p {
                        Unknown => unreachable!(),
                        $(FlightPhase::$p => Self::$p(m.anomalous_jump_to::<$p>(rho))),+
                    }
                }
            }
        }
    }
    phases!(
        Surface,
        DepartureClimb,
        EnrouteClimb,
        Cruise,
        EnrouteDescent,
        TerminalApproach
    );

    // One edge list generates both the trait implementations and the dispatcher.
    macro_rules! edges {
        ($($a:ident => $b:ident : $kind:ident, $method:ident);+ $(;)?) => {
            $(impl CanTransitionTo<$b> for $a { const KIND: TransitionKind = $kind; })+
            impl FlightMonitor {
                fn advance(self, p: FlightPhase, hold: u64) -> Self {
                    match (self, p) {
                        (Self::AwaitingPhase(c), p) => Self::acquire(c, p),
                        $((Self::$a(m), FlightPhase::$b) => match m.check_guard::<$b>(hold) {
                            Continue(proof) => Self::$b(Monitor::<$a>::$method(proof)),
                            Break(m) => Self::$a(m),
                        },)+
                        (other, p) => other.unexpected(p, hold),
                    }
                }
            }
        }
    }
    edges! {
        Surface => DepartureClimb: Nominal, transition;
        Surface => TerminalApproach: Nominal, transition;
        DepartureClimb => EnrouteClimb: Nominal, transition;
        DepartureClimb => Cruise: Nominal, transition;
        DepartureClimb => TerminalApproach: Nominal, transition;
        EnrouteClimb => Cruise: Nominal, transition;
        EnrouteClimb => DepartureClimb: Nominal, transition;
        EnrouteClimb => EnrouteDescent: Nominal, transition;
        Cruise => EnrouteDescent: Nominal, transition;
        Cruise => EnrouteClimb: Nominal, transition;
        EnrouteDescent => TerminalApproach: Nominal, transition;
        TerminalApproach => Surface: Nominal, transition;
        TerminalApproach => EnrouteDescent: Nominal, transition;
        TerminalApproach => DepartureClimb: GoAround, go_around;
        EnrouteDescent => EnrouteClimb: StepClimb, transition;
        EnrouteDescent => Cruise: StepClimb, transition;
    }
    impl FlightMonitor {
        fn unexpected(self, p: FlightPhase, hold: u64) -> Self {
            let Some(rho) = self.core().evidence(p, hold) else {
                return self;
            };
            match self {
                Self::Surface(m) => Self::jump(m, p, rho),
                Self::DepartureClimb(m) => Self::jump(m, p, rho),
                Self::EnrouteClimb(m) => Self::jump(m, p, rho),
                Self::Cruise(m) => Self::jump(m, p, rho),
                Self::EnrouteDescent(m) => Self::jump(m, p, rho),
                Self::TerminalApproach(m) => Self::jump(m, p, rho),
                Self::AwaitingPhase(_) => unreachable!(),
            }
        }
        pub(super) fn step(mut self, f: SampleFrame, hold: u64) -> Self {
            let target = self.core_mut().ingest(f, hold);
            if target != Unknown && target != self.phase() {
                self = self.advance(target, hold);
                if self.phase() != target {
                    self.core_mut().pending = Some(target);
                }
            }
            let p = self.phase();
            self.core_mut().stamp(p);
            self
        }
    }
}
use typed::FlightMonitor;
type Machine = FlightMonitor;
impl Machine {
    fn feed(self, f: SampleFrame, hold: u64) -> Self {
        self.step(f, hold)
    }
    fn view(&self) -> (FlightPhase, &Core) {
        (self.phase(), self.core())
    }
}
#[test]
fn instant() {
    let m = Machine::default()
        .feed(frame(0, 0., 0., 15.), 0)
        .feed(frame(5, 120., 900., 135.), 0);
    let (p, c) = m.view();
    assert_eq!(p, DepartureClimb);
    assert_eq!(c.transitions.len(), 1);
    assert_eq!(c.history.get(sec(5), "flight_phase_prev_id"), Some(0.));
    assert_eq!(c.history.get(sec(5), "flight_phase_id"), Some(1.));
}

impl Core {
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> {
        let t = self.history.0.back()?.t;
        let guard = phase_guard(target);
        let Some(epoch) = self.entered else {
            return eval_at(&guard, &self.history, t, t);
        };
        eval_at(&past(hold, guard), &self.history, t, epoch).filter(|r| *r >= 0.)
    }
}
#[test]
fn glitch_then_liftoff() {
    let mut m = Machine::default();
    for (t, a, r, g) in [
        (0, 0., 0., 20.),
        (10, 80., 600., 120.),
        (11, 0., 0., 22.),
        (20, 120., 1200., 135.),
        (21, 220., 1400., 150.),
        (23, 500., 1500., 170.),
        (24, 10200., 1000., 260.),
        (26, 10500., 1000., 260.),
        (27, 10700., 1000., 260.),
    ] {
        m = m.feed(frame(t, a, r, g), 3);
        let (p, c) = m.view();
        assert_eq!(
            p,
            match t {
                0..=21 => Surface,
                23..=26 => DepartureClimb,
                _ => EnrouteClimb,
            }
        );
        assert_eq!(c.pending.is_some(), matches!(t, 10 | 20 | 21 | 24 | 26));
    }
    let (_, c) = m.view();
    assert_eq!(c.transitions[0].4, 90.);
    assert_eq!(c.transitions[1].4, 200.);
}

type Rules = Vec<(Name, Formula)>;
fn range(low: f64, high: f64) -> Formula {
    And(vec![
        Atom("baro_rate", Gt, low),
        Atom("baro_rate", Lt, high),
    ])
}
fn sessions(p: FlightPhase) -> Rules {
    match p {
        Unknown => vec![],
        Surface => vec![("phase-taxi-speed", past(6, Atom("gs", Lt, 45.)))],
        DepartureClimb => vec![
            ("phase-dep-climb-rate", past(8, Atom("baro_rate", Gt, 200.))),
            ("phase-dep-speed-cap", past(8, Atom("gs", Lt, 250.))),
        ],
        EnrouteClimb => vec![("phase-enroute-climb-rate", past(8, range(100., 4500.)))],
        Cruise => vec![("phase-cruise-level-hold", past(10, range(-400., 400.)))],
        EnrouteDescent => vec![("phase-enroute-descent-rate", past(8, range(-3500., -100.)))],
        TerminalApproach => vec![
            ("phase-terminal-speed-cap", past(8, Atom("gs", Lt, 250.))),
            (
                "phase-terminal-descent-rate",
                past(8, Atom("baro_rate", Gt, -2500.)),
            ),
        ],
    }
}
fn when(a: Formula, b: Formula) -> Formula {
    Implies(Box::new(a), Box::new(b))
}
fn is_phase(p: FlightPhase) -> Formula {
    Atom("flight_phase_id", Eq, p.id())
}
fn standing() -> Rules {
    vec![
        ("vertical-rate-envelope", past(10, range(-4000., 4000.))),
        (
            "terminal-speed-cap",
            past(10, when(Atom("alt_baro", Lt, 10000.), Atom("gs", Lt, 250.))),
        ),
        (
            "phase-climb-positive-rate",
            past(
                6,
                when(is_phase(DepartureClimb), Atom("baro_rate", Gt, 200.)),
            ),
        ),
        (
            "phase-approach-speed-envelope",
            past(8, when(is_phase(TerminalApproach), Atom("gs", Lt, 220.))),
        ),
    ]
}
#[derive(Debug, PartialEq)]
enum RuleGate {
    Always,
    Conditional,
    Phases(Vec<FlightPhase>),
}
use RuleGate::*;
fn required_phases(f: &Formula) -> Option<Vec<FlightPhase>> {
    match f {
        Atom("flight_phase_id", Eq, k) => Some(
            FlightPhase::RIBBON
                .into_iter()
                .filter(|p| (p.id() - k).abs() < 1e-6)
                .collect(),
        ),
        Historically(_, x) => required_phases(x),
        And(xs) => xs.iter().filter_map(required_phases).reduce(|mut a, b| {
            a.retain(|p| b.contains(p));
            a
        }),
        Or(xs) => {
            let mut ps = vec![];
            for x in xs {
                ps.extend(required_phases(x)?);
            }
            ps.sort();
            ps.dedup();
            Some(ps)
        }
        _ => None,
    }
}
fn rule_gate_of(f: &Formula) -> RuleGate {
    match f {
        Historically(_, x) => rule_gate_of(x),
        Implies(a, _) => required_phases(a).map_or(Conditional, Phases),
        And(xs) => {
            let mut ps = vec![];
            let mut conditional = false;
            for x in xs {
                match rule_gate_of(x) {
                    Always => return Always,
                    Conditional => conditional = true,
                    Phases(v) => ps.extend(v),
                }
            }
            if conditional {
                Conditional
            } else if xs.is_empty() {
                Always
            } else {
                ps.sort();
                ps.dedup();
                Phases(ps)
            }
        }
        _ => Always,
    }
}
struct PhasePolicySet {
    ids: Vec<Name>,
    always_on_standing: usize,
}
fn policies(p: FlightPhase, rules: &Rules, enabled: bool) -> PhasePolicySet {
    let mut ids = Vec::new();
    if enabled {
        ids.extend(sessions(p).into_iter().map(|r| r.0));
    }
    let mut always_on_standing = 0;
    for (id, f) in rules {
        match rule_gate_of(f) {
            Phases(v) => {
                if v.contains(&p) {
                    ids.push(*id)
                }
            }
            _ => always_on_standing += 1,
        }
    }
    PhasePolicySet {
        ids,
        always_on_standing,
    }
}
#[derive(Debug, PartialEq, Clone, Copy)]
enum RuleEval {
    Paused,
    WarmingUp,
    Satisfied(f64),
    Violated(f64),
}
use RuleEval::*;
#[derive(Debug, PartialEq, Clone, Copy)]
enum RuleActivity {
    Live,
    Armed,
    Dormant,
}
use RuleActivity::*;
fn rule_activity(
    f: &Formula,
    v: RuleEval,
    p: FlightPhase,
    h: &History,
    t: Timestamp,
) -> RuleActivity {
    if matches!(v, Violated(_)) {
        return Live;
    }
    if matches!(rule_gate_of(f),Phases(ps) if p!=Unknown && !ps.contains(&p)) {
        return Dormant;
    }
    fn inactive(f: &Formula, h: &History, t: Timestamp) -> Option<bool> {
        match f {
            Historically(_, x) => inactive(x, h, t),
            Implies(a, _) => Some(eval_at(a, h, t, t).is_some_and(|r| r < 0.)),
            And(xs) => xs
                .iter()
                .filter_map(|x| inactive(x, h, t))
                .reduce(|a, b| a && b),
            _ => None,
        }
    }
    if matches!(v, Satisfied(_)) && inactive(f, h, t) == Some(true) {
        Armed
    } else {
        Live
    }
}
#[test]
fn gates() {
    let rules = standing();
    assert_eq!(
        FlightPhase::RIBBON.map(|p| policies(p, &rules, true).ids.len()),
        [1, 3, 1, 1, 1, 3]
    );
    assert_eq!(policies(DepartureClimb, &rules, false).ids.len(), 1);
    assert_eq!(policies(Cruise, &rules, true).always_on_standing, 2);
    let m = Machine::default().feed(frame(0, 30000., 0., 420.), 0);
    let (p, c) = m.view();
    let states: Vec<_> = rules
        .iter()
        .map(|(_, f)| rule_activity(f, Satisfied(1.), p, &c.history, sec(0)))
        .collect();
    assert_eq!(states, [Live, Armed, Dormant, Dormant]);
    assert_eq!(
        rule_activity(&rules[2].1, Violated(-1.), p, &c.history, sec(0)),
        Live
    );
    assert_eq!(
        rule_gate_of(&when(
            Or(vec![is_phase(DepartureClimb), Atom("emergency", Gt, 0.5)]),
            is_phase(Cruise)
        )),
        Conditional
    );
}

#[derive(Debug, Clone)]
struct PolicyHandoff {
    from: FlightPhase,
    to: FlightPhase,
    kind: TransitionKind,
    retired: Vec<Name>,
    activated: Vec<Name>,
    always_on_standing: usize,
}
fn compute_policy_handoff(from: FlightPhase, to: FlightPhase, rules: &Rules) -> PolicyHandoff {
    let old = policies(from, rules, true);
    let new = policies(to, rules, true);
    let diff =
        |a: &Vec<Name>, b: &Vec<Name>| a.iter().copied().filter(|id| !b.contains(id)).collect();
    PolicyHandoff {
        from,
        to,
        kind: classify_transition(from, to),
        retired: diff(&old.ids, &new.ids),
        activated: diff(&new.ids, &old.ids),
        always_on_standing: new.always_on_standing,
    }
}
struct StepReport {
    phase: FlightPhase,
    pending: Option<FlightPhase>,
    handoff: Option<PolicyHandoff>,
    checks: BTreeMap<Name, (RuleEval, RuleActivity)>,
}
fn assess(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> RuleEval {
    match eval_at(f, h, t, epoch) {
        None => WarmingUp,
        Some(r) if r < 0. => Violated(r),
        Some(r) => Satisfied(r),
    }
}
#[derive(Default)]
struct PolicyEngine {
    machine: Machine,
}
impl PolicyEngine {
    fn step(&mut self, f: SampleFrame) -> StepReport {
        let t = f.t;
        self.machine = std::mem::take(&mut self.machine).feed(f, 3);
        let (phase, c) = self.machine.view();
        let mut checks = BTreeMap::new();
        for (id, rule) in sessions(phase) {
            let value = if c.pending.is_some() {
                Paused
            } else {
                assess(&rule, &c.history, t, c.entered.unwrap())
            };
            checks.insert(id, (value, Live));
        }
        for (id, rule) in standing() {
            let value = assess(&rule, &c.history, t, c.start.unwrap());
            checks.insert(
                id,
                (value, rule_activity(&rule, value, phase, &c.history, t)),
            );
        }
        StepReport {
            phase,
            pending: c.pending,
            handoff: c.handoff.clone(),
            checks,
        }
    }
}
fn main() {
    let mut engine = PolicyEngine::default();
    for (t, a, r, g) in [
        (0, 0., 0., 20.),
        (6, 0., 0., 25.),
        (10, 120., 1200., 135.),
        (11, 220., 1400., 150.),
        (13, 500., 1500., 170.),
        (21, 4000., 1200., 210.),
        (22, 4500., 1200., 265.),
        (23, 10200., 1000., 270.),
        (26, 12000., 1000., 300.),
        (30, 30000., 0., 420.),
        (33, 30000., 0., 420.),
        (40, 20000., -1200., 350.),
        (43, 17000., -1200., 310.),
        (50, 8000., -700., 200.),
        (53, 6000., -700., 190.),
        (60, 1100., 600., 150.),
        (63, 1400., 1000., 165.),
        (70, 1800., -700., 150.),
        (73, 1200., -700., 140.),
        (80, 0., 0., 20.),
        (83, 0., 0., 15.),
    ] {
        let report = engine.step(frame(t, a, r, g));
        println!("{t:>3}s {:?} pending {:?}", report.phase, report.pending);
        if let Some(d) = report.handoff {
            println!(
                "SEAMLESS HANDOFF {:?} -> {:?} {:?} -{:?} +{:?} ({} standing)",
                d.from, d.to, d.kind, d.retired, d.activated, d.always_on_standing
            );
        }
        for (id, (v, activity)) in report.checks {
            println!("  {id} {v:?} {activity:?}");
        }
    }
}
#[test]
fn shared_rule_survives() {
    let mut rules = standing();
    rules.push((
        "shared",
        when(
            Or(vec![is_phase(DepartureClimb), is_phase(TerminalApproach)]),
            Atom("gs", Lt, 230.),
        ),
    ));
    assert!(
        policies(DepartureClimb, &rules, true)
            .ids
            .contains(&"shared")
    );
    let d = compute_policy_handoff(DepartureClimb, TerminalApproach, &rules);
    assert_eq!(
        d.retired,
        [
            "phase-dep-climb-rate",
            "phase-dep-speed-cap",
            "phase-climb-positive-rate"
        ]
    );
    assert_eq!(
        d.activated,
        [
            "phase-terminal-speed-cap",
            "phase-terminal-descent-rate",
            "phase-approach-speed-envelope"
        ]
    );
}
#[test]
fn departure_and_speed() {
    let mut e = PolicyEngine::default();
    e.step(frame(0, 0., 0., 20.));
    assert_eq!(
        e.step(frame(6, 0., 0., 25.)).checks["phase-taxi-speed"].0,
        Satisfied(20.)
    );
    for f in [frame(10, 120., 1200., 135.), frame(11, 220., 1400., 150.)] {
        assert_eq!(e.step(f).checks["phase-taxi-speed"].0, Paused);
    }
    let r = e.step(frame(13, 500., 1500., 170.));
    assert_eq!(r.checks["phase-dep-speed-cap"].0, WarmingUp);
    assert_eq!(
        r.checks["phase-climb-positive-rate"],
        (Satisfied(1300.), Live)
    );
    let r = e.step(frame(21, 4000., 1200., 210.));
    assert_eq!(r.checks["phase-dep-speed-cap"].0, Satisfied(40.));
    assert_eq!(r.checks["phase-dep-climb-rate"].0, Satisfied(1000.));
    let r = e.step(frame(22, 4500., 1200., 265.));
    for id in ["terminal-speed-cap", "phase-dep-speed-cap"] {
        assert_eq!(r.checks[id], (Violated(-15.), Live));
    }
}
#[test]
fn approach_and_jump() {
    let mut e = PolicyEngine::default();
    e.step(frame(0, 1500., -700., 235.));
    let r = e.step(frame(8, 1200., -700., 235.));
    assert_eq!(r.checks["phase-terminal-speed-cap"].0, Satisfied(15.));
    assert_eq!(r.checks["phase-approach-speed-envelope"].0, Violated(-15.));
    e.step(frame(9, 1100., 600., 150.));
    let r = e.step(frame(12, 1400., 1000., 165.));
    assert_eq!(r.handoff.unwrap().kind, GoAround);
    assert_eq!(r.checks["phase-dep-climb-rate"].0, WarmingUp);
    let mut e = PolicyEngine::default();
    e.step(frame(0, 0., 0., 15.));
    e.step(frame(5, 32000., 0., 440.));
    let d = e.step(frame(8, 32000., 0., 440.)).handoff.unwrap();
    assert_eq!(d.kind, AnomalousJump);
    assert_eq!(d.retired, ["phase-taxi-speed"]);
    assert_eq!(d.activated, ["phase-cruise-level-hold"]);
}
```

</details>
