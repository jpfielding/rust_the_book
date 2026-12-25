# Typestate — Complete program

← [05 · Replay a complete flight](05-flight.md) · [Chapters](README.md) · [Further exercises](further.md)

Run your practice binary from the workspace root.

```sh
cargo test -p x_stl_phases --bin typestate
cargo run -p x_stl_phases --bin typestate
```

## Check the handoffs

Both aircraft tracks must produce these same eight transitions. Compare the times with the most recent observation on each channel.

```text
13s  HANDOFF Surface -> DepartureClimb Nominal
26s  HANDOFF DepartureClimb -> EnrouteClimb Nominal
33s  HANDOFF EnrouteClimb -> Cruise Nominal
40s  HANDOFF Cruise -> EnrouteDescent Nominal
47s  HANDOFF EnrouteDescent -> TerminalApproach Nominal
53s  HANDOFF TerminalApproach -> DepartureClimb GoAround
59s  HANDOFF DepartureClimb -> TerminalApproach Nominal
65s  HANDOFF TerminalApproach -> Surface Nominal
```

<details><summary>Solution · Complete monitor, replay and tests</summary>

```rust
// 00 — One aircraft, three producers
use std::collections::{BTreeMap, VecDeque};
type Name = &'static str;
type Timestamp = u64;

#[derive(Debug, Clone, Copy)]
enum Source {
    Altimeter,
    Variometer,
    Gps,
}
use Source::*;
impl Source {
    fn channel(self) -> Name {
        match self {
            Altimeter => "alt_baro",
            Variometer => "baro_rate",
            Gps => "gs",
        }
    }
}
#[derive(Debug, Clone, Copy)]
struct Sample {
    at: Timestamp,
    value: f64,
}
#[derive(Debug, Clone, Copy)]
enum Message {
    Observe(Source, Sample),
    Evaluate(Timestamp),
}
use Message::*;
fn reading(source: Source, at: Timestamp, value: f64) -> Message {
    Observe(source, Sample { at, value })
}
#[test]
fn source_binding() {
    assert_eq!(Altimeter.channel(), "alt_baro");
    assert_eq!(Variometer.channel(), "baro_rate");
    assert_eq!(Gps.channel(), "gs");
}

// 01 — Independent histories and discrete-time STL
const LOOKBACK: u64 = 10;
const LIMIT: usize = LOOKBACK as usize + 2;
#[derive(Debug, PartialEq, Eq)]
enum InputError {
    Late,
    OutOfOrder,
    Full,
    NonFinite,
}
#[derive(Default)]
struct History {
    signals: BTreeMap<Name, VecDeque<Sample>>,
    closed: Option<Timestamp>,
}
#[derive(Debug, PartialEq)]
enum Reading {
    Missing,
    Stale,
    Fresh(f64),
}
impl History {
    fn accept(&mut self, source: Source, s: Sample) -> Result<(), InputError> {
        if !s.value.is_finite() {
            return Err(InputError::NonFinite);
        }
        if self.closed.is_some_and(|t| s.at <= t) {
            return Err(InputError::Late);
        }
        let q = self.signals.entry(source.channel()).or_default();
        if q.back().is_some_and(|prev| s.at <= prev.at) {
            return Err(InputError::OutOfOrder);
        }
        if q.len() >= LIMIT {
            return Err(InputError::Full);
        }
        q.push_back(s);
        Ok(())
    }
    fn close(&mut self, t: Timestamp) -> Result<(), InputError> {
        if self.closed.is_some_and(|last| t <= last) {
            return Err(InputError::Late);
        }
        let lo = t.saturating_sub(LOOKBACK);
        for q in self.signals.values_mut() {
            while q.get(1).is_some_and(|next| next.at <= lo) {
                q.pop_front();
            }
        }
        self.closed = Some(t);
        Ok(())
    }
    fn at(&self, key: Name, t: Timestamp) -> Reading {
        let Some(s) = self
            .signals
            .get(key)
            .and_then(|q| q.iter().rev().find(|s| s.at <= t))
        else {
            return Reading::Missing;
        };
        let max_age = match key {
            "gs" => 10,
            "alt_baro" | "baro_rate" => 8,
            _ => return Reading::Fresh(s.value),
        };
        if t - s.at > max_age {
            Reading::Stale
        } else {
            Reading::Fresh(s.value)
        }
    }
    fn get(&self, t: Timestamp, key: Name) -> Option<f64> {
        match self.at(key, t) {
            Reading::Fresh(v) => Some(v),
            _ => None,
        }
    }
}
#[test]
fn separate_rings() -> Result<(), InputError> {
    let mut h = History::default();
    h.accept(Gps, Sample { at: 4, value: 30. })?;
    h.accept(Altimeter, Sample { at: 2, value: 0. })?;
    assert_eq!(h.at("gs", 3), Reading::Missing);
    assert_eq!(h.at("alt_baro", 10), Reading::Fresh(0.));
    assert_eq!(h.at("alt_baro", 11), Reading::Stale);
    h.close(3)?;
    assert_eq!(
        h.accept(Variometer, Sample { at: 3, value: 1. }),
        Err(InputError::Late)
    );
    assert_eq!(
        h.accept(Gps, Sample { at: 4, value: 50. }),
        Err(InputError::OutOfOrder)
    );
    assert_eq!(h.close(3), Err(InputError::Late));
    Ok(())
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
    Historically(u64, Box<Formula>),
    #[cfg_attr(not(test), allow(dead_code))]
    Once(u64, Box<Formula>),
}
use Formula::*;
fn past(seconds: u64, f: Formula) -> Formula {
    Historically(seconds, Box::new(f))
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
            let lo = t.checked_sub(*w)?;
            if lo < epoch {
                return None;
            }
            let mut v = if matches!(f, Historically(..)) {
                inf
            } else {
                -inf
            };
            for instant in lo..=t {
                let r = eval_at(x, h, instant, epoch)?;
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
fn held_boundary() -> Result<(), InputError> {
    let mut h = History::default();
    for (at, value) in [(0, 50.), (2, 25.)] {
        h.accept(Gps, Sample { at, value })?;
    }
    let slow = Atom("gs", Lt, 45.);
    let rule = past(3, slow.clone());
    assert_eq!(eval_at(&rule, &h, 4, 0), Some(-5.));
    assert_eq!(eval_at(&rule, &h, 4, 2), None);
    assert_eq!(eval_at(&rule, &h, 5, 2), Some(20.));
    assert_eq!(eval_at(&Once(3, Box::new(slow)), &h, 4, 0), Some(20.));
    assert_eq!(
        eval_at(&Not(Box::new(Atom("missing", Eq, 1.))), &h, 4, 0),
        None
    );
    h.accept(Gps, Sample { at: 14, value: 20. })?;
    assert_eq!(eval_at(&rule, &h, 14, 0), None);
    Ok(())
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
    waiting: bool,
    history: History,
    start: Option<Timestamp>,
    entered: Option<Timestamp>,
    previous: Option<FlightPhase>,
    pending: Option<FlightPhase>,
    transitions: Vec<(Timestamp, FlightPhase, FlightPhase, TransitionKind, f64)>,
}
impl Core {
    fn candidate(&mut self) -> FlightPhase {
        let t = self.now();
        self.start.get_or_insert(t);
        self.pending = None;
        self.waiting = false;
        self.handoff = None;
        let target = classify_phase(&self.history, t);
        self.waiting = target == Unknown;
        target
    }
    fn now(&self) -> Timestamp {
        self.history.closed.expect("evaluate closes time first")
    }
    fn enter(&mut self, from: FlightPhase, to: FlightPhase, rho: f64) {
        let t = self.now();
        self.entered = Some(t);
        if from != Unknown {
            self.handoff = Some(compute_policy_handoff(from, to, &standing()));
            self.previous = Some(from);
            self.transitions
                .push((t, from, to, classify_transition(from, to), rho));
        }
    }
    fn stamp(&mut self, p: FlightPhase) {
        let at = self.now();
        for (name, value) in [
            ("flight_phase_id", p.id()),
            (
                "flight_phase_prev_id",
                self.previous.unwrap_or(Unknown).id(),
            ),
        ] {
            self.history
                .signals
                .entry(name)
                .or_default()
                .push_back(Sample { at, value });
        }
    }
}
#[test]
fn boundaries_and_edges() {
    for (alt, r, gs, p) in [
        (10000., 250., 200., Cruise),
        (10000., 251., 200., EnrouteClimb),
        (50., 0., 40., TerminalApproach),
    ] {
        let mut h = History::default();
        for (source, value) in [(Gps, gs), (Altimeter, alt), (Variometer, r)] {
            h.accept(source, Sample { at: 0, value }).unwrap();
        }
        assert_eq!(classify_phase(&h, 0), p);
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
                pub(super) fn core_mut(&mut self) -> &mut Core {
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
        pub(super) fn step(mut self, hold: u64) -> Self {
            let target = self.core_mut().candidate();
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
    fn advance_closed(self, hold: u64) -> Self {
        self.step(hold)
    }
    fn view(&self) -> (FlightPhase, &Core) {
        (self.phase(), self.core())
    }
}
impl Machine {
    fn observe(&mut self, source: Source, s: Sample) -> Result<(), InputError> {
        self.core_mut().history.accept(source, s)
    }
    fn evaluate(&mut self, t: Timestamp, hold: u64) -> Result<(), InputError> {
        // Validate before moving a typed monitor out of the caller.
        self.core_mut().history.close(t)?;
        let current = std::mem::take(self);
        *self = current.advance_closed(hold);
        Ok(())
    }
}
#[test]
fn instant() -> Result<(), InputError> {
    let mut m = Machine::default();
    m.observe(Gps, Sample { at: 0, value: 15. })?;
    m.observe(Altimeter, Sample { at: 0, value: 0. })?;
    m.evaluate(0, 0)?;
    assert_eq!(m.view().0, Surface);
    m.observe(Variometer, Sample { at: 5, value: 900. })?;
    m.observe(Altimeter, Sample { at: 4, value: 120. })?;
    assert_eq!(m.view().0, Surface);
    m.evaluate(5, 0)?;
    let (p, c) = m.view();
    assert_eq!(p, DepartureClimb);
    assert_eq!(c.transitions.len(), 1);
    assert_eq!(c.history.get(5, "flight_phase_prev_id"), Some(0.));
    assert_eq!(c.history.get(5, "flight_phase_id"), Some(1.));
    assert_eq!(m.evaluate(5, 0), Err(InputError::Late));
    assert_eq!(m.view().0, DepartureClimb);
    Ok(())
}

impl Core {
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> {
        let t = self.now();
        let guard = phase_guard(target);
        let Some(epoch) = self.entered else {
            return eval_at(&guard, &self.history, t, t);
        };
        eval_at(&past(hold, guard), &self.history, t, epoch).filter(|r| *r >= 0.)
    }
}
#[test]
fn timer_confirms_departure() -> Result<(), InputError> {
    let mut m = Machine::default();
    for msg in [
        reading(Gps, 0, 20.),
        reading(Altimeter, 0, 0.),
        Evaluate(0),
        reading(Variometer, 1, 700.),
        reading(Altimeter, 1, 100.),
        Evaluate(1),
        reading(Variometer, 2, 0.),
        reading(Altimeter, 2, 0.),
        Evaluate(2),
        reading(Gps, 5, 135.),
        reading(Altimeter, 4, 120.),
        reading(Variometer, 5, 1200.),
        Evaluate(5),
        Evaluate(7),
        Evaluate(8),
        Evaluate(19),
    ] {
        match msg {
            Observe(src, s) => m.observe(src, s)?,
            Evaluate(t) => {
                m.evaluate(t, 3)?;
                let (p, c) = m.view();
                assert_eq!(p, if t < 8 { Surface } else { DepartureClimb });
                assert_eq!(c.pending.is_some(), matches!(t, 1 | 5 | 7));
                assert_eq!(c.waiting, t == 19);
            }
        }
    }
    assert_eq!(m.view().1.transitions.len(), 1);
    Ok(())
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
    Unavailable,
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
    let mut m = Machine::default();
    for (src, value) in [(Altimeter, 30000.), (Variometer, 0.), (Gps, 420.)] {
        m.observe(src, Sample { at: 0, value }).unwrap();
    }
    m.evaluate(0, 0).unwrap();
    let (p, c) = m.view();
    let states: Vec<_> = rules
        .iter()
        .map(|(_, f)| rule_activity(f, Satisfied(1.), p, &c.history, 0))
        .collect();
    assert_eq!(states, [Live, Armed, Dormant, Dormant]);
    assert_eq!(
        rule_activity(&rules[2].1, Violated(-1.), p, &c.history, 0),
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
    waiting: bool,
    phase: FlightPhase,
    pending: Option<FlightPhase>,
    handoff: Option<PolicyHandoff>,
    checks: BTreeMap<Name, (RuleEval, RuleActivity)>,
}
fn assess(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> RuleEval {
    match eval_at(f, h, t, epoch) {
        None if matches!(f, Historically(w,_)|Once(w,_) if t.saturating_sub(epoch)<*w) => WarmingUp,
        None => Unavailable,
        Some(r) if r < 0. => Violated(r),
        Some(r) => Satisfied(r),
    }
}
#[derive(Default)]
struct PolicyEngine {
    machine: Machine,
}
impl PolicyEngine {
    fn evaluate(&mut self, t: Timestamp) -> Result<StepReport, InputError> {
        self.machine.evaluate(t, 3)?;
        let (phase, c) = self.machine.view();
        let mut checks = BTreeMap::new();
        for (id, rule) in sessions(phase) {
            let value = if c.waiting || c.pending.is_some() {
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
        Ok(StepReport {
            waiting: c.waiting,
            phase,
            pending: c.pending,
            handoff: c.handoff.clone(),
            checks,
        })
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
fn flight() -> Vec<Message> {
    vec![
        reading(Gps, 0, 20.),
        reading(Altimeter, 0, 0.),
        reading(Variometer, 0, 0.),
        Evaluate(0),
        reading(Gps, 6, 25.),
        reading(Altimeter, 5, 0.),
        reading(Variometer, 6, 0.),
        Evaluate(6),
        reading(Variometer, 10, 1200.),
        reading(Altimeter, 10, 120.),
        reading(Gps, 10, 135.),
        Evaluate(10),
        reading(Gps, 11, 150.),
        Evaluate(11),
        Evaluate(13),
        reading(Altimeter, 18, 4000.),
        reading(Variometer, 17, 1200.),
        reading(Gps, 20, 210.),
        Evaluate(21),
        reading(Gps, 22, 265.),
        Evaluate(22),
        reading(Altimeter, 23, 10200.),
        reading(Variometer, 23, 1000.),
        Evaluate(23),
        Evaluate(26),
        reading(Gps, 29, 420.),
        reading(Altimeter, 30, 30000.),
        reading(Variometer, 30, 0.),
        Evaluate(30),
        Evaluate(33),
        reading(Altimeter, 37, 25000.),
        reading(Variometer, 37, -1200.),
        reading(Gps, 36, 350.),
        Evaluate(40),
        reading(Altimeter, 44, 8000.),
        reading(Gps, 44, 200.),
        reading(Variometer, 43, -700.),
        Evaluate(47),
        reading(Variometer, 50, 600.),
        reading(Altimeter, 49, 1100.),
        reading(Gps, 50, 150.),
        Evaluate(53),
        reading(Variometer, 56, -700.),
        reading(Altimeter, 57, 1200.),
        reading(Gps, 56, 140.),
        Evaluate(59),
        reading(Altimeter, 62, 0.),
        reading(Gps, 62, 20.),
        Evaluate(65),
    ]
}
fn main() -> Result<(), InputError> {
    let mut engine = PolicyEngine::default();
    for msg in flight() {
        if let Evaluate(t) = msg {
            let report = engine.evaluate(t)?;
            println!(
                "{t:>3}s {:?} pending {:?} waiting {}",
                report.phase, report.pending, report.waiting
            );
            if let Some(d) = report.handoff {
                println!(
                    "HANDOFF {:?} -> {:?} {:?} -{:?} +{:?} ({} standing)",
                    d.from, d.to, d.kind, d.retired, d.activated, d.always_on_standing
                );
            }
            for (id, (v, activity)) in report.checks {
                println!("  {id} {v:?} {activity:?}");
            }
        } else if let Observe(src, s) = msg {
            engine.machine.observe(src, s)?;
        }
    }
    Ok(())
}
#[test]
fn complete_flight() -> Result<(), InputError> {
    let mut engine = PolicyEngine::default();
    let mut changes = vec![];
    for msg in flight() {
        match msg {
            Observe(src, s) => engine.machine.observe(src, s)?,
            Evaluate(t) => {
                let r = engine.evaluate(t)?;
                if let Some(d) = r.handoff {
                    changes.push((t, d.to, d.kind));
                }
                match t {
                    6 => assert_eq!(r.checks["phase-taxi-speed"].0, Satisfied(20.)),
                    10 | 11 => assert_eq!(r.checks["phase-taxi-speed"].0, Paused),
                    13 => assert_eq!(r.checks["phase-dep-speed-cap"].0, WarmingUp),
                    21 => assert_eq!(r.checks["phase-dep-speed-cap"].0, Satisfied(40.)),
                    22 => assert_eq!(r.checks["phase-dep-speed-cap"].0, Violated(-15.)),
                    _ => {}
                }
            }
        }
    }
    assert_eq!(
        changes,
        [
            (13, DepartureClimb, Nominal),
            (26, EnrouteClimb, Nominal),
            (33, Cruise, Nominal),
            (40, EnrouteDescent, Nominal),
            (47, TerminalApproach, Nominal),
            (53, DepartureClimb, GoAround),
            (59, TerminalApproach, Nominal),
            (65, Surface, Nominal)
        ]
    );
    Ok(())
}
#[test]
fn stale_gap_and_unexpected_jump() -> Result<(), InputError> {
    let mut e = PolicyEngine::default();
    for (src, value) in [(Gps, 20.), (Altimeter, 0.)] {
        e.machine.observe(src, Sample { at: 0, value })?;
    }
    e.evaluate(0)?;
    let stale = e.evaluate(12)?;
    assert!(stale.waiting);
    assert_eq!(stale.checks["vertical-rate-envelope"].0, Unavailable);
    e.machine.observe(
        Altimeter,
        Sample {
            at: 13,
            value: 32000.,
        },
    )?;
    e.machine
        .observe(Variometer, Sample { at: 13, value: 0. })?;
    assert_eq!(e.evaluate(15)?.phase, Surface);
    let r = e.evaluate(16)?;
    assert_eq!(r.handoff.unwrap().kind, AnomalousJump);
    assert_eq!(r.phase, Cruise);
    Ok(())
}
```

</details>
