# Typestate 02 — Require proof for each legal transition

← [01 · Keep and query separate histories](01-signals.md) · [Chapters](README.md) · [03 · Confirm a change on a timer](03-hysteresis.md) →

**What you'll have at the end** — Move an owned monitor across a legal edge only after a decision.

**Before you start** — Continue from [01 · Keep and query separate histories](01-signals.md).

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Keep the input code. Add the phase machine and its public operations.

## 1. Classify at the deadline

Define the six phases, Unknown and the four transition kinds using the [flight reference](reference.md). Give the phases numeric IDs and an `id` method. Implement `phase_guard` as a formula per phase. Use `eval_at` at the decision time. Prefer a positive margin. Keep the first zero as a fallback in the reference order. Missing evidence for one candidate does not disqualify a different candidate whose own inputs are fresh.

```rust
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
fn phase_guard(p: FlightPhase) -> Formula { todo!() }
fn classify_phase(h: &History, t: Timestamp) -> FlightPhase { todo!() }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TransitionKind {
    Nominal,
    GoAround,
    StepClimb,
    AnomalousJump,
}
use TransitionKind::*;
fn classify_transition(a: FlightPhase, b: FlightPhase) -> TransitionKind { todo!() }
```

Run `boundaries_and_edges` below. The 30 directed pairs split into 16 legal edges and 14 unexpected jumps.

## 2. Store the visit independently of telemetry

```rust
#[derive(Default)]
struct Core {
    waiting: bool,
    history: History,
    start: Option<Timestamp>,
    entered: Option<Timestamp>,
    previous: Option<FlightPhase>,
    pending: Option<FlightPhase>,
    transitions: Vec<(Timestamp, FlightPhase, FlightPhase, TransitionKind, f64)>,
}
impl Core {
    fn now(&self) -> Timestamp { todo!() }
    fn candidate(&mut self) -> FlightPhase { todo!() }
    fn enter(&mut self, from: FlightPhase, to: FlightPhase, rho: f64) { todo!() }
    fn stamp(&mut self, p: FlightPhase) { todo!() }
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> { todo!() }
}
```

1. Read `now` from `history.closed`. The dispatcher must close time before calling these methods. Set `start` on the first decision. Clear pending on each decision and mark `waiting` when no phase can be classified.
2. For now, `evidence` evaluates the target guard just at the deadline. On entry reset `entered`. Log a transition and update `previous` only when leaving a known phase.
3. Stamp `flight_phase_id` and `flight_phase_prev_id` as two derived signals at the decision time, using −1 for no previous phase. Write them directly into the internal queues after closing time. External senders cannot publish these keys.

## 3. Type one edge before generating the others

Define the sealed state trait, the edge trait and the owning proof inside a private module.

```rust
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
}
```

- Implement a Surface marker and a DepartureClimb marker. Each maps to its `FlightPhase` ID. Implement `CanTransitionTo<DepartureClimb>` for Surface with kind Nominal.
- Write `Monitor::check_guard<N>` with the bound `S: CanTransitionTo<N>`. Return `ControlFlow::Break(self)` if proof is absent. On success return `Continue` with the source monitor inside the proof. Consume that proof in `transition` and call `core.enter` before wrapping the new state.
- Try requesting a cruise proof on Surface. The missing trait implementation should fail compilation. Remove that experiment before continuing.

## 4. Dispatch the graph

Use `FlightMonitor` to hold either an awaiting core or one typed monitor. Generate marker types, accessors and acquisition with `phases!`. Replace the two hand-written markers when you do. Generate legal trait implementations and dispatch arms from one `edges!` list. Route unexpected pairs through a separate jump method that still requires sustained evidence. Give approach its own `go_around` method.

On `step`, classify once. A first known phase is acquired immediately. Keep the last phase for Unknown. For a different known candidate, try the typed move and set pending if the phase did not change. Stamp after the decision. Expose `core_mut` inside the parent module for the input adapter.


## 5. Connect observation and evaluation

Alias `FlightMonitor` as `Machine`. Delegate `advance_closed` to its consuming `step` and `view` to the phase and core accessors. Implement these operations on `Machine`.

```rust
impl Machine {
    fn observe(&mut self, source: Source, s: Sample) -> Result<(), InputError> { todo!() }
    fn evaluate(&mut self, t: Timestamp, hold: u64) -> Result<(), InputError> { todo!() }
}
```

`observe` only calls `accept`. In `evaluate`, close the deadline **before** taking ownership with `std::mem::take`. Advance and put the result back. The test below supplies vertical rate at 5 before altitude at 4. Both are visible at 5, with the held GPS reading from 0.

## Check your work

Add the tests below at file scope. Keep one copy of each test. Run these commands from the workspace root.

```rust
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
```

```sh
cargo test -p x_stl_phases --bin typestate
```

The phase stays Surface until evaluation at 5, when it changes exactly once. Repeating that decision returns Late.

<details><summary>Hint · What to check first</summary>

Call `close` before `mem::take` so an invalid decision cannot replace the monitor with its default.

</details>

<details><summary>Solution · Require proof for each legal transition</summary>

Append this code. Chapter 03 will replace the last `impl Core` containing just `evidence`. The block includes this chapter’s tests and replaces its partial snippets.

```rust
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
    fn evidence(&self, target: FlightPhase, _hold: u64) -> Option<f64> {
        let t = self.now();
        eval_at(&phase_guard(target), &self.history, t, t)
    }
}
```

</details>

---

← [01 · Keep and query separate histories](01-signals.md) · [Chapters](README.md) · [03 · Confirm a change on a timer](03-hysteresis.md) →
