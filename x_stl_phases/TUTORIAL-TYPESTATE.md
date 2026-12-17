# x_stl_phases — Simple STL Engine with `PhasePolicySet` & Phased Policy Shifting (Compile-Time Typestate Edition)

Start with the [streaming pipeline](TUTORIAL-STREAMING.md) to practice switching rules in a three-state FSA before building the aircraft monitor.

> **Two companion tutorials, one domain:**
> - **This guide (`TUTORIAL-TYPESTATE.md`)** encodes the 6-phase aircraft FSA **into Rust's type system** using zero-sized marker types, `PhantomData<fn() -> S>`, sealed traits (`PhaseState`, `CanTransitionTo`), witness tokens (`GuardProof<From, To>`), and move-consuming transitions (`Monitor<Surface>` → `Monitor<DepartureClimb>`). Illegal transitions become **compile-time errors**—unless explicitly routed through a separate `anomalous_jump_to` escape hatch for untrusted remote telemetry.
> - **Companion ([`TUTORIAL.md`](TUTORIAL.md))** builds the exact same 6-phase monitor around a **runtime `enum` FSA** (`PhaseAutomaton` + `PolicyEngine`).
>
> Work directly in `src/main.rs`, or share Milestone 1's STL core in `src/stl.rs` and run both editions side by side (`src/bin/runtime.rs` and `src/bin/typestate.rs`).

---

## What you'll build

In Rust, the **typestate pattern** turns a protocol graph into a compile-time contract: encode each flight phase as a distinct zero-sized type (`Surface`, `DepartureClimb`, `EnrouteClimb`, `Cruise`, `EnrouteDescent`, `TerminalApproach`), attach its `entry_guard()` and phase-scoped `session_rules()` directly onto `PhaseState`, implement `CanTransitionTo<Next>` **only** for the 16 legal edges from [`../adsbrust`](../../adsbrust), and consume `self` on transitions so stale phase handles cannot be reused.

Real aircraft telemetry, however, arrives at runtime as `f64` samples (`alt_baro`, `baro_rate`, `gs`), and remote aircraft can even execute illegal jumps (like `Surface -> Cruise` on a dropped track). Learning **where static typestate shines**, **how a private `GuardProof<From, To>` token bridges runtime STL hysteresis guards to compile-time edges**, **why an explicit `anomalous_jump_to` escape hatch isolates untrusted telemetry**, and **where an existential enum boundary (`FlightMonitor`) reconnects to the sample loop** is the core Rust lesson of this guide.

By the end of the 5 milestones, your monitor will:
1. Evaluate past-time STL formulas with zero-order hold (ZOH), epoch clamping (`t_enter`), and unit-preserving `Op::Eq` discrete gates.
2. Make illegal static transitions (such as `Monitor::<Surface>::transition::<Cruise>`) **fail to compile** (`E0277`), and prevent stale-handle reuse (`E0382`).
3. Require an unforgeable **`GuardProof<From, To>` witness token** minted *only* when a debounced `Historically[0, 3s](Next::entry_guard())` STL guard returns `Some(rho >= 0.0)`, while routing sustained illegal telemetry jumps explicitly via `anomalous_jump_to`.
4. Derive **`RuleGate`**, **`PhasePolicySet`**, and **`RuleActivity`** (`Live`, `Armed`, `Dormant`) directly from `PhaseState::session_rules()` plus standing AST inspection.
5. Compute **`PolicyHandoff`** structurally inside the single `Monitor<S>::transition<Next>` choke point—so switching states always resets `t_enter`, stamps `flight_phase_id`, retires outgoing rules, activates incoming rules, and prints a scripted flight timeline.

---

## Concepts you'll practice

### Rust type-system & Book concepts
- Zero-sized types (ZSTs) & `std::marker::PhantomData<fn() -> S>` — Book ch. 5, ch. 19
- Sealed traits (`mod sealed`) to close the phase universe — Rust API Guidelines
- Associated constants & functions on traits (`PhaseState`, `CanTransitionTo<Next>`) — Book ch. 10.2, ch. 19.3
- Move semantics as a state machine (`fn transition(self, ...) -> Monitor<Next>`) — Book ch. 4.1
- Witness / capability tokens (`GuardProof<From, To>`)
- Existential enum wrappers (`FlightMonitor`) bridging static typestate into a runtime loop — Book ch. 6
- Closed recursive ASTs with `Box<Formula>`, `Option<f64>` with `?`, `#[cfg(test)]` — Book ch. 11, ch. 15.1

### STL + FSA + `PhasePolicySet` concepts
- **Protocol edges as trait impls:** only the 16 legal edges (`13 Nominal + 1 GoAround + 2 StepClimb`) implement `CanTransitionTo`.
- **Two-part transition soundness:** compile-time edge legality + runtime debounced STL satisfaction (`GuardProof`).
- **Explicit anomalous-jump isolation:** untrusted telemetry cannot masquerade as a legal `transition`—it must call a distinct, audited escape hatch (`anomalous_jump_to`).
- **`t_enter` epoch clamping** & **pending hysteresis pausing** (`RuleEval::Paused`).
- **`PhasePolicySet` & `PolicyHandoff`:** typed phase specs coupled to AST-derived standing `RuleGate`s (`Always`, `Phases`, `Conditional`).

---

## Ground rules

- **No external crates.** Keep `[dependencies]` empty (`std`-only).
- **Empty `src/main.rs` means you drive.** Verify every milestone with `cargo test -p x_stl_phases`.
- **Fight for 20+ minutes before opening hints.**
  - **Hint 1 — nudge:** conceptual direction only.
  - **Hint 2 — API pointers:** which `std` types, traits, or compiler features to look up.
  - **Hint 3 — shape:** struct, trait, and function signatures only — never function bodies.
- **Prove the negative cases too.** Whenever a milestone says an illegal transition or direct `GuardProof` construction must not compile, verify that `rustc` genuinely rejects it (`E0277` / `E0382` / `E0451`) before moving on!

---

## The Aircraft Flight Phases & Policy Contract

This is the **exact same contract** as [`TUTORIAL.md`](TUTORIAL.md) (modeled after `../adsbrust/examples/common/dynamic_stl.rs` and `policies/optional/phase-aware-envelope.policy.json`) so you can feed identical traces to both monitors and assert identical results.

### Observable & Stamped `f64` Channels
| Channel | Meaning | Units | Source |
|---|---|---|---|
| `alt_baro` | Barometric altitude (`0.0` on surface) | ft | Input telemetry |
| `baro_rate` | Vertical rate (`+` climb, `-` descent) | fpm | Input telemetry |
| `gs` | Ground speed | kt | Input telemetry |
| `flight_phase_id` | Current FSA phase ID (`-1.0` Unknown, `0.0..=5.0`) | enum id | Stamped by FSA after phase update |
| `flight_phase_prev_id` | Previous confirmed phase ID (`-1.0` if none) | enum id | Stamped by FSA after phase update |

### 6-Phase Aircraft Ribbon (`FlightPhase` + ZST `PhaseState` markers)
| ZST Marker | `FlightPhase` ID | Short | Entry Guard Summary |
|---|---|---|---|
| *(AwaitingPhase)* | `Unknown` (`-1`) | `UNK` | Missing required telemetry (`alt_baro` absent or all guards `None`) |
| `Surface` | `Surface` (`0`) | `SURF` | `alt_baro < 50.0 && gs < 45.0` |
| `DepartureClimb` | `DepartureClimb` (`1`) | `DEP` | `(alt_baro >= 50.0 \|\| gs >= 45.0) && alt_baro < 10_000.0 && baro_rate > 250.0` |
| `EnrouteClimb` | `EnrouteClimb` (`2`) | `CLIMB` | `alt_baro >= 10_000.0 && baro_rate > 250.0` |
| `Cruise` | `Cruise` (`3`) | `CRUISE` | `alt_baro >= 10_000.0 && baro_rate >= -250.0 && baro_rate <= 250.0` |
| `EnrouteDescent` | `EnrouteDescent` (`4`) | `DESC` | `alt_baro >= 10_000.0 && baro_rate < -250.0` |
| `TerminalApproach` | `TerminalApproach` (`5`) | `TERM` | `(alt_baro >= 50.0 \|\| gs >= 45.0) && alt_baro < 10_000.0 && baro_rate <= 250.0` |

`FlightPhase::RIBBON = [Surface, DepartureClimb, EnrouteClimb, Cruise, EnrouteDescent, TerminalApproach]`.

**Boundary tie-break rule (`classify_phase`):** Prefer any phase whose `entry_guard()` yields strictly positive robustness `rho > 0.0`. On exact boundary ties (`rho == 0.0`), pick the first guard with `rho >= 0.0` in order: `[Cruise, EnrouteClimb, EnrouteDescent, TerminalApproach, DepartureClimb, Surface]`.

### Legal Transition Graph (`CanTransitionTo`, 16 edges)
- **`Nominal` (13 edges):**
  `Surface -> DepartureClimb`, `Surface -> TerminalApproach`,
  `DepartureClimb -> EnrouteClimb`, `DepartureClimb -> Cruise`, `DepartureClimb -> TerminalApproach`,
  `EnrouteClimb -> Cruise`, `EnrouteClimb -> DepartureClimb`, `EnrouteClimb -> EnrouteDescent`,
  `Cruise -> EnrouteDescent`, `Cruise -> EnrouteClimb`,
  `EnrouteDescent -> TerminalApproach`,
  `TerminalApproach -> Surface`, `TerminalApproach -> EnrouteDescent`
- **`GoAround` (1 edge):** `TerminalApproach -> DepartureClimb`
- **`StepClimb` (2 edges):** `EnrouteDescent -> EnrouteClimb`, `EnrouteDescent -> Cruise`
- **All other pairs** (such as `Surface -> Cruise`, `Cruise -> Surface`, `Surface -> EnrouteClimb`) have **no `CanTransitionTo` implementation** (compile error if called statically; handled via `anomalous_jump_to` at runtime when telemetry forces an illegal transition).

### Phase-Scoped Session Rules (`PhaseState::session_rules()`)
| Phase | Rule ID | Formula |
|---|---|---|
| `Surface` | `phase-taxi-speed` | `Historically[0, 6s](gs < 45.0)` |
| `DepartureClimb` | `phase-dep-climb-rate` | `Historically[0, 8s](baro_rate > 200.0)` |
| `DepartureClimb` | `phase-dep-speed-cap` | `Historically[0, 8s](gs < 250.0)` |
| `EnrouteClimb` | `phase-enroute-climb-rate` | `Historically[0, 8s](baro_rate > 100.0 && baro_rate < 4500.0)` |
| `Cruise` | `phase-cruise-level-hold` | `Historically[0, 10s](baro_rate > -400.0 && baro_rate < 400.0)` |
| `EnrouteDescent` | `phase-enroute-descent-rate` | `Historically[0, 8s](baro_rate > -3500.0 && baro_rate < -100.0)` |
| `TerminalApproach` | `phase-terminal-speed-cap` | `Historically[0, 8s](gs < 250.0)` |
| `TerminalApproach` | `phase-terminal-descent-rate` | `Historically[0, 8s](baro_rate > -2500.0)` |

### Standing Rules & AST-Derived `RuleGate`s
| Rule ID | Formula | Derived `RuleGate` |
|---|---|---|
| `vertical-rate-envelope` | `Historically[0, 10s](baro_rate > -4000.0 && baro_rate < 4000.0)` | `Always` |
| `terminal-speed-cap` | `Historically[0, 10s](Implies(alt_baro < 10_000.0, gs < 250.0))` | `Conditional` |
| `phase-climb-positive-rate` | `Historically[0, 6s](Implies(flight_phase_id == 1.0, baro_rate > 200.0))` | `Phases([DepartureClimb])` |
| `phase-approach-speed-envelope` | `Historically[0, 8s](Implies(flight_phase_id == 5.0, gs < 220.0))` | `Phases([TerminalApproach])` |

### Resulting `PhasePolicySet` Sizes (with `phase_sessions_enabled = true`)
`Surface: 1`, `DepartureClimb: 3`, `EnrouteClimb: 1`, `Cruise: 1`, `EnrouteDescent: 1`, `TerminalApproach: 3`, and `always_on_standing: 2`.

### STL Quantitative Semantics & Clamping Rules
- `Gt` / `Ge`: `v - threshold`; `Lt` / `Le`: `threshold - v`.
- `Eq`: `if (v - threshold).abs() < 1e-6 { f64::INFINITY } else { f64::NEG_INFINITY }`.
- `Not(f)`: `-rho(f)`; `And`: `min`; `Or`: `max`; `Implies(ante, cons)`: `(-rho(ante)).max(rho(cons))`.
- `Historically { window: W, child }` / `Once { window: W, child }` at `(t, epoch_start)`:
  - If `t < epoch_start + W`, return `None` (`WarmingUp`).
  - Otherwise `lo = t - W` (`>= epoch_start`). Evaluate `child` at `lo` (via ZOH) **and** at every recorded sample timestamp `s` with `lo <= s <= t`. Fold with `min` / `max`, propagating `None` via `?`.

---

## Milestone 1 — Simple Past-Time STL Core

*(If you already built Milestone 1 while working through [`TUTORIAL.md`](TUTORIAL.md), move those types into `src/stl.rs` and reuse them directly—the STL core is 100% identical!)*

**Goal:** Build `Timestamp(Duration)`, `SampleFrame`, rolling `History` with ZOH lookup, the closed `Formula` AST (including `Op::Eq` and explicit `Implies`, `Historically`, `Once`), and `eval_at(&Formula, &History, t, epoch_start) -> Option<f64>`.

**Design questions**
1. Notice that `Formula` and `eval_at` know **nothing** about flight phases or typestates. Why is keeping the temporal logic core completely decoupled from the protocol automaton good design in Rust?
2. **Why must `Op::Eq` return `±f64::INFINITY` rather than `-(v - threshold).abs()`?** Check what breaks in `Implies(flight_phase_id == 1.0, gs < 200.0)` when `flight_phase_id = 1.0` and `gs = 220.0` if `Eq` returned `0.0`!
3. Why does evaluating `Historically[0, W](phi)` at `(t, epoch_start)` have to probe `lo = t - W` explicitly via ZOH in addition to sample timestamps in `(lo, t]`?
4. Why return `None` when `t < epoch_start + W` instead of silently clamping `lo` down to `epoch_start`?

**Definition of done**
Verify all six STL core checks in unit tests:
1. `t = 0s: { alt_baro: 4_000.0, gs: 220.0, flight_phase_id: 1.0 }`:
   - `alt_baro < 10_000.0` → `Some(6_000.0)`
   - `gs < 250.0` → `Some(30.0)`
   - `Implies(alt_baro < 10_000.0, gs < 250.0)` → `Some(30.0)`
   - `flight_phase_id == 1.0` → `Some(f64::INFINITY)`
   - `flight_phase_id == 5.0` → `Some(f64::NEG_INFINITY)`
   - `Implies(flight_phase_id == 1.0, gs < 200.0)` → `Some(-20.0)`
2. ZOH boundary at `lo`: `t = 0s: { gs: 50.0 }`, `t = 2s: { gs: 25.0 }`, `epoch_start = 0s`. `Historically[0, 3s](gs < 45.0)` at `t = 4s` (`lo = 1s`) → `Some(-5.0)`.
3. Gap inside `[lo, t]`: only `t = 0s: { gs: 25.0 }`, `epoch_start = 0s` → at `t = 4s`, `Some(20.0)`.
4. Epoch warm-up: `t = 0s (50.0), 2s (25.0), 4s (25.0), 5s (25.0)` with `epoch_start = 2s` → at `t = 4s` returns `None`; at `t = 5s` returns `Some(20.0)`.
5. `Once[0, 3s](gs < 45.0)` on `t = 0s (50.0), 2s (25.0), 4s (50.0)` (`epoch_start = 0s`) at `t = 4s` → `Some(20.0)`.
6. Missing channel `"nav_altitude_mcp"` returns `None`.

<details><summary>Hint 1 — nudge</summary>

Store `SampleFrame`s sorted by `Timestamp`. For ZOH at query `q`, find the latest frame at or before `q` and read the requested channel. For `Historically`/`Once`, return `None` if `t < epoch_start + window`, otherwise iterate `lo = t - window` followed by all frame timestamps in `[lo, t]`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `std::time::Duration` (`checked_sub`, `Add`/`Sub` for `Timestamp`)
- `slice::partition_point(|f| f.t <= q)` for ZOH
- `?` inside `eval_at` to propagate `None` through `And`, `Or`, `Implies`, `Historically`, `Once`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(Duration);

#[derive(Clone, Debug)]
pub struct SampleFrame {
    pub t: Timestamp,
    pub channels: HashMap<String, f64>,
}

#[derive(Clone, Debug, Default)]
pub struct History {
    frames: Vec<SampleFrame>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op { Gt, Ge, Lt, Le, Eq }

#[derive(Clone, Debug)]
pub enum Formula {
    Atom { channel: String, op: Op, threshold: f64 },
    Not(Box<Formula>),
    And(Vec<Formula>),
    Or(Vec<Formula>),
    Implies(Box<Formula>, Box<Formula>),
    Historically { window: Duration, child: Box<Formula> },
    Once { window: Duration, child: Box<Formula> },
}

pub fn eval_at(
    formula: &Formula,
    history: &History,
    t: Timestamp,
    epoch_start: Timestamp,
) -> Option<f64>
```

</details>

---

## Milestone 2 — Sealed `PhaseState`, `CanTransitionTo`, `Monitor<S>`, and `FlightMonitor`

**Goal:** Encode the 6 flight phases as zero-sized marker types implementing a sealed `PhaseState` trait, encode the 16 legal edges via `CanTransitionTo<Next>`, consume `self` in `Monitor<S>::transition`, add a state-exclusive `Monitor<TerminalApproach>::go_around`, and wrap the 6 states + `AwaitingPhase` in `enum FlightMonitor` (using instantaneous M2 transitions).

**Design questions**
1. Why put a private `mod sealed { pub trait Sealed {} }` supertrait bound on `pub trait PhaseState: sealed::Sealed`? What could downstream code do if `PhaseState` were not sealed?
2. `Monitor<S>` has type parameter `S`, yet holds no runtime value of type `S`. Why does Rust reject `struct Monitor<S> { core: MonitorCore }`, and why prefer `PhantomData<fn() -> S>` over `PhantomData<S>`?
3. Explain why `Monitor<S>::transition<Next>(self, at: Timestamp) -> Monitor<Next>` takes `self` **by value** instead of `&mut self`. What stale-handle bug becomes unrepresentable?
4. Inside a `for frame in trace` loop, why can't a single `let mut mon = Monitor::<Surface>::new(t0);` variable change its static type mid-loop without an existential wrapper like `enum FlightMonitor`?
5. Look at `Monitor<TerminalApproach>`: with typestate, you can write an inherent method `impl Monitor<TerminalApproach> { pub fn go_around(self, at: Timestamp) -> Monitor<DepartureClimb> { ... } }` that literally **does not exist** on `Monitor<Surface>` or `Monitor<Cruise>`. Try writing it!

**Definition of done**
1. **Compile-time safety:**
   - `Monitor::<Surface>::new(t0).transition::<DepartureClimb>(t1)` compiles.
   - `Monitor::<Surface>::new(t0).transition::<Cruise>(t1)` fails to compile (`E0277`: `Surface: CanTransitionTo<Cruise>` not satisfied).
   - Calling `m_surf.phase()` after `m_surf.transition::<DepartureClimb>(t1)` fails to compile (`E0382`: borrow/use of moved value).
   - `Monitor::<Cruise>::new(t0).go_around(t1)` fails to compile (`E0599`: no method named `go_around`), while `Monitor::<TerminalApproach>::new(t0).go_around(t1)` compiles and returns `Monitor<DepartureClimb>`.
2. **Classification & edge count parity (identical to `TUTORIAL.md` M2):**
   - `classify_phase` matches all 6 phases + boundary tie-breaks (`(10_000, 250, 200) -> Cruise`, `(10_000, 251, 200) -> EnrouteClimb`, `(50, 0, 40) -> TerminalApproach`, missing `alt_baro -> Unknown`).
   - Across all `6 x 6` non-`Unknown` pairs `(from, to)` where `from != to`, exactly `16` edges implement `CanTransitionTo` (`13 Nominal + 1 GoAround + 2 StepClimb`), and `14` are forbidden.
3. **Instantaneous `FlightMonitor` step & channel stamping:**
   - Starts in `FlightMonitor::AwaitingPhase(...)` (`phase() == FlightPhase::Unknown`).
   - Frame 1 (`t = 0s: 0, 0, 15`): moves into `FlightMonitor::Surface`, `t_enter == Some(0s)`, `previous == None`, `transitions.is_empty()`, stamped `flight_phase_id == 0.0`, `flight_phase_prev_id == -1.0`.
   - Frame 2 (`t = 5s: 120, 900, 135`): moves into `FlightMonitor::DepartureClimb`, `t_enter == Some(5s)`, `previous == Some(Surface)`, `transitions.len() == 1` (`Nominal`), stamped `flight_phase_id == 1.0`, `flight_phase_prev_id == 0.0`.

<details><summary>Hint 1 — nudge</summary>

Split runtime storage into `MonitorCore` (`t_start`, `t_enter`, `previous`, `pending_phase`, `history`, `visited`, `transitions`, ...) and wrap it in `Monitor<S: PhaseState>` with `PhantomData<fn() -> S>`. Define `pub trait PhaseState: sealed::Sealed + 'static` with `const ID: FlightPhase`, `const SHORT: &'static str`, and `fn entry_guard() -> Formula`. Implement `CanTransitionTo<Next>` for all 16 legal `(From, To)` pairs (`13 Nominal`, `1 GoAround`, `2 StepClimb`). Finally, `FlightMonitor` wraps `AwaitingPhase(MonitorCore)` plus the 6 `Monitor<S>` variants and provides `pub fn step(self, frame: SampleFrame) -> (Self, ...)` consuming `self` across match arms without cloning `MonitorCore`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `std::marker::PhantomData` (`PhantomData::<fn() -> S>`)
- Private `mod sealed { pub trait Sealed {} }` inside your typestate module
- Consuming `FlightMonitor::step(self, frame) -> (Self, ...)` avoids dummy placeholders or `std::mem::replace`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
mod sealed {
    pub trait Sealed {}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FlightPhase {
    Unknown,
    Surface,
    DepartureClimb,
    EnrouteClimb,
    Cruise,
    EnrouteDescent,
    TerminalApproach,
}

pub struct Surface;
pub struct DepartureClimb;
pub struct EnrouteClimb;
pub struct Cruise;
pub struct EnrouteDescent;
pub struct TerminalApproach;

pub trait PhaseState: sealed::Sealed + 'static {
    const ID: FlightPhase;
    const SHORT: &'static str;
    fn entry_guard() -> Formula;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionKind { Nominal, GoAround, StepClimb, AnomalousJump }

pub trait CanTransitionTo<Next: PhaseState>: PhaseState {
    const KIND: TransitionKind;
}

pub struct Monitor<S: PhaseState> {
    core: MonitorCore,
    _state: std::marker::PhantomData<fn() -> S>,
}

impl<S: PhaseState> Monitor<S> {
    pub fn transition<Next: PhaseState>(self, at: Timestamp) -> Monitor<Next>
    where
        S: CanTransitionTo<Next>;
}

impl Monitor<TerminalApproach> {
    pub fn go_around(self, at: Timestamp) -> Monitor<DepartureClimb>;
}

pub enum FlightMonitor {
    AwaitingPhase(MonitorCore),
    Surface(Monitor<Surface>),
    DepartureClimb(Monitor<DepartureClimb>),
    EnrouteClimb(Monitor<EnrouteClimb>),
    Cruise(Monitor<Cruise>),
    EnrouteDescent(Monitor<EnrouteDescent>),
    TerminalApproach(Monitor<TerminalApproach>),
}

impl FlightMonitor {
    pub fn step(self, frame: SampleFrame) -> (Self, StepReport);
}
```

</details>

---

## Milestone 3 — Debounced STL Guards, `GuardProof<From, To>`, & Anomalous Jumps

**Goal:** Upgrade transitions to require `Historically[0, hysteresis](Next::entry_guard())` clamped by `t_enter`, close the bypass loophole on `Monitor::transition` using a private-constructor witness token `GuardProof<From, To>`, and isolate forbidden telemetry jumps behind a separate `anomalous_jump_to` escape hatch.

**Design questions**
1. In Milestone 2, `Monitor::<Surface>::new(t0).transition::<DepartureClimb>(t1)` compiled even if the aircraft was parked on the runway! What changes once `transition` requires `proof: GuardProof<S, Next>` whose fields are private to your typestate module?
2. Look at the borrow/move choreography: `check_guard::<Next>(&self, at, hysteresis)` borrows `&self` (to read `history` and `t_enter`), while `transition(self, proof)` consumes `self`. Why must `GuardProof<From, To>` own `at: Timestamp` and `rho: f64` with **no `&self` lifetime**?
3. Look at `FlightMonitor::step`: when untrusted ADS-B telemetry teleports from `Surface` straight to `Cruise` (`alt_baro = 32_000`) and holds there for 3 seconds, `Surface: CanTransitionTo<Cruise>` does **not** exist—so `mon.check_guard::<Cruise>` won't compile! Why is routing that case through an explicit `pub(crate) fn anomalous_jump_to<Next: PhaseState>(self, at: Timestamp, rho: f64) -> Monitor<Next>` (marked `TransitionKind::AnomalousJump`) far safer than adding `CanTransitionTo<Cruise>` for `Surface`?
4. Why does `CanTransitionTo` let `check_guard::<Next>(&self, at, hysteresis)` evaluate `<Next as PhaseState>::entry_guard()` directly without taking an external `Formula` argument?

**Definition of done**
1. **Unforgeable transition invariant:**
   - Inside an external caller / test submodule, `GuardProof { ... }` fails to construct (`E0451`: private fields).
   - Passing a `GuardProof<TerminalApproach, DepartureClimb>` into `m_surface.transition::<DepartureClimb>(proof)` fails to compile (`E0308`).
   - Calling `m_surface.check_guard::<Cruise>(t, h)` fails to compile (`E0277`: `Surface: CanTransitionTo<Cruise>` not satisfied).
2. **Debounced noise immunity, go-around, & `t_enter` clamp (identical traces to `TUTORIAL.md` M3, `hysteresis = 3s`):**
   - **Glitch stays `Surface`:** `t = 0s (0, 0, 20)` → `Surface`; `t = 10s (80, 600, 120)` → `check_guard::<DepartureClimb>` returns `None`, `pending_phase == Some(DepartureClimb)`, stays `Surface`; `t = 11s (0, 0, 22)` → `pending_phase == None`, stays `Surface`.
   - **Sustained liftoff:** `t = 20s (120, 1200, 135)`, `t = 21s (220, 1400, 150)`, `t = 23s (500, 1500, 170)` → `check_guard::<DepartureClimb>` mints `Some(GuardProof)` (`rho == 90.0`) → `Monitor<Surface>` moves to `Monitor<DepartureClimb>` (`t_enter == 23s`, `Nominal`).
   - **Go-around (`TerminalApproach -> DepartureClimb`):** Starting in `Monitor<TerminalApproach>` (`t = 0s: 1500, -700, 150`), feeding `t = 5s (1100, 600, 150)`, `t = 6s (1150, 800, 155)`, `t = 8s (1400, 1000, 165)` mints `GuardProof<TerminalApproach, DepartureClimb>` (`rho == 350.0`) consumed by `.go_around(proof)` (`TransitionKind::GoAround`, `t_enter == 8s`).
   - **Post-entry `t_enter` clamp:** Immediately after `DepartureClimb` (`t_enter = 23s`), feeding `(10_200, 1000, 260)` at `t = 24s` and `(10_500, 1000, 260)` at `t = 26s` returns `None` from `check_guard::<EnrouteClimb>`, confirming at `t = 27s` (`(10_700, 1000, 260)`) with `rho == 200.0`.

<details><summary>Hint 1 — nudge</summary>

Wrap `GuardProof`'s fields (`at: Timestamp`, `rho: f64`, `_edge: PhantomData<fn() -> (From, To)>`) inside a submodule so outside code cannot forge one. `Monitor<S>::check_guard::<Next>(&self, at, hysteresis)` evaluates `Historically[0, hysteresis](Next::entry_guard())` at `(at, self.core.t_enter)` and only returns `Some(GuardProof { ... })` when `rho >= 0.0`. Keep `anomalous_jump_to<Next>(self, at, rho)` separate (never requiring `CanTransitionTo`, always logging `TransitionKind::AnomalousJump`), and call it inside `FlightMonitor::step` only when `classify_phase` finds a sustained forbidden target over `Historically[0, hysteresis]`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `<Next as PhaseState>::entry_guard()` and `<S as CanTransitionTo<Next>>::KIND`
- `PhantomData<fn() -> (From, To)>` inside `GuardProof<From, To>`
- Notice `GuardProof` carries `at` and `rho`, so `transition(self, proof: GuardProof<S, Next>)` needs no separate timestamp parameter!

</details>

<details><summary>Hint 3 — shape</summary>

```rust
pub struct GuardProof<From, To> {
    at: Timestamp,
    rho: f64,
    _edge: std::marker::PhantomData<fn() -> (From, To)>,
}

impl<From, To> GuardProof<From, To> {
    pub fn at(&self) -> Timestamp;
    pub fn rho(&self) -> f64;
}

impl<S: PhaseState> Monitor<S> {
    pub fn check_guard<Next: PhaseState>(
        &self,
        at: Timestamp,
        hysteresis: Duration,
    ) -> Option<GuardProof<S, Next>>
    where
        S: CanTransitionTo<Next>;

    pub fn transition<Next: PhaseState>(self, proof: GuardProof<S, Next>) -> Monitor<Next>
    where
        S: CanTransitionTo<Next>;

    pub(crate) fn anomalous_jump_to<Next: PhaseState>(
        self,
        at: Timestamp,
        rho: f64,
    ) -> Monitor<Next>;
}

impl Monitor<TerminalApproach> {
    pub fn go_around(
        self,
        proof: GuardProof<TerminalApproach, DepartureClimb>,
    ) -> Monitor<DepartureClimb>;
}
```

</details>

---

## Milestone 4 — `PhasePolicySet`, `RuleGate`, and `RuleActivity`

**Goal:** Attach `fn session_rules() -> Vec<Rule>` to `PhaseState`, inspect standing `Formula` ASTs via `rule_gate_of` (`Always`, `Phases`, `Conditional`), compute each phase's **`PhasePolicySet`** directly from `S::ID` + `S::session_rules()` + `standing_gates`, and evaluate **`RuleActivity`** (`Live`, `Armed`, `Dormant`).

**Design questions**
1. In `TUTORIAL.md`, `phase_session_rules(phase)` used a runtime `match` over `FlightPhase`. Here, each phase ZST (`Surface`, `DepartureClimb`, …) carries `fn session_rules() -> Vec<Rule>` right on `PhaseState`! How do you assemble `[PhasePolicySet; 6]` across all 6 ribbon states without letting the array order drift from `FlightPhase::RIBBON`?
2. Why derive `RuleGate` (`Always` vs `Phases` vs `Conditional`) by walking standing rule ASTs (`rule_gate_of` + `required_phases`) instead of duplicating phase lists as separate metadata?
3. Compare `RuleActivity::Armed` (`terminal-speed-cap` while cruising above `10,000 ft`) with `RuleActivity::Dormant` (`phase-climb-positive-rate` while cruising). Why does a `RuleGate::Phases` rule report `Dormant` in non-matching phases *unless* it is currently `Violated`, in which case it reports `Live`?

**Definition of done**
Verify all checks (matching `TUTORIAL.md` M4):
1. **`rule_gate_of` over all 4 standing rules + compound test:**
   - `vertical-rate-envelope` → `RuleGate::Always`
   - `terminal-speed-cap` → `RuleGate::Conditional`
   - `phase-climb-positive-rate` → `RuleGate::Phases(vec![FlightPhase::DepartureClimb])`
   - `phase-approach-speed-envelope` → `RuleGate::Phases(vec![FlightPhase::TerminalApproach])`
   - `Historically[0, 5s](Implies(Or([flight_phase_id == 1.0, flight_phase_id == 5.0]), gs < 250.0))` → `RuleGate::Phases(vec![FlightPhase::DepartureClimb, FlightPhase::TerminalApproach])`
   - `Historically[0, 5s](Implies(Or([flight_phase_id == 1.0, emergency > 0.5]), gs < 250.0))` → `RuleGate::Conditional`
2. **`PhasePolicySet` for all 6 `PhaseState` types (`phase_sessions_enabled = true`):**
   - `phase_policy_set_for::<Surface>(...)` → `total_count() == 1` (`["phase-taxi-speed"]`)
   - `phase_policy_set_for::<DepartureClimb>(...)` → `total_count() == 3` (`["phase-dep-climb-rate", "phase-dep-speed-cap", "phase-climb-positive-rate"]`)
   - `phase_policy_set_for::<EnrouteClimb>(...)` → `total_count() == 1` (`["phase-enroute-climb-rate"]`)
   - `phase_policy_set_for::<Cruise>(...)` → `total_count() == 1` (`["phase-cruise-level-hold"]`)
   - `phase_policy_set_for::<EnrouteDescent>(...)` → `total_count() == 1` (`["phase-enroute-descent-rate"]`)
   - `phase_policy_set_for::<TerminalApproach>(...)` → `total_count() == 3` (`["phase-terminal-speed-cap", "phase-terminal-descent-rate", "phase-approach-speed-envelope"]`)
   - With `phase_sessions_enabled = false`, `DepartureClimb` has `total_count() == 1`, and `always_on_standing_count == 2`.
3. **`RuleActivity` on `Monitor<Cruise>` (`alt_baro = 30_000, baro_rate = 0, gs = 420`):**
   - `vertical-rate-envelope` → `Live`
   - `terminal-speed-cap` → `Armed`
   - `phase-climb-positive-rate` → `Dormant`
   - `phase-approach-speed-envelope` → `Dormant`
   - Any `Violated(_)` rule → `Live`.

<details><summary>Hint 1 — nudge</summary>

Write a generic `phase_policy_set_for<S: PhaseState>(standing_gates: &BTreeMap<String, RuleGate>, phase_sessions_enabled: bool) -> PhasePolicySet` that uses `S::session_rules()` for `session_rules` and filters `standing_gates` by `S::ID` for `gated_standing_rules`. Then build `[PhasePolicySet; 6]` directly from `[Surface, DepartureClimb, EnrouteClimb, Cruise, EnrouteDescent, TerminalApproach]` in `RIBBON` order. `rule_gate_of`, `required_phases`, and `rule_activity` are pure functions over `&Formula` and `FlightPhase`—identical to `TUTORIAL.md`!

</details>

<details><summary>Hint 2 — API pointers</summary>

- `S::ID` and `S::session_rules()` inside generic `<S: PhaseState>` functions
- `BTreeMap<String, RuleGate>` for deterministic `gated_standing_rules` order

</details>

<details><summary>Hint 3 — shape</summary>

```rust
pub trait PhaseState: sealed::Sealed + 'static {
    const ID: FlightPhase;
    const SHORT: &'static str;
    fn entry_guard() -> Formula;
    fn session_rules() -> Vec<Rule>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleGate {
    Always,
    Phases(Vec<FlightPhase>),
    Conditional,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleActivity {
    Live,
    Armed,
    Dormant,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhasePolicySet {
    pub session_rules: Vec<String>,
    pub gated_standing_rules: Vec<String>,
}

impl PhasePolicySet {
    pub fn total_count(&self) -> usize;
    pub fn all_rules(&self) -> Vec<String>;
}

pub fn rule_gate_of(formula: &Formula) -> RuleGate
pub fn phase_policy_set_for<S: PhaseState>(
    standing_gates: &BTreeMap<String, RuleGate>,
    phase_sessions_enabled: bool,
) -> PhasePolicySet
pub fn all_phase_policy_sets(
    standing_gates: &BTreeMap<String, RuleGate>,
    phase_sessions_enabled: bool,
) -> [PhasePolicySet; 6]
pub fn always_on_standing_count(standing_gates: &BTreeMap<String, RuleGate>) -> usize
```

</details>

---

## Milestone 5 — Typed `PolicyHandoff` Inside `transition` & Scripted Flight Demo

**Goal:** Compute `PolicyHandoff` structurally inside `Monitor<S>::transition<Next>` (and `anomalous_jump_to<Next>`), evaluate `S::session_rules()` (epoch-clamped at `t_enter`, `Paused` while pending) + standing rules inside `FlightMonitor::step`, and run the scripted flight timeline in `src/main.rs`.

**Design questions**
1. In [`TUTORIAL.md`](TUTORIAL.md), `PolicyEngine::step` had to remember to call `compute_policy_handoff` and reset `t_enter` wherever `phase` changed. In the typestate edition, `Monitor<S>::transition<Next>(self, proof)` is the **only** legal edge-crossing method (`S` and `Next` are statically known types, and `<S as CanTransitionTo<Next>>::KIND` is a trait constant!). Explain why putting `t_enter` reset and `PolicyHandoff` computation inside `transition` (plus `anomalous_jump_to`) makes "forgetting to hand off policies or clamp `t_enter`" structurally impossible.
2. Trace what happens on tick `t` inside `FlightMonitor::step(self, frame)`:
   - Record raw `frame` in `core.history` (initializing `t_start`).
   - Run debounced transition check (returning either `Monitor<S>` or transitioning via `GuardProof` / `anomalous_jump_to` into `Monitor<Next>` with `PolicyHandoff`).
   - Stamp `flight_phase_id` and `flight_phase_prev_id` onto the latest frame in `core.history`.
   - Evaluate `Next::session_rules()` at `(frame.t, core.t_enter)` (or `RuleEval::Paused` when `core.pending_phase.is_some()`), then evaluate standing rules at `(frame.t, core.t_start)`.
3. Why does `FlightMonitor::step(self, frame) -> (Self, StepReport)` return `(Self, StepReport)` by value instead of taking `&mut self`? Compare how ergonomic `let (next, report) = mon.step(frame); mon = next;` is inside a replay loop!

**Definition of done**
All four test suites pass with identical assertions to `TUTORIAL.md` M5, and `cargo run -p x_stl_phases --bin x_stl_phases` prints the scripted flight:
1. **Typed `PolicyHandoff`:**
   - Calling `compute_handoff::<DepartureClimb, TerminalApproach>(t, TransitionKind::Nominal, &gates, true)` yields:
     - `retired == ["phase-dep-climb-rate", "phase-dep-speed-cap", "phase-climb-positive-rate"]`
     - `activated == ["phase-terminal-speed-cap", "phase-terminal-descent-rate", "phase-approach-speed-envelope"]`
     - `always_on_standing == 2`
   - A shared rule gated on `Or([DepartureClimb, TerminalApproach])` appears in neither `retired` nor `activated`.
2. **Takeoff + debounced handoff + speed violation (`t = 0s, 6s, 10s, 11s, 13s, 21s, 22s`):**
   - `t = 6s`: `Surface`, `phase-taxi-speed == Satisfied(20.0)`.
   - `t = 10s, 11s` (arming `DepartureClimb`): `pending_phase == Some(DepartureClimb)`, `phase-taxi-speed == Paused`.
   - `t = 13s`: `PolicyHandoff` (`Surface -> DepartureClimb`, `Nominal`, `t_enter == 13s`), `phase-dep-climb-rate == WarmingUp`, `phase-dep-speed-cap == WarmingUp`, `phase-climb-positive-rate == Satisfied(1300.0)` (`Live`).
   - `t = 21s` (`4_000, 1_200, 210`): `phase-dep-climb-rate == Satisfied(1000.0)`, `phase-dep-speed-cap == Satisfied(40.0)`.
   - `t = 22s` (`4_500, 1_200, 265`): `phase-dep-speed-cap == Violated(-15.0)`, `terminal-speed-cap == Violated(-15.0)` (`Live`).
3. **Approach vs. Terminal speed envelopes (`TerminalApproach` at `t = 0s..=8s`, `gs = 235.0`):**
   - `phase-terminal-speed-cap` (`gs < 250.0`) → `Satisfied(15.0)`
   - `phase-approach-speed-envelope` (`flight_phase_id == 5.0 -> gs < 220.0`) → `Violated(-15.0)` (`RuleActivity::Live`).
4. **Go-around reset & `AnomalousJump` handoff:**
   - **Go-around (`TerminalApproach -> DepartureClimb`):** Entering `DepartureClimb` at `t = 8s` after `baro_rate = -1000` resets `t_enter = 8s` so `phase-dep-climb-rate` starts `WarmingUp`.
   - **Anomalous jump (`Surface -> Cruise`):** Sustained teleport from `Surface` (`t = 0s: 0, 0, 15`) to `Cruise` (`t = 5s, 6s, 8s: 32_000, 0, 440`) routes through `anomalous_jump_to::<Cruise>`, emitting `PolicyHandoff` with `kind == TransitionKind::AnomalousJump`, `retired == ["phase-taxi-speed"]`, `activated == ["phase-cruise-level-hold"]`, `always_on_standing == 2`.
5. **CLI demo (`cargo run -p x_stl_phases --bin x_stl_phases`):**
   - Runs a full flight (`Surface` → `DepartureClimb` → `EnrouteClimb` → `Cruise` → `EnrouteDescent` → `TerminalApproach` → `GoAround` → `DepartureClimb` → `TerminalApproach` → `Surface`) through `FlightMonitor::step`, printing `SEAMLESS HANDOFF` diffs and active rule evaluations.

<details><summary>Hint 1 — nudge</summary>

Extract a shared private helper `build_handoff<From: PhaseState, To: PhaseState>(at: Timestamp, kind: TransitionKind, standing_gates: &BTreeMap<String, RuleGate>, phase_sessions_enabled: bool) -> PolicyHandoff` used by both `Monitor<S>::transition<Next>` (passing `<S as CanTransitionTo<Next>>::KIND`) and `Monitor<S>::anomalous_jump_to<Next>` (passing `TransitionKind::AnomalousJump`). Both move `core`, reset `core.t_enter = Some(at)`, update `core.previous = Some(S::ID)`, record `PhaseTransition`, and return `(Monitor::<Next>, PolicyHandoff)`. Inside `FlightMonitor::step`, consume `self`, run the transition/update step, stamp `flight_phase_id` / `flight_phase_prev_id` onto the latest frame in `History`, and evaluate `S::session_rules()` + `core.standing`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `Monitor<S>::eval_step(&mut self, t: Timestamp, handoff: Option<PolicyHandoff>) -> StepReport` keeps rule evaluation generic over `S: PhaseState` (no duplicated 6-arm policy code!)
- `FlightMonitor::step(self, frame: SampleFrame) -> (Self, StepReport)`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyHandoff {
    pub from: FlightPhase,
    pub to: FlightPhase,
    pub at: Timestamp,
    pub kind: TransitionKind,
    pub retired: Vec<String>,
    pub activated: Vec<String>,
    pub always_on_standing: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuleEval {
    WarmingUp,
    Paused,
    Satisfied(f64),
    Violated(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuleReport {
    pub id: String,
    pub eval: RuleEval,
    pub activity: RuleActivity,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepReport {
    pub t: Timestamp,
    pub phase: FlightPhase,
    pub pending_phase: Option<FlightPhase>,
    pub handoff: Option<PolicyHandoff>,
    pub session_rules: Vec<RuleReport>,
    pub standing_rules: Vec<RuleReport>,
}

pub fn compute_handoff<From: PhaseState, To: PhaseState>(
    at: Timestamp,
    kind: TransitionKind,
    standing_gates: &BTreeMap<String, RuleGate>,
    phase_sessions_enabled: bool,
) -> PolicyHandoff

impl<S: PhaseState> Monitor<S> {
    pub fn transition<Next: PhaseState>(
        self,
        proof: GuardProof<S, Next>,
    ) -> (Monitor<Next>, PolicyHandoff)
    where
        S: CanTransitionTo<Next>;

    pub(crate) fn anomalous_jump_to<Next: PhaseState>(
        self,
        at: Timestamp,
        rho: f64,
    ) -> (Monitor<Next>, PolicyHandoff);
}

impl FlightMonitor {
    pub fn new(hysteresis: Duration, phase_sessions_enabled: bool) -> Self;
    pub fn step(self, frame: SampleFrame) -> (Self, StepReport);
}
```

</details>

---

## Compiler errors you'll probably meet (typestate edition)

- **E0392 — type parameter `S` is never used.**
  Happens the moment you write `pub struct Monitor<S> { core: MonitorCore }`. Add `_state: PhantomData<fn() -> S>` (prefer `fn() -> S` over bare `S` so the compiler knows `Monitor<S>` does not own or drop a value of type `S`).
- **E0277 — the trait bound `Surface: CanTransitionTo<Cruise>` is not satisfied.**
  Celebrate this error! That is `rustc` enforcing your flight-phase protocol at compile time and rejecting a direct jump.
- **E0382 — use of moved value: `monitor`.**
  Happens when you call `monitor.transition(proof)` and then try to call `monitor.check_guard(...)` or read `monitor` on the next line. Move-consuming transitions prevent aliasing a stale phase handle.
- **E0308 — `match` arms have incompatible types (expected `Monitor<Surface>`, found `Monitor<DepartureClimb>`).**
  Happens when a function returns `Monitor<Surface>` from one arm and `Monitor<DepartureClimb>` from another. Wrap both arms in `FlightMonitor::Surface(...)` / `FlightMonitor::DepartureClimb(...)`.
- **E0505 / E0502 — cannot move out of `self` because it is borrowed (calling `check_guard` then `transition`).**
  If `GuardProof` accidentally carried a `&'a Timestamp` or borrowed `&self`, you couldn't pass it into `self.transition(proof)` while `self` is still borrowed! Keeping `GuardProof<From, To>` 100% owned (`Copy` values `Timestamp`, `f64`, plus `PhantomData`) resolves it.
- **E0446 / private-in-public — trait `sealed::Sealed` is private when `PhaseState` is `pub`.**
  Rust *allows* `pub trait PhaseState: sealed::Sealed` as long as `mod sealed { pub trait Sealed {} }` makes `Sealed` **`pub` inside a private module** `mod sealed`.

---

## Runtime Enum vs. Compile-Time Typestate — Side by Side

| Dimension | Runtime Enum ([`TUTORIAL.md`](TUTORIAL.md)) | Compile-Time Typestate (`TUTORIAL-TYPESTATE.md`) |
|---|---|---|
| **Where legal edges are checked** | At runtime via `classify_transition` | At compile time via `S: CanTransitionTo<Next>` (`16` impls) |
| **Guarding transitions with STL** | `PhaseAutomaton::update` checks `Historically[0, hysteresis](phase_guard)` | `check_guard` mints private `GuardProof<S, Next>` consumed by `transition` |
| **Handling illegal telemetry jumps** | `classify_transition` returns `AnomalousJump` | Isolated in `anomalous_jump_to` escape hatch inside `FlightMonitor::step` |
| **State-exclusive methods** | Must return `Option`/`Result` or panic at runtime | Inherent `impl Monitor<TerminalApproach> { fn go_around(...) }` only exists on that state |
| **`PhasePolicySet` assembly** | `phase_session_rules(phase)` matches `FlightPhase` | Generic `phase_policy_set_for::<S>()` reads `S::ID` and `S::session_rules()` |
| **Dynamic / JSON policy loading** | Easy — states and rules are plain data (`adsbrust` Policy Studio) | Hard — adding states or edges requires compiling new types and trait impls |
| **Runtime loop (`for f in trace`)** | Native — `&mut PolicyEngine` keeps one type | Requires existential wrapper (`enum FlightMonitor`) at the loop boundary |

---

## Stretch goals

1. **Automated `compile_fail` doctests:** Put your typestate core in `src/lib.rs` and write `` ```compile_fail `` doctests proving `Monitor::<Surface>::new(...).transition::<Cruise>(...)` and calling `.go_around(...)` on `Monitor<Cruise>` fail to compile—verified automatically by `cargo test -p x_stl_phases --doc`!
2. **Generate the 16 edges with `macro_rules!`:** Write a declarative macro `define_protocol!` that generates all 16 `CanTransitionTo` impls, `FlightMonitor::step` legal-vs-anomalous routing, and `all_phase_policy_sets` from one source of truth so compile-time edges and runtime dispatch can never drift.
3. **Bounded `History` eviction:** Compute `max_past_horizon` across all `PhaseState::entry_guard()`, `PhaseState::session_rules()`, and standing rules once at startup and prune frames strictly older than `now - max_past_horizon` (keeping the single latest ZOH anchor frame at or before `lo`).
4. **Advanced phase checks (`VacuityTracker`, `session_next`, `sorry` audits, `McpEpoch`):** Layer on `ActiveOk` / `TestedOk` / `ArmedVacuous` hit tracking, forward countdown obligations (`Pending` → `Fulfilled` | `Expired`), channel schema `sorry` audits (`gs-not-ias`), and a nested typestate `Epoch<Tracking>` for `nav_altitude_mcp`.
