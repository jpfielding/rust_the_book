# Typestate 02 — Encode legal edges with types

← [01 · Read a signal between samples](01-signals.md) · [Chapters](README.md) · [03 · Wait for sustained evidence](03-hysteresis.md) →

**What you'll have at the end** — A typed monitor that consumes its source state when it changes phase.

**Before you start** — Continue from [01 · Read a signal between samples](01-signals.md).

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Keep the evaluator. Add the flight model and state machine. Run commands from the workspace root.

## 1. Choose a candidate

Define `FlightPhase` with `Unknown = -1` and the six IDs in the [flight reference](reference.md). Implement `phase_guard` using the formulas from chapter 01. In `classify_phase`, remember the first zero margin while looking for a positive one. Test 10,000 feet at exactly 250 feet per minute before adding state.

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
```

```rust
fn phase_guard(p: FlightPhase) -> Formula { todo!() }
fn classify_phase(h: &History, t: Timestamp) -> FlightPhase { todo!() }
```

Start with Surface. Express the two comparisons as `And(vec![Atom("alt_baro", Lt, 50.), Atom("gs", Lt, 45.)])`. Build the other five before testing the boundary. At 10,000 feet and +250 feet per minute, Cruise wins the tie.

## 2. Classify edges and store one visit

Implement `classify_transition` over phase pairs. Count 30 distinct directed pairs. Then add `Core` holding history, first and entry timestamps, previous and pending phases, and a transition log. Write `ingest` to push the new frame and return a candidate. For now `evidence` evaluates just the current guard. In `enter`, record a change only when leaving a known phase. In `stamp`, write both IDs onto the newest frame.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TransitionKind {
    Nominal,
    GoAround,
    StepClimb,
    AnomalousJump,
}
use TransitionKind::*;
fn classify_transition(a: FlightPhase, b: FlightPhase) -> TransitionKind { todo!() }

#[derive(Default)]
struct Core {
    history: History,
    start: Option<Timestamp>,
    entered: Option<Timestamp>,
    previous: Option<FlightPhase>,
    pending: Option<FlightPhase>,
    transitions: Vec<(Timestamp, FlightPhase, FlightPhase, TransitionKind, f64)>,
}
impl Core {
    fn ingest(&mut self, f: SampleFrame, hold: u64) -> FlightPhase { todo!() }
    fn enter(&mut self, from: FlightPhase, to: FlightPhase, rho: f64) { todo!() }
    fn stamp(&mut self, p: FlightPhase) { todo!() }
    fn evidence(&self, target: FlightPhase, hold: u64) -> Option<f64> { todo!() }
}
```

Keep at least `10.max(hold)` seconds of history for the upcoming rules. A missing altitude in the incoming frame gives an Unknown candidate. Keep the confirmed visit until you can classify another frame.

## 3. Make one move legal

In a private `typed` module, define the sealed `PhaseState` trait and a marker per phase. Make `Monitor<S>` own a `Core` and `PhantomData<S>`. Implement `CanTransitionTo<DepartureClimb>` for `Surface`. Make `check_guard` consume the monitor. Return it on failure, or put it inside a private `GuardProof` on success. Let `transition` consume that proof. Try requesting a cruise proof from Surface, then remove the deliberately invalid call.

```rust
mod typed {
    use super::*;
    use std::marker::PhantomData;
    use std::ops::ControlFlow::{self, Break, Continue};

    mod sealed { pub trait Sealed {} }
    pub(super) trait PhaseState: sealed::Sealed { const ID: FlightPhase; }
    pub(super) trait CanTransitionTo<N: PhaseState>: PhaseState {
        const KIND: TransitionKind;
    }
    pub(super) struct Monitor<S: PhaseState> {
        core: Core,
        state: PhantomData<S>,
    }
    pub(super) struct GuardProof<S: PhaseState, N: PhaseState> {
        source: Monitor<S>,
        rho: f64,
        target: PhantomData<N>,
    }
    // Add markers, implementations and the dispatcher here.
}
```

**Check one edge first.** Inside `typed`, declare `struct Surface;` and `struct DepartureClimb;`. Implement `sealed::Sealed` and `PhaseState` for each. Use `FlightPhase::Surface` to distinguish the enum value from the marker. The edge implementation supplies `const KIND: TransitionKind = Nominal;`. When this pair compiles, replace the handwritten markers and edge with the macro-generated versions to avoid duplicate declarations.

## 4. Dispatch the complete graph

Wrap the six typed monitors and an awaiting state in `FlightMonitor`. Use the `phases!` macro to generate common accessors and `edges!` to generate the 16 legal moves. Route sustained unexpected jumps separately. The first known frame acquires a phase without logging a transition. Implement `Machine` as an alias of `FlightMonitor` with `feed` returning the next machine and `view` borrowing the current core.

## 5. Add a regression test

Place this test at file scope. The folded solution includes it too. Keep one copy of each definition if you use the solution.

```rust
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
```

## Check your work

```sh
cargo test -p x_stl_phases --bin typestate
```

The second frame carries current ID 1 and previous ID 0. Only one transition is logged.

## Compare your work

<details><summary>Hint 1 · Reasoning</summary>

Separate initial acquisition from a transition between two known states.

</details>

<details><summary>Hint 2 · Rust APIs</summary>

Use `Default` with a `#[default]` variant for Unknown.

</details>

<details><summary>Hint 3 · Design</summary>

`Machine::feed(self, f: SampleFrame, hold: u64) -> Self` lets the replay own one machine at a time.

</details>

<details><summary>Solution · Acquire and stamp the first phase</summary>

Append this block. Pass zero seconds to reproduce instantaneous transitions. The newest observation chooses the candidate, then the machine stamps the confirmed phase. The example treats a frame without altitude as an unknown candidate and keeps any previously confirmed visit. It assumes increasing timestamps and finite input values.

The reference introduces the proof type here so the dispatcher can stay unchanged in chapter 03. Each row of `edges!` generates a trait implementation and one match arm. The proof owns the source monitor. A failed check returns that monitor via `ControlFlow::Break`. This makes a proof specific to the flight that produced it. The private transition function consumes that proof instead of taking the monitor a second time.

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
    fn evidence(&self, target: FlightPhase, _hold: u64) -> Option<f64> {
        let t = self.history.0.back()?.t;
        eval_at(&phase_guard(target), &self.history, t, t)
    }
}
```

</details>

---

← [01 · Read a signal between samples](01-signals.md) · [Chapters](README.md) · [03 · Wait for sustained evidence](03-hysteresis.md) →
