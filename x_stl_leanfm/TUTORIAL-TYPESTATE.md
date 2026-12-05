# x_stl_leanfm — State-Driven STL Policy Switching (Compile-Time Typestate Edition)

> **Two companion tutorials, one domain:**
> - **This guide (`TUTORIAL-TYPESTATE.md`)** encodes the LeanFM protocol graph **into Rust's type system** using zero-sized marker types, `PhantomData<S>`, sealed traits, witness tokens (`GuardProof<From, To>`), and move-consuming transitions (`Monitor<Ground>` → `Monitor<Climb>`). Illegal transitions become **compile-time errors**.
> - **Companion ([`TUTORIAL.md`](TUTORIAL.md))** builds the exact same Miniature Flight Phases monitor around a **runtime `enum` automaton**, where states and rules are ordinary data.
>
> You can build this tutorial straight in `src/main.rs`, or share Milestone 1's STL core in `src/stl.rs` and run both editions side by side (`src/bin/runtime.rs` and `src/bin/typestate.rs`).

---

## What you'll build

In LeanFM, a protocol isn't just documentation — it is the **single source of truth** that rules out illegal conversations before logs are ever checked. In Rust, the **typestate pattern** gives the compiler that same job: encode states as distinct types (`Ground`, `Climb`, `Cruise`, `Approach`), restrict methods to the states where they are valid, and consume `self` on transitions so stale state handles cannot be reused.

The catch with STL (and any signal-driven controller) is that real-time telemetry arrives at runtime as `f64`s, so a single variable in a `for frame in trace` loop cannot change its static type mid-loop without an enum wrapper (`FlightMonitor`). Learning **where static typestate shines**, **where a witness token (`GuardProof`) bridges runtime STL guards to compile-time edges**, and **where an existential enum boundary (`FlightMonitor`) reconnects to the event loop** is the core Rust lesson of this guide.

By the end of the 8 milestones, your monitor will:
1. Evaluate past-time STL formulas with zero-order hold and epoch-clamped warm-up (`t_enter`).
2. Make illegal transitions (such as `Ground -> Cruise`) **fail to compile** via `CanTransitionTo<Next>`.
3. Require a private **`GuardProof<From, To>` witness token** minted *only* when a debounced STL guard returns `Some(rho >= 0.0)`.
4. Preserve cross-state vacuity history (`ActiveOk`, `TestedOk`, `ArmedVacuous`) as ownership of `MonitorCore` moves from `Monitor<Climb>` to `Monitor<Cruise>`.
5. Settle open obligations (`session_next`) automatically inside the single `transition` choke point, governed by the edge's static `TransitionKind`.
6. Audit all phase policies statically against an observable signal schema and `sorry` strictness mode.
7. Model dynamic fork/join child sessions (`TargetAltEpoch`) as a **nested typestate** (`Epoch<Tracking>` → `Epoch<Captured>` | `Epoch<Superseded>` | `Epoch<Expired>`).
8. Replay recorded traces into a `ConformanceReport` and contrast compile-time guaranteed paths against externally reported `AnomalousJump`s.

---

## Concepts you'll practice

### Rust type-system & Book concepts
- Zero-sized types (ZSTs) & `std::marker::PhantomData<S>` — Book ch. 5, ch. 19
- Sealed traits (`mod sealed`) to close the state universe — Rust API Guidelines
- Associated constants & types on traits (`PhaseState`, `CanTransitionTo<Next>`) — Book ch. 10.2, ch. 19.3
- Move semantics as a state machine (`fn transition(self, ...) -> Monitor<Next>`) — Book ch. 4.1
- Witness / capability tokens ("parse, don't validate" for STL guards)
- Existential enum wrappers (`FlightMonitor`) to bridge static typestates into a runtime loop — Book ch. 6
- Closed recursive ASTs with `Box<Formula>`, `Option<f64>` with `?`, `#[cfg(test)]` — Book ch. 11, ch. 15.1

### LeanFM + STL concepts
- **Protocol edges as trait impls:** only the 5 legal edges implement `CanTransitionTo`.
- **Two-part transition soundness:** compile-time edge legality + runtime STL guard satisfaction (`GuardProof`).
- **Epoch clamping (`t_enter`)** and **same-tick transition-first evaluation**.
- **Hysteresis via `Historically[0, W]`** debounced guards.
- **Strong vs. Weak implication** (first-class `Implies` + non-vacuous coverage).
- **Active obligations (`session_next`)** with statically typed exit policies per edge.
- **Observability & `sorry` audits** over phase trait definitions.
- **Nested fork/join typestates** (`Epoch<Tracking>` retiring into immutable terminal states).

---

## Ground rules

- **No external crates.** Keep `[dependencies]` empty (`std`-only).
- **Empty `src/main.rs` means you drive.** Verify every milestone with `cargo test -p x_stl_leanfm`.
- **Fight for 20+ minutes before opening hints.**
  - **Hint 1 — nudge:** conceptual direction only.
  - **Hint 2 — API pointers:** which `std` types, traits, or compiler features to look up.
  - **Hint 3 — shape:** struct, trait, and function signatures only — never function bodies.
- **Prove the negative cases too.** Whenever a milestone says an illegal transition must not compile, verify that it genuinely triggers a compiler error (`E0277` / `E0382`) before moving on!

---

## The Miniature Flight Phases Contract

This is the **exact same contract** as [`TUTORIAL.md`](TUTORIAL.md) so you can feed identical scripted traces to both monitors and compare them 1:1.

### Observable `f64` channels
| Channel | Meaning | Units | Required / Optional |
|---|---|---|---|
| `alt` | Barometric altitude | ft | Required |
| `speed` | Ground speed | kt | Required |
| `vrate` | Vertical rate (+ climb, - descent) | fpm | Required |
| `target_alt` | Selected altitude setpoint (MCP) | ft | Optional (absent until dialed) |
| `reported_phase` | External phase ID (`0.0`=Ground, `1.0`=Climb, `2.0`=Cruise, `3.0`=Approach) | enum id | Optional (used in M8 jump detection) |

### Phases & Legal Transition Graph (5 edges)
States: `Ground` (`0`), `Climb` (`1`), `Cruise` (`2`), `Approach` (`3`).

| Edge | Kind | M2 Instantaneous Guard | M3 Debounced Guard |
|---|---|---|---|
| `Ground -> Climb` | `Nominal` | `alt > 50.0 && vrate > 250.0` | `Historically[0, 3s](alt > 50.0 && vrate > 250.0)` |
| `Climb -> Cruise` | `Nominal` | `alt >= 10_000.0 && vrate >= -250.0 && vrate <= 250.0` | `Historically[0, 4s](alt >= 10_000.0 && vrate >= -250.0 && vrate <= 250.0)` |
| `Cruise -> Approach` | `Nominal` | `alt < 10_000.0 && vrate < -250.0` | `Historically[0, 3s](alt < 10_000.0 && vrate < -250.0)` |
| `Approach -> Ground` | `Nominal` | `alt < 50.0 && speed < 45.0` | `Historically[0, 3s](alt < 50.0 && speed < 45.0)` |
| `Approach -> Climb` | `Recovery` | `vrate > 300.0` | `Historically[0, 2s](vrate > 300.0)` |

Any other transition (such as `Ground -> Cruise` or `Climb -> Ground`) has **no `CanTransitionTo` implementation** (compile error if written statically; `AnomalousJump` if observed in `reported_phase`).

### Per-State Standing Policies
| Phase | Rule ID | Strength | Formula | `sorry` Assumption |
|---|---|---|---|---|
| `Ground` | `ground-taxi-speed` | `Weak` | `speed <= 35.0` | — |
| `Climb` | `climb-positive-rate` | `Weak` | `Historically[0, 4s](vrate > 200.0)` | — |
| `Climb` | `terminal-speed-cap` | `Strong` | `Implies(alt < 10_000.0, speed <= 250.0)` | `gs-not-ias` (proxy `"speed"`): `"ground speed used as proxy for indicated airspeed; wind unmodeled"` |
| `Cruise` | `cruise-level-hold` | `Weak` | `Historically[0, 6s](vrate >= -250.0 && vrate <= 250.0)` | — |
| `Cruise` | `high-alt-overspeed` | `Weak` | `Implies(alt > 25_000.0, speed <= 480.0)` | — |
| `Approach` | `approach-speed-envelope` | `Strong` | `Implies(alt < 5_000.0, speed <= 220.0)` | `tailwind-margin` (proxy `"speed"`): `"strong tailwind may push ground speed above 220 kt at valid airspeed"` |

### Per-State Obligations (M5)
| Phase | Obligation ID | Trigger | Require | Deadline | `on_exit` |
|---|---|---|---|---|---|
| `Cruise` | `cruise-stabilize` | `vrate > 400.0 \|\| vrate < -400.0` | `Historically[0, 2s](vrate >= -200.0 && vrate <= 200.0)` | `8s` | `Cancel` |
| `Approach` | `stabilize-sink-rate` | `vrate < -1500.0` | `Historically[0, 3s](vrate >= -1000.0)` | `6s` | `CancelOnRecoveryElseBreach` |

### Dynamic Child Session: `TargetAltEpoch` (M7)
- **Fork / Supersede:** whenever `target_alt` is present and either no child epoch is active or `|target_alt - active.target_ft| > 200.0` (deadband).
- **Intent** from `delta = target_ft - alt_now`:
  - `delta > 200.0` → `Climb`
  - `delta < -200.0` → `Descend`
  - otherwise → `Hold`
- **Horizon (seconds):** `((gap / 1000.0) * 10.0 + 10.0).clamp(15.0, 120.0).round() as u64`, where `gap = delta.abs()`.
- **Generated child rules & obligation:**
  - `Climb`: rule `mcp-direction` (`Weak`): `Historically[0, 4s](vrate > -100.0)` + immediate obligation `mcp-capture` requiring `alt >= target - 200.0 && alt <= target + 200.0` within `horizon`.
  - `Descend`: rule `mcp-direction` (`Weak`): `Historically[0, 4s](vrate < 100.0)` + immediate obligation `mcp-capture` requiring `alt >= target - 200.0 && alt <= target + 200.0` within `horizon`.
  - `Hold`: rule `mcp-hold` (`Weak`): `Historically[0, 6s](alt >= target - 200.0 && alt <= target + 200.0)`.
- **Lifecycle:** `Tracking` → `Captured` | `Superseded` | `Expired`.

### STL Quantitative Semantics & Clamping Rules
- `Gt` / `Ge`: `v - threshold`; `Lt` / `Le`: `threshold - v`. Satisfied iff `rho >= 0.0` (violated iff `rho < 0.0`).
- `Not(f)`: `-rho(f)`; `And`: `min`; `Or`: `max`; `Implies(ante, cons)`: `(-rho(ante)).max(rho(cons))`.
- `Historically { window: W, child }` / `Once { window: W, child }` at `(t, epoch_start)`:
  - If `t < epoch_start + W`, return `None` (`WarmingUp`).
  - Otherwise let `lo = t - W` (`>= epoch_start`). Evaluate `child` at `lo` (via ZOH) **and** at every sample timestamp `s` in `[lo, t]`. Fold with `min` / `max`; propagate `None` via `?`.

---

## Milestone 1 — Minimal Past-Time STL Core

*(If you already built Milestone 1 while working through [`TUTORIAL.md`](TUTORIAL.md), move those types into `src/stl.rs` and reuse them directly — the STL evaluator itself is 100% identical!)*

**Goal:** Build `Timestamp(Duration)`, `SampleFrame`, rolling `History` with ZOH lookup, the closed `Formula` AST (keeping `Implies` explicit), and `eval_at(&Formula, &History, t, epoch_start) -> Option<f64>`.

**Design questions**
1. Notice that `Formula` and `eval_at` know **nothing** about flight phases or typestates. Why is keeping the temporal logic engine completely decoupled from the protocol automaton good design in Rust?
2. Why does evaluating `Historically[0, W](phi)` at `(t, epoch_start)` have to probe `lo = t - W` explicitly via ZOH in addition to frame timestamps in `(lo, t]`?
3. Why does `t < epoch_start + W` return `None` instead of silently clamping `lo` down to `epoch_start` and claiming satisfaction early?

**Definition of done**
Verify all five STL core checks in tests:
1. `t = 0s: { alt: 4_000.0, speed: 220.0 }`: `Implies(alt < 10_000.0, speed <= 250.0)` → `Some(30.0)`.
2. ZOH boundary at `lo`: `t = 0s: { speed: 40.0 }`, `t = 2s: { speed: 20.0 }`, `epoch_start = 0s`. `Historically[0, 3s](speed <= 35.0)` at `t = 4s` (`lo = 1s`) → `Some(-5.0)`.
3. Gap inside `[lo, t]`: only `t = 0s: { speed: 20.0 }`, `epoch_start = 0s` → at `t = 4s`, yields `Some(15.0)`.
4. Warm-up: `t = 0s, 2s, 4s` with `epoch_start = 2s`, `Historically[0, 3s](speed <= 35.0)` at `t = 4s` → `None`; at `t = 5s` → `Some(15.0)`.
5. Missing channel returns `None`.

<details><summary>Hint 1 — nudge</summary>

Store `SampleFrame`s sorted by `Timestamp`. For ZOH at query `q`, find the latest frame at or before `q` and look up the channel name. For `Historically`/`Once`, return `None` if `t < epoch_start + window`, otherwise iterate `lo = t - window` plus all timestamps in `[lo, t]`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `std::time::Duration` (`checked_sub`, `Add`/`Sub` for `Timestamp`)
- `slice::partition_point` for ZOH
- `?` operator inside `eval_at` to propagate `None` across `And`, `Or`, `Implies`, `Historically`, `Once`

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op { Gt, Ge, Lt, Le }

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

## Milestone 2 — Sealed `PhaseState`, `Monitor<S>`, `CanTransitionTo`, and `FlightMonitor`

**Goal:** Encode the 4 flight phases as zero-sized types, restrict state transitions to the 5 legal edges via `CanTransitionTo<Next>`, consume `self` in `Monitor<S>::transition`, and bridge into a runtime sample loop via `enum FlightMonitor` using the M2 instantaneous guards.

**Design questions**
1. Why put a private `mod sealed { pub trait Sealed {} }` supertrait bound on `pub trait PhaseState: sealed::Sealed`? What can downstream code do if `PhaseState` is *not* sealed?
2. `Monitor<S>` has a type parameter `S`, yet no field of type `S` at runtime. Why does Rust reject `struct Monitor<S> { core: MonitorCore }`, and what is the subtle variance difference between `PhantomData<S>` and `PhantomData<fn() -> S>`?
3. Explain why `Monitor<S>::transition<Next>(self, at: Timestamp) -> Monitor<Next>` takes `self` **by value** instead of `&mut self`. What bug becomes unrepresentable the instant `self` is moved?
4. Inside a loop over `&[SampleFrame]`, you want `let mut mon = FlightMonitor::ground(t0);` and update `mon = next_mon;` on each tick. Why can't `mon` simply be typed as `Monitor<S>` across iterations of the loop? What role does `enum FlightMonitor` play at that boundary?
5. Look at `Monitor<Approach>` specifically: with typestate, you can put a state-exclusive inherent method `impl Monitor<Approach> { pub fn go_around(self, at: Timestamp) -> Monitor<Climb> { ... } }` that literally **does not exist** on `Monitor<Ground>` or `Monitor<Cruise>`. Try writing it!

**Definition of done**
1. **Compile-time safety:** Calling `Monitor::<Ground>::new(t0).transition::<Climb>(t1)` compiles; writing `Monitor::<Ground>::new(t0).transition::<Cruise>(t1)` or reusing `m_ground` after `.transition::<Climb>(t1)` fails to compile (verify both compiler errors by temporarily adding a test or `compile_fail` doctest).
2. **Runtime takeoff trace (identical to `TUTORIAL.md` M2):**
   - Start `FlightMonitor::ground()` (`t_enter = 0s` on first frame):
   - `t = 0s`: `alt = 0, speed = 15, vrate = 0` → `PhaseId::Ground`, `ground-taxi-speed` = `Satisfied(20.0)`.
   - `t = 5s`: `alt = 0, speed = 28, vrate = 0` → `PhaseId::Ground`, `ground-taxi-speed` = `Satisfied(7.0)`.
   - `t = 10s`: `alt = 120, speed = 135, vrate = 900` → transitions `Ground -> Climb` (`t_enter = 10s`), `ground-taxi-speed` is **not** evaluated, `climb-positive-rate` = `WarmingUp`, `terminal-speed-cap` = `Satisfied(115.0)`.
   - `t = 12s`: `alt = 600, speed = 160, vrate = 1200` → `PhaseId::Climb`, `climb-positive-rate` = `WarmingUp`.
   - `t = 14s`: `alt = 1200, speed = 180, vrate = 1400` → `climb-positive-rate` = `Satisfied(700.0)`.

<details><summary>Hint 1 — nudge</summary>

Split the monitor into two layers:
- `MonitorCore` holds all runtime state shared across phases (`t_enter`, `history`, `transitions`, and later `vacuity`, `obligations`, `epoch`).
- `Monitor<S: PhaseState>` is a thin typed wrapper around `MonitorCore` + `PhantomData<fn() -> S>`.
Define `pub trait PhaseState: sealed::Sealed` with each phase's ID, rules, and policy constructor, and `pub trait CanTransitionTo<Next: PhaseState>: PhaseState` implemented **only** for the 5 legal `(From, To)` pairs.
Finally, `enum FlightMonitor` wraps the 4 variants (`Ground(Monitor<Ground>)`, etc.) and `pub fn step(self, frame: SampleFrame) -> (FlightMonitor, StepReport)` dispatches by current state, checks outgoing STL guards first (consuming `self` into `Monitor<Next>` via `transition`), and evaluates `Next`'s policy!

</details>

<details><summary>Hint 2 — API pointers</summary>

- `std::marker::PhantomData` (`PhantomData::<fn() -> S>` avoids accidental `Send`/`Sync`/drop-check coupling to `S`)
- Private `mod sealed { pub trait Sealed {} }` inside your typestate module
- Note `FlightMonitor::step(self, ...)` taking `self` by value lets each match arm move the inner `Monitor<S>` directly into `.transition::<Next>(...)` without cloning `MonitorCore`! (Or use `&mut FlightMonitor` with `std::mem::replace` onto a dummy/temporary only if you must — consuming `self -> (Self, StepReport)` is far cleaner!)

</details>

<details><summary>Hint 3 — shape</summary>

```rust
mod sealed {
    pub trait Sealed {}
}

pub struct Ground;
pub struct Climb;
pub struct Cruise;
pub struct Approach;

pub trait PhaseState: sealed::Sealed + 'static {
    const ID: PhaseId;
    const NAME: &'static str;
    fn policy() -> Policy;
}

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
        S: CanTransitionTo<Next>,
}

pub enum FlightMonitor {
    Ground(Monitor<Ground>),
    Climb(Monitor<Climb>),
    Cruise(Monitor<Cruise>),
    Approach(Monitor<Approach>),
}

impl FlightMonitor {
    pub fn step(self, frame: SampleFrame) -> (Self, StepReport)
}
```

</details>

---

## Milestone 3 — Debounced STL Guards & `GuardProof<From, To>` Witness Tokens

**Goal:** Upgrade the 5 transition guards to M3's `Historically[0, W]` debounced formulas, **and** close the final loophole in `Monitor::transition`: require a private-constructor witness token `GuardProof<From, To>` that can **only** be minted when the STL guard actually evaluates to `Some(rho >= 0.0)`.

**Design questions**
1. In Milestone 2, `Monitor::<Ground>::new(t0).transition::<Climb>(t1)` compiled even if the aircraft never climbed! What changes once `transition` requires `proof: GuardProof<S, Next>` whose inner field is private to your typestate module?
2. Notice the signature tension: `check_guard` borrows `&self` (to read `history` and `t_enter`), while `transition` consumes `self`. Why must `GuardProof<From, To>` contain **no lifetime borrowing `&self`** (`struct GuardProof<From, To> { at: Timestamp, rho: f64, _marker: PhantomData<(From, To)> }`)?
3. What if someone tries to call `let proof = mon_ground.check_guard::<Climb>(t)?;` and then uses that `proof` on a *different* `Monitor<Ground>` or tries to pass a `GuardProof<Ground, Climb>` into `mon_climb.transition::<Cruise>(...)`? Which mistake does the type system prevent, and which would require a run/epoch ID if you also cared about cross-instance proofs?
4. Why does `CanTransitionTo` become even nicer if you attach `fn guard() -> Formula;` directly onto `pub trait CanTransitionTo<Next: PhaseState>`? Think: if the guard lives on the trait edge itself, `check_guard::<Next>(&self, at)` doesn't even take an arbitrary external `Formula` parameter!

**Definition of done**
1. **Unforgeable transition invariant:**
   - Inside an external caller / test module, `GuardProof` cannot be constructed directly (private field).
   - Calling `m.transition::<Climb>(proof)` with a `GuardProof<Approach, Climb>` fails to compile (`E0308` mismatched types).
   - Calling `m.check_guard::<Cruise>(t)` on `Monitor<Ground>` fails to compile (`E0277`: `Ground: CanTransitionTo<Cruise>` not satisfied).
2. **Debounced noise immunity & go-around recovery (identical trace to `TUTORIAL.md` M3):**
   - `t = 0s`: `alt = 0, speed = 25, vrate = 0` (`Ground`)
   - `t = 10s`: `alt = 60, speed = 30, vrate = 300` (`check_guard::<Climb>` returns `None` because `Historically[0, 3s]` sees `vrate = 0` at `lo = 7s` → stays `Ground`).
   - `t = 11s`: `alt = 10, speed = 25, vrate = 0` (stays `Ground`).
   - `t = 20s`: `alt = 80, speed = 34, vrate = 600` (stays `Ground`).
   - `t = 21s`: `alt = 150, speed = 35, vrate = 700` (stays `Ground`).
   - `t = 23s`: `alt = 300, speed = 35, vrate = 800` → `check_guard::<Climb>` mints `Some(GuardProof)` (`rho = 30.0`), transitioning `Monitor<Ground> -> Monitor<Climb>` (`t_enter = 23s`).
   - **Go-around:** Starting in `Monitor<Approach>` (`t = 0s: alt = 1500, speed = 150, vrate = -700`), feeding `vrate = 400, 500, 600` at `t = 5s, 6s, 7s` mints `GuardProof<Approach, Climb>` (`rho = 100.0`) at `t = 7s` with `TransitionKind::Recovery`.

<details><summary>Hint 1 — nudge</summary>

Put `fn guard() -> Formula;` and `const KIND: TransitionKind;` on `CanTransitionTo<Next>`. Keep `GuardProof`'s fields private inside the module that defines `Monitor`. Inside `check_guard::<Next>(&self, at: Timestamp) -> Option<GuardProof<S, Next>>`, evaluate `<S as CanTransitionTo<Next>>::guard()` at `(at, self.core.t_enter)` and only return `Some(GuardProof { ... })` when `rho >= 0.0`. Notice how reading `&self` finishes completely inside `check_guard`, returning an owned `Copy`/`Sized` proof value so `self` is immediately free to move into `self.transition(proof)`!

</details>

<details><summary>Hint 2 — API pointers</summary>

- Fully qualified trait syntax `<S as CanTransitionTo<Next>>::guard()` (Book ch. 19.3)
- `PhantomData<fn() -> (From, To)>` inside `GuardProof<From, To>`
- Note `GuardProof` carries `at: Timestamp` and `rho: f64` — so `transition(self, proof: GuardProof<S, Next>)` doesn't even need a separate `at` argument and logs the exact `rho`!

</details>

<details><summary>Hint 3 — shape</summary>

```rust
pub struct GuardProof<From, To> {
    at: Timestamp,
    rho: f64,
    _edge: std::marker::PhantomData<fn() -> (From, To)>,
}

pub trait CanTransitionTo<Next: PhaseState>: PhaseState {
    const KIND: TransitionKind;
    fn guard() -> Formula;
}

impl<S: PhaseState> Monitor<S> {
    pub fn check_guard<Next: PhaseState>(&self, at: Timestamp) -> Option<GuardProof<S, Next>>
    where
        S: CanTransitionTo<Next>,

    pub fn transition<Next: PhaseState>(self, proof: GuardProof<S, Next>) -> Monitor<Next>
    where
        S: CanTransitionTo<Next>,
}
```

</details>

---

## Milestone 4 — Strong vs. Weak Implication & Vacuity Tracking

**Goal:** Add `RuleStrength::{Weak, Strong}`, `VacuityBadge::{ActiveOk, TestedOk, ArmedVacuous}`, and `VacuityTracker` inside `MonitorCore` so coverage persists as ownership moves across `Monitor<Ground>` → `Monitor<Climb>` → `Monitor<Cruise>`.

**Design questions**
1. Because `Monitor<S>` moves `MonitorCore` into `Monitor<Next>` during `transition`, where must `VacuityTracker` live so an antecedent hit in `Climb` isn't wiped if the aircraft executes `Climb -> Cruise -> Approach -> Climb` (or inspected after leaving `Climb`)?
2. Why does keying `VacuityTracker` by `(PhaseId, String)` work cleanly across both `TUTORIAL.md` and `TUTORIAL-TYPESTATE.md`? Could a typestate version keep a separate typed field per phase on `MonitorCore` instead — what would that cost when iterating over all vacuity records?
3. Explain why `high-alt-overspeed` (`Weak`) staying `ArmedVacuous` at `12_000 ft` is acceptable, while `terminal-speed-cap` (`Strong`) staying `ArmedVacuous` in `Climb` is flagged.

**Definition of done**
Verify the three vacuity scenarios on `Monitor<Climb>` / `Monitor<Cruise>` (matching `TUTORIAL.md` M4):
1. `Monitor<Climb>` at `alt = 5_000, speed = 220, vrate = 1000` → `terminal-speed-cap` reports `VacuityBadge::ActiveOk { hits: 1 }`; next tick at `alt = 10_500, speed = 280, vrate = 1000` → `VacuityBadge::TestedOk { hits: 1 }`.
2. `Monitor<Climb>` starting directly at `alt = 12_000, speed = 280, vrate = 1000` → `terminal-speed-cap` reports `VacuityBadge::ArmedVacuous`, and `vacuous_strong_rules()` returns `[(PhaseId::Climb, "terminal-speed-cap")]`.
3. `Monitor<Cruise>` at `alt = 12_000, speed = 320, vrate = 0` → `high-alt-overspeed` reports `VacuityBadge::ArmedVacuous`, and `vacuous_strong_rules()` is **empty**.

<details><summary>Hint 1 — nudge</summary>

Put `pub vacuity: VacuityTracker` inside `MonitorCore`. When `Monitor<S>` evaluates `S::policy()` after handling transitions, walk any `Implies` nodes inside satisfied rules (via `inspect_implications(formula, &self.core.history, frame.t, self.core.t_enter)`) and update `self.core.vacuity` keyed by `(S::ID, rule.id)`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `BTreeMap<(PhaseId, String), RuleVacuity>` for deterministic output order
- `PhaseState::ID` gives the runtime `PhaseId` tag inside generic `Monitor<S>` code without switching on `FlightMonitor`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhaseId { Ground, Climb, Cruise, Approach }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleStrength { Weak, Strong }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VacuityBadge {
    ActiveOk { hits: u64 },
    TestedOk { hits: u64 },
    ArmedVacuous,
}

#[derive(Clone, Debug, Default)]
pub struct VacuityTracker { /* BTreeMap<(PhaseId, String), RuleVacuity> */ }
```

</details>

---

## Milestone 5 — Active Obligations (`session_next`) & Typed Exit Enforcement

**Goal:** Add `ObligationSpec`s to `PhaseState`, track live countdowns in `MonitorCore`, and enforce `OnExit` settlement **structurally inside `Monitor<S>::transition`**.

**Design questions**
1. In the runtime enum edition, you had to remember to call `settle_obligations` inside `PolicyEngine::step` whenever `self.phase` changed. In the typestate edition, `Monitor<S>::transition::<Next>(self, proof)` is the **only** way to change `S` to `Next` (and `<S as CanTransitionTo<Next>>::KIND` is statically known!). Explain why putting obligation settlement inside `transition` makes "forgetting to settle obligations on state change" structurally impossible.
2. When evaluating an armed obligation's `require` formula (`Historically[0, W](...)`), why must you pass `ob.armed_at` instead of `self.core.t_enter`?
3. When `frame.t == ob.expires_at` and `require` becomes satisfied on that exact tick, which check runs first (`Fulfilled` vs `Expired`), and why?

**Definition of done**
Verify all four obligation outcomes on `Monitor<Cruise>` and `Monitor<Approach>` (identical numbers to `TUTORIAL.md` M5):
1. **`cruise-stabilize` `Fulfilled`:** `Monitor<Cruise>` (`t_enter = 0s`), `t = 10s: vrate = 500` (arms `expires_at = 18s`, `Pending { remaining: 8s }`), `t = 12s: vrate = 100` (`Pending { remaining: 6s }`), `t = 13s: vrate = 100` (`Pending { remaining: 5s }`), `t = 14s: vrate = 50` → **`Fulfilled` at `t = 14s`**.
2. **`cruise-stabilize` `Expired`:** same trigger at `t = 10s`, keep `vrate = 450` through `t = 18s` → **`Expired` at `t = 18s`**.
3. **`stabilize-sink-rate` `Cancelled` on `Recovery` (`Approach -> Climb`):**
   - `Monitor<Approach>` (`t_enter = 0s`): `t = 10s: alt = 1_500, speed = 150, vrate = -1_700` (arms `expires_at = 16s`).
   - `t = 11s, 12s, 13s`: `vrate = 500`. At `t = 13s`, `check_guard::<Climb>(13s)` succeeds (`Recovery`), so `transition` settles `stabilize-sink-rate` via `CancelOnRecoveryElseBreach` as **`Cancelled`**.
4. **`stabilize-sink-rate` `BreachedOnExit` on `Nominal` exit (`Approach -> Ground`):**
   - `Monitor<Approach>` (`t_enter = 0s`): `t = 10s: alt = 30, speed = 40, vrate = -1_700` (arms); `t = 11s, 12s, 13s`: `alt = 20, 10, 0`, `speed = 35, 30, 25`, `vrate = -1_600`.
   - At `t = 13s`, `check_guard::<Ground>(13s)` succeeds (`Nominal`), so `transition` settles `stabilize-sink-rate` as **`BreachedOnExit`**.

<details><summary>Hint 1 — nudge</summary>

Inside `Monitor<S>::transition<Next>(mut self, proof: GuardProof<S, Next>) -> Monitor<Next>`:
1. Drain pending obligations belonging to `S` from `self.core.pending_obligations`.
2. Inspect `<S as CanTransitionTo<Next>>::KIND` (`Nominal` vs `Recovery`) against each obligation's `on_exit` to push `Cancelled` or `BreachedOnExit` into `self.core.settled_obligations`.
3. Update `self.core.t_enter = proof.at`, log the transition, and construct `Monitor::<Next> { core: self.core, _state: PhantomData }`.
Then during `Monitor<S>::eval_current(&mut self, frame)` (called after transitions settle), tick `pending_obligations` (`require` at `ob.armed_at`, then `>= expires_at`) and check `trigger` for any inactive `ObligationSpec` in `S::policy()`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `std::mem::take(&mut self.core.pending_obligations)` inside `transition`
- `Duration::saturating_sub` for live `Pending { remaining }` snapshots in `StepReport`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnExit { Cancel, Breach, CancelOnRecoveryElseBreach }

#[derive(Clone, Debug)]
pub struct ObligationSpec {
    pub id: String,
    pub trigger: Formula,
    pub require: Formula,
    pub deadline: Duration,
    pub on_exit: OnExit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObligationStatus {
    Pending { remaining: Duration },
    Fulfilled,
    Expired,
    Cancelled,
    BreachedOnExit,
}
```

</details>

---

## Milestone 6 — Exhaustive Static Schema Audit & `sorry` Assumptions

**Goal:** Implement `audit_protocol(known_channels: &[&str], strict: bool) -> Result<AuditReport, AuditError>` across all 4 `PhaseState` types and all 5 `CanTransitionTo` edges before any trace runs.

**Design questions**
1. In `TUTORIAL.md`, `audit` iterated over `engine.policies.values()` and `engine.transitions`. Here, phases and edges are **types** (`Ground`, `Climb`, `Cruise`, `Approach`) and **trait impls** (`Ground: CanTransitionTo<Climb>`), which Rust cannot iterate over with a `for` loop! How do you gather every `S::policy()` and `<From as CanTransitionTo<To>>::guard()` cleanly without missing one when a new phase is added?
2. Notice: `audit_protocol` doesn't even need a `Monitor` instance! Why is running schema + `sorry` verification as a pure static function of the protocol spec faithful to LeanFM?
3. If you add an extra test policy helper referencing `"ias"`, how does `audit_policies` pinpoint the exact `(PhaseId, rule_id)` and unobservable channel name before a single `SampleFrame` is ever constructed?

**Definition of done**
Verify all three audit cases:
1. `audit_protocol(&["alt", "speed", "vrate", "target_alt"], false)` returns `Ok(report)` with `assumptions.len() == 2` (`"gs-not-ias"` and `"tailwind-margin"`).
2. `audit_protocol(&["alt", "speed", "vrate", "target_alt"], true)` returns `Err(AuditError::UnprovenAssumptions(...))` containing both IDs.
3. Auditing a policy set with an injected rule or guard referencing `"ias"` (when `"ias"` is absent from `known_channels`) fails even with `strict = false`, returning `Err(AuditError::UnobservableSignals(...))` naming `"ias"` and its location.

<details><summary>Hint 1 — nudge</summary>

Separate `audit_specs(policies: &[(PhaseId, Policy)], guards: &[(&str, Formula)], known_channels: &[&str], strict: bool)` from `default_protocol_specs()` (which gathers `(Ground::ID, Ground::policy())`, …, and the 5 `<From as CanTransitionTo<To>>::guard()` edges). That way `audit_protocol` checks the real typestate policies and edges, while unit tests can also pass modified specs into `audit_specs` to test `"ias"` rejection!

</details>

<details><summary>Hint 2 — API pointers</summary>

- `BTreeSet<String>` for deterministic `observable_signals`
- `std::fmt::Display` and `std::error::Error` on `AuditError`
- Recursive `collect_channels(formula: &Formula, out: &mut BTreeSet<String>)`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
pub fn default_protocol_specs() -> (Vec<(PhaseId, Policy)>, Vec<(&'static str, Formula)>)

pub fn audit_specs(
    policies: &[(PhaseId, Policy)],
    guards: &[(&str, Formula)],
    known_channels: &[&str],
    strict: bool,
) -> Result<AuditReport, AuditError>

pub fn audit_protocol(known_channels: &[&str], strict: bool) -> Result<AuditReport, AuditError>
```

</details>

---

## Milestone 7 — Fork/Join Dynamic Child Sessions as Nested Typestate (`Epoch<State>`)

**Goal:** Model `TargetAltEpoch` itself with typestate! Encode active vs. terminal lifecycles as `Epoch<Tracking>` → `Epoch<Captured>` | `Epoch<Superseded>` | `Epoch<Expired>`, stored inside `MonitorCore` via an enum slot (`Option<Epoch<Tracking>>` + `Vec<EpochOutcome>`), so a retired child epoch **cannot** accept new samples at compile time.

**Design questions**
1. Notice the symmetry with Milestone 2: `Monitor<S>` had 4 cyclic states (`Ground` ↔ `Climb` …) needing an `enum FlightMonitor` wrapper. `Epoch<State>` is an **acyclic lifecycle DAG** (`Tracking` branches once to `Captured`, `Superseded`, or `Expired`, and never returns!). Why is `Option<Epoch<Tracking>>` inside `MonitorCore` even simpler than `FlightMonitor`?
2. Show how `Epoch<Tracking>` can offer `step(self, history: &History, frame: &SampleFrame) -> EpochStep` where `EpochStep` is either `StillTracking(Epoch<Tracking>, Vec<(String, RuleEval)>)` or `Finished(EpochOutcome)` — and `supersede(self, at: Timestamp) -> Epoch<Superseded>`. Why does moving `self` prevent calling `step` on an already-retired epoch?
3. Look at the `200.0 ft` deadband and `last_target_ft: Option<f64>`: when an `Epoch<Tracking>` retires into `Epoch<Captured>`, why must `MonitorCore` still remember `last_target_ft = Some(5_000.0)`?

**Definition of done**
1. **Compile-time lifecycle safety:** Once `epoch` becomes `Epoch<Captured>`, `Epoch<Superseded>`, or `Epoch<Expired>`, there is no `.step(...)` method on those types (fails to compile if called).
2. **All three dynamic epoch endings (identical numbers to `TUTORIAL.md` M7):**
   - **Captured:** `t = 0s: alt = 3_000, vrate = 1_000, target_alt = 5_000` forks `Epoch<Tracking>` (`Climb`, `horizon = 30s`); `t = 4s: alt = 4_200, vrate = 1_000, target_alt = 5_000` (`mcp-direction` = `Satisfied(1100.0)`); `t = 12s: alt = 4_900, vrate = 300, target_alt = 5_000` → transitions `Epoch<Tracking> -> Epoch<Captured>` at `t = 12s`! Holding `target_alt = 5_000` at `t = 15s` does **not** spawn a duplicate epoch.
   - **Superseded:** `t = 0s: alt = 3_000, vrate = 1_000, target_alt = 5_000` (Epoch #1); `t = 5s: alt = 3_800, vrate = 800, target_alt = 8_000` → Epoch #1 transitions via `.supersede(5s)` to `Epoch<Superseded>`, and Epoch #2 (`Epoch<Tracking>`, `target = 8_000`, `gap = 4_200`, `horizon = 52s`, `t_enter = 5s`) forks immediately (`mcp-direction` = `WarmingUp` at `t = 5s`).
   - **Expired:** `t = 0s: alt = 3_000, vrate = 200, target_alt = 5_000` (`horizon = 30s`); `t = 30s: alt = 4_500, vrate = 150, target_alt = 5_000` → transitions `Epoch<Tracking> -> Epoch<Expired>` at `t = 30s`.

<details><summary>Hint 1 — nudge</summary>

Define marker structs `Tracking`, `Captured`, `Superseded`, `Expired` (no cyclic transitions — `Tracking` only moves forward to the 3 terminal types). Only `impl Epoch<Tracking>` has `fork(...)`, `step(...)`, and `supersede(...)`. Terminal wrappers (`Epoch<Captured>`, `Epoch<Superseded>`, `Epoch<Expired>`) share an `into_outcome(self) -> EpochOutcome` method (or a `TerminalEpoch` trait) so `MonitorCore` archives them cleanly into `Vec<EpochOutcome>`. Inside `MonitorCore::step_epoch(&mut self, frame: &SampleFrame)`, take ownership of `self.active_epoch.take()` so you can move `Epoch<Tracking>` through `.supersede(...)` or `.step(...)` without fighting `&mut` borrows!

</details>

<details><summary>Hint 2 — API pointers</summary>

- `Option::take()` moves `Epoch<Tracking>` out of `&mut MonitorCore` cleanly, letting you call consuming typestate methods and optionally put it back
- `Option::is_none_or` for the `200.0` ft deadband check against `last_target_ft`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
pub struct Tracking;
pub struct Captured;
pub struct Superseded;
pub struct Expired;

pub struct Epoch<S> {
    core: EpochData,
    _state: std::marker::PhantomData<fn() -> S>,
}

pub enum EpochStep {
    Active(Epoch<Tracking>, Vec<(String, RuleEval)>),
    Captured(Epoch<Captured>),
    Expired(Epoch<Expired>),
}

impl Epoch<Tracking> {
    pub fn fork(id: u64, alt_now: f64, target_ft: f64, at: Timestamp) -> Self
    pub fn supersede(self, at: Timestamp) -> Epoch<Superseded>
    pub fn step(self, history: &History, frame: &SampleFrame) -> EpochStep
}
```

</details>

---

## Milestone 8 — Conformance Replay (`session_conform`) & Observed Jump Detection

**Goal:** Implement `FlightMonitor::conform(self, frames: &[SampleFrame]) -> ConformanceReport`, verifying all four replay scenarios and contrasting compile-time protocol guarantees with externally observed `reported_phase` jumps.

**Design questions**
1. In your typestate engine, it is **impossible** for `FlightMonitor::step` itself to jump from `Ground` to `Cruise` because `Ground: CanTransitionTo<Cruise>` does not exist. Why, then, does `conform` *still* need an `anomalous_jumps: Vec<AnomalousJump>` check over `"reported_phase"`? (Hint: whose behavior is `FlightMonitor` auditing when replaying an ADS-B/telemetry log — Rust's compiler, or the remote aircraft?)
2. Notice how you can define `fn is_legal_edge(from: PhaseId, to: PhaseId) -> bool` directly by matching the same edges that implement `CanTransitionTo` — or via a trait/macro so the compile-time graph and runtime conformance oracle can never drift apart.
3. Why does `FlightMonitor::conform(self, ...)` return `ConformanceReport` instead of `(Self, ConformanceReport)` (or both)? Think about whether a caller replays once to grade a flight vs. continuing live monitoring afterward.

**Definition of done**
All four end-to-end replay scenarios pass assertions (identical to `TUTORIAL.md` M8):
1. **Nominal flight (`Ground -> Climb -> Cruise -> Approach -> Ground`) with `target_alt` capture:**
   - `verdict == ConformanceVerdict::Conforming`, `visited_phases == [Ground, Climb, Cruise, Approach, Ground]`.
2. **Vacuous-strong flight (starts in `FlightMonitor::climb()`, `alt = 12_000` into `Cruise`):**
   - `verdict == ConformanceVerdict::ConformingWithVacuousStrong` (`terminal-speed-cap` has `hits == 0`).
3. **Overspeed violation with exact witness:**
   - During `Climb` at `t = 25s`, `alt = 6_000, speed = 268, vrate = 1_000` → `verdict == ConformanceVerdict::NonConforming`, `first_counterexample == Some(Counterexample { at: 25s, scope: Scope::Phase(PhaseId::Climb), rule_id: "terminal-speed-cap", rho: Some(-18.0) })`.
4. **Anomalous jump via `reported_phase`:**
   - Frame 1: `reported_phase = 0.0` (`Ground`); Frame 2: `reported_phase = 2.0` (`Cruise`) → `anomalous_jumps` records `Ground -> Cruise`, `verdict == ConformanceVerdict::NonConforming`.

<details><summary>Hint 1 — nudge</summary>

`FlightMonitor::conform(mut self, frames: &[SampleFrame]) -> ConformanceReport` loops over `frames`, doing `let (next, report) = self.step(frame.clone()); self = next;` on each frame. Track `prev_reported: Option<PhaseId>` from `frame.channels.get("reported_phase")` and flag `(prev, curr)` whenever `prev != curr && !is_legal_edge(prev, curr)`. Record `first_counterexample` on the earliest `Violated(rho)`, `Expired`/`BreachedOnExit` obligation, or `AnomalousJump`. At the end, extract `MonitorCore` from whichever `FlightMonitor` variant is active to gather `transitions`, `settled_obligations`, `archived_epochs`, and `vacuity`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `let (next, report) = self.step(...)` works smoothly when `conform` takes `mut self` (moving out of `self` and immediately reassigning `self = next`)
- Add a helper `FlightMonitor::into_core(self) -> MonitorCore` to extract the final `MonitorCore` uniformly across all 4 variants

</details>

<details><summary>Hint 3 — shape</summary>

```rust
impl FlightMonitor {
    pub fn conform(mut self, frames: &[SampleFrame]) -> ConformanceReport
    pub fn into_core(self) -> MonitorCore
}
```

(`ConformanceVerdict`, `Scope`, `Counterexample`, `AnomalousJump`, and `ConformanceReport` share the exact same struct/enum shape as [`TUTORIAL.md`](TUTORIAL.md) Milestone 8, using `PhaseId` instead of `Phase`.)

</details>

---

## Compiler errors you'll probably meet (typestate edition)

- **E0392 — type parameter `S` is never used.**
  Happens the moment you write `pub struct Monitor<S> { core: MonitorCore }`. Add `_state: PhantomData<fn() -> S>` (prefer `fn() -> S` over bare `S` so the compiler knows `Monitor<S>` does not own or drop a value of type `S`).
- **E0277 — the trait bound `Ground: CanTransitionTo<Cruise>` is not satisfied.**
  Celebrate this error! That is LeanFM's protocol checker running inside `rustc`, rejecting an illegal edge at compile time.
- **E0382 — use of moved value: `monitor`.**
  Happens when you call `monitor.transition::<Climb>(proof)` and then try to call `monitor.check_guard(...)` or read `monitor` again on the next line. Move-consuming transitions prevent aliasing a stale phase handle.
- **E0308 — `match` arms have incompatible types (expected `Monitor<Ground>`, found `Monitor<Climb>`).**
  Happens when you try to `match` inside a single function and return `Monitor<Ground>` from one arm and `Monitor<Climb>` from another. Wrap both arms in `FlightMonitor::Ground(...)` / `FlightMonitor::Climb(...)` — that's the exact job of the existential enum wrapper.
- **E0505 / E0502 — cannot move out of `self` because it is borrowed (calling `check_guard` then `transition`).**
  If `GuardProof` accidentally carried a `&'a Timestamp` or borrowed `&self`, you couldn't pass it into `self.transition(proof)` because `self` is still borrowed by the proof! Keeping `GuardProof<From, To>` 100% owned (`Copy` values `Timestamp`, `f64`, plus `PhantomData`) fixes it.
- **E0446 / private-in-public — trait `sealed::Sealed` is private when `PhaseState` is `pub`.**
  Rust *allows* `pub trait PhaseState: sealed::Sealed` as long as `mod sealed { pub trait Sealed {} }` makes `Sealed` **`pub` inside a private module** `mod sealed`! Making `trait Sealed` non-`pub` inside `mod sealed` triggers visibility errors; `pub trait` inside private `mod sealed` is the standard Rust sealed-trait idiom.

---

## Runtime Enum vs. Compile-Time Typestate — Side by Side

| Dimension | Runtime Enum ([`TUTORIAL.md`](TUTORIAL.md)) | Compile-Time Typestate (`TUTORIAL-TYPESTATE.md`) |
|---|---|---|
| **Where protocol edges are checked** | At runtime when constructing / stepping `PolicyEngine` | At compile time via `S: CanTransitionTo<Next>` trait bounds |
| **Guarding transitions with STL** | `step` reads `Transition.guard` and branches on `rho >= 0` | `check_guard` mints an unforgeable `GuardProof<S, Next>` consumed by `transition` |
| **State-exclusive methods** | Must panic or return `Option`/`Result` if called in wrong phase | Inherent `impl Monitor<Approach> { fn go_around(self, ...) }` doesn't even exist on other phases |
| **Dynamic / JSON policy loading** | Easy — rules and edges are plain data in `HashMap`/`Vec` | Hard — new states or edges require recompiling types and traits |
| **Runtime sample loop (`for f in trace`)** | Native — `&mut PolicyEngine` keeps one type across iterations | Requires an existential wrapper (`enum FlightMonitor`) at the loop boundary |
| **Boilerplate for N states** | Compact data table (`4` arms, `5` structs) | Higher per-state trait + wrapper dispatch boilerplate (`FlightMonitor` arms, `CanTransitionTo` impls) |
| **When to use in real Rust** | User-editable policy files, live reload (`adsbrust` Policy Studio) | Fixed safety/protocol kernels, embedded flight modes, typed SDK builders, child session lifecycles (`Epoch<Tracking>`) |

---

## Stretch goals

1. **Automated `compile_fail` doctests:** Move your typestate core into `src/lib.rs` and write two `` ```compile_fail `` doctests proving `Monitor::<Ground>::new(...).transition::<Cruise>(...)` and calling `.step(...)` on `Epoch<Captured>` fail to compile — verified automatically every time you run `cargo test -p x_stl_leanfm --doc`!
2. **Generate the protocol graph with `macro_rules!`:** Write a small declarative macro `define_protocol! { edges: [ Ground => Climb (Nominal), ... ] }` that generates the `CanTransitionTo` trait impls **and** `FlightMonitor::step` / `is_legal_edge` dispatch from one source of truth so compile-time edges and runtime jump checks can never drift.
3. **Bounded `History` eviction:** Compute `max_past_horizon` across all `PhaseState::policy()` + `CanTransitionTo::guard()` formulas once at startup and prune frames older than `now - max_past_horizon` (keeping one ZOH anchor frame at or before `lo`).
