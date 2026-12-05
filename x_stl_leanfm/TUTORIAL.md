# x_stl_leanfm — State-Driven STL Policy Switching (Runtime Enum Edition)

> **Two companion tutorials, one domain:**
> - **This guide (`TUTORIAL.md`)** builds the monitor around a **runtime `enum` automaton** (`PolicyEngine`), where states and policy tables are ordinary data you can inspect, reconfigure, or load dynamically.
> - **Companion ([`TUTORIAL-TYPESTATE.md`](TUTORIAL-TYPESTATE.md))** builds the exact same Miniature Flight Phases monitor around **compile-time phantom-type typestates** (`Monitor<Ground>`, `Monitor<Climb>`, …), where illegal transitions do not compile.
>
> You can build this tutorial straight in `src/main.rs` (driven by `cargo test -p x_stl_leanfm`), or put Milestone 1's shared STL core in `src/stl.rs` and run both editions side by side as `src/bin/runtime.rs` and `src/bin/typestate.rs`.

---

## What you'll build

A **`std`-only**, zero-dependency online Signal Temporal Logic (STL) monitor coupled to a LeanFM-inspired protocol state machine over **Miniature Flight Phases** (`Ground` → `Climb` → `Cruise` → `Approach` → `Ground`, plus `Approach` → `Climb` go-around recovery).

The earlier STL crates in this workspace each evaluate **one static formula over one flat trace**:
- `x_stl_ast_demo` — closed `enum Formula`, `Timestamp(Duration)`, zero-order hold (ZOH).
- `x_stl_blind` — past-time operators (`Historically`, `Once`, `Since`).
- `x_stl_horizon_dichotomy` — `Option<f64>` as decidability across a data wavefront `now`.

Real reactive systems rarely live under one static rule. A rule that makes sense on the ground (`speed <= 35 kt`) is nonsense in cruise; an approach rule (`speed <= 220 kt`) is wrong during high-altitude cruise; and entering a new phase (`Climb`) must **not** fail because a `Historically[0, 4s]` window looked back into samples from `Ground`.

By combining STL with concepts from **LeanFM** (protocol typestates, strong vs. weak implication, live forward obligations, `sorry` assumption tracking, fork/join child sessions, and trace conformance), you will build an engine that:
1. Evaluates past-time STL formulas with zero-order hold and epoch-clamped warm-up (`t_enter`).
2. Switches active STL policies cleanly when STL transition guards fire (debounced with `Historically` hysteresis).
3. Tracks **vacuity** (`ActiveOk`, `TestedOk`, `ArmedVacuous`) so a feature rule (`Strong`) that never got exercised is flagged rather than silently green.
4. Arms and counts down **live obligations** (`Pending` → `Fulfilled` | `Expired` | `Cancelled` | `BreachedOnExit`).
5. Audits every formula against an observable channel schema and flags/rejects unproven `sorry` assumptions.
6. Forks and retires **dynamic child sessions** (`TargetAltEpoch`) alongside the standing flight-phase policy.
7. Replays traces into a `ConformanceReport` with state paths, illegal jump detection, and first counterexamples.

---

## Concepts you'll practice

### Rust Book concepts
- Closed recursive ASTs with `Box<Formula>` — Book ch. 6, ch. 15.1
- Newtype wrappers (`Timestamp(Duration)`) & `Ord`/`Add` — Book ch. 5, ch. 19.3
- Exhaustive `match`, guards, `Option<f64>` with `?` — Book ch. 6.2, ch. 9.2, ch. 18
- Collections (`HashMap`, `BTreeMap`, `BTreeSet`, `VecDeque`) & `entry` API — Book ch. 8
- Custom `Display` / `Error` types — Book ch. 9, ch. 10.2
- Ownership, splitting borrows across structs, iterators — Book ch. 4, ch. 13
- Test-driven milestones (`#[cfg(test)]`, `#[test]`) — Book ch. 11

### LeanFM + STL concepts
- **State-scoped policies (Typestates):** each discrete phase owns a small `Policy` and explicit legal outgoing edges.
- **Same-tick transition-first order:** evaluate outgoing guards *before* evaluating the active policy, so leaving a state never triggers a bogus violation on the exit tick.
- **Epoch clamping (`t_enter`):** past-time windows `[t - W, t]` are clamped to `t_enter`; before `t_enter + W`, windowed operators return `None` (`WarmingUp`).
- **Hysteresis via STL:** debouncing sensor chatter with `Historically[0, W](...)` transition guards instead of ad-hoc counters.
- **Strong vs. Weak implication:** keeping `Implies` first-class in the AST so vacuous safety passes (`Weak`) stay green while unexercised feature rules (`Strong`) stand out.
- **Active obligations (`session_next`):** trigger → deadline countdown → fulfillment / expiry / exit settlement.
- **Observability & `sorry` audits:** failing fast on missing signals and making proxy assumptions explicit (`strict` vs. non-strict).
- **Fork/join child sessions:** parameterized sub-policies (`TargetAltEpoch`) with independent lifecycles (`Captured`, `Superseded`, `Expired`).
- **Conformance replay (`session_conform`):** deterministic trace audit with counterexample witnesses and illegal transition detection.

---

## Ground rules

- **No external crates.** Keep `[dependencies]` empty (`std`-only).
- **Empty `src/main.rs` means you drive.** Write your code in `src/` and verify every milestone with `cargo test -p x_stl_leanfm` (plus a small `main()` runner if you want pretty CLI trace output).
- **Fight for 20+ minutes before opening hints.**
  - **Hint 1 — nudge:** conceptual direction only.
  - **Hint 2 — API pointers:** which `std` types/methods to look up.
  - **Hint 3 — shape:** struct/enum shapes and function signatures only — never function bodies.
- **Never skip the boundary math.** Every milestone's Definition of Done gives concrete timestamps and expected robustness values. Check them with `assert!`/`assert_eq!`.

---

## The Miniature Flight Phases Contract

Keep these exact channel names, thresholds, states, and semantics across all 8 milestones (and when comparing with `TUTORIAL-TYPESTATE.md`).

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

Any other pair (such as `Ground -> Cruise` or `Climb -> Ground`) is **forbidden** (`AnomalousJump`).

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
- **Horizon (seconds):** `((gap / 1000.0) * 10.0 + 10.0).clamp(15.0, 120.0).round() as u64`, where `gap = delta.abs()`. (Example: a `2_000 ft` step yields `30s`; `4_200 ft` yields `52s`; `500 ft` clamps to `15s`.)
- **Generated child rules & obligation:**
  - `Climb`: rule `mcp-direction` (`Weak`): `Historically[0, 4s](vrate > -100.0)` + immediate obligation `mcp-capture` requiring `alt >= target - 200.0 && alt <= target + 200.0` within `horizon`.
  - `Descend`: rule `mcp-direction` (`Weak`): `Historically[0, 4s](vrate < 100.0)` + immediate obligation `mcp-capture` requiring `alt >= target - 200.0 && alt <= target + 200.0` within `horizon`.
  - `Hold`: rule `mcp-hold` (`Weak`): `Historically[0, 6s](alt >= target - 200.0 && alt <= target + 200.0)`.
- **Lifecycle:** `Active` → `Captured` | `Superseded` | `Expired`.

### STL Quantitative Semantics & Clamping Rules
- `Gt` / `Ge`: `v - threshold`; `Lt` / `Le`: `threshold - v`. Satisfied iff `rho >= 0.0` (violated iff `rho < 0.0`).
- `Not(f)`: `-rho(f)`
- `And(fs)`: minimum over children (`f64::INFINITY` if empty)
- `Or(fs)`: maximum over children (`f64::NEG_INFINITY` if empty)
- `Implies(ante, cons)`: `(-rho(ante)).max(rho(cons))` *(kept as a distinct AST variant so M4 can inspect `ante` directly)*
- `Historically { window: W, child }` / `Once { window: W, child }` at `(t, epoch_start)`:
  - If `t < epoch_start + W`, return `None` (`WarmingUp`).
  - Otherwise let `lo = t - W` (`>= epoch_start`). Evaluate `child` at `lo` (via ZOH) **and** at every recorded sample timestamp `s` with `lo <= s <= t`. Fold with `min` (`Historically`) or `max` (`Once`). Any `None` propagates via `?`.

---

## Milestone 1 — Minimal Past-Time STL Core

**Goal:** Build the time types, rolling trace history with zero-order hold (ZOH) lookup, the closed `Formula` AST (with explicit `Implies`, `Historically`, and `Once`), and `eval_at(&Formula, &History, t, epoch_start) -> Option<f64>`.

**Design questions**
1. Why wrap `Duration` in a `Timestamp(Duration)` newtype instead of using `Duration` directly everywhere? What illegal operations does `Timestamp` stop from compiling (`t1 + t2` vs `t + window`)?
2. Why does evaluating `Historically[0, W](phi)` at `(t, epoch_start)` **have** to evaluate `phi` at `lo = t - W` in addition to the sample timestamps strictly inside `(lo, t]`? Walk through what goes wrong if `speed` was `40.0` at `t = 0s`, changed to `20.0` at `t = 2s`, and you evaluate `Historically[0, 3s](speed <= 35.0)` at `t = 4s`.
3. Why return `Option<f64>` instead of returning `f64::NEG_INFINITY` or `f64::INFINITY` when `t < epoch_start + W` or a channel has no sample yet?
4. Why keep `Implies(Box<Formula>, Box<Formula>)` as its own enum variant instead of immediately rewriting `implies(a, b)` into `Or(Not(a), b)`?

**Definition of done**
Your unit tests pass for all four checks below:
1. **Atom & boolean connectives:** With frame `t = 0s: { alt: 4_000.0, speed: 220.0 }`,
   - `alt < 10_000.0` evaluates to `Some(6_000.0)`
   - `speed <= 250.0` evaluates to `Some(30.0)`
   - `Implies(alt < 10_000.0, speed <= 250.0)` evaluates to `Some(30.0)` (because `max(-6_000.0, 30.0) == 30.0`).
2. **ZOH boundary at `lo = t - W`:** Trace has `t = 0s: { speed: 40.0 }` and `t = 2s: { speed: 20.0 }`. With `epoch_start = 0s`, `Historically[0, 3s](speed <= 35.0)` at `t = 4s` (`lo = 1s`):
   - At `lo = 1s`, ZOH holds `40.0` → slack `-5.0`.
   - At `s = 2s`, `20.0` → slack `+15.0`.
   - Result MUST be `Some(-5.0)` (violated), **not** `Some(15.0)`!
3. **No-sample gap inside `[lo, t]`:** Trace has only `t = 0s: { speed: 20.0 }`. At `t = 4s` (`lo = 1s`, `epoch_start = 0s`), `Historically[0, 3s](speed <= 35.0)` evaluates `lo = 1s` and yields `Some(15.0)`.
4. **Epoch warm-up (`t < epoch_start + W`):** With the same `t = 0s, 2s, 4s` samples, if `epoch_start = 2s`, evaluating `Historically[0, 3s](speed <= 35.0)` at `t = 4s` MUST return `None` (`4s < 2s + 3s`), and at `t = 5s` (`5s >= 2s + 3s`, `lo = 2s`) MUST return `Some(15.0)`.
5. **Missing channel:** Evaluating `Atom("target_alt", ...)` when `"target_alt"` has no sample at or before `t` returns `None`.

<details><summary>Hint 1 — nudge</summary>

Start with the data timeline: a `SampleFrame` holds a timestamp and a map of channel values (`String -> f64`), and `History` stores frames in non-decreasing timestamp order. For ZOH at query time `q`, find the latest frame at or before `q` and read that channel's value. For windowed operators (`Historically`/`Once`), first guard against `t < epoch_start + W`, then build the iterator of query times consisting of `lo = t - W` followed by every frame timestamp in `[lo, t]`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `std::time::Duration` (`Duration::from_secs`, `checked_sub`, `saturating_sub`)
- `std::ops::Add<Duration>` and `std::ops::Sub<Duration>` for `Timestamp`
- `slice::partition_point(|f| f.t <= q)` for O(log n) ZOH lookup on sorted frames
- `Option::ok_or` / `?` inside recursive `eval_at` so any `None` short-circuits a whole `And`/`Or`/`Historically`/`Once` fold
- `Iterator::try_fold` (or a simple loop with `?`) over timestamps in `[lo, t]`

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

## Milestone 2 — Runtime Enum State Machine & Policy Switching

**Goal:** Build the runtime `Phase` enum, `Rule`, `Policy`, `Transition`, and `PolicyEngine::step(frame) -> StepReport` using the **M2 instantaneous** guards. Enforce transition-first order and `t_enter` epoch resets on switch.

**Design questions**
1. What breaks on the exact tick an aircraft takes off (`t = 10s: alt = 120, speed = 135, vrate = 900`) if `step` evaluates `Ground`'s policy (`speed <= 35.0`) *before* checking the `Ground -> Climb` transition guard?
2. After switching `Ground -> Climb` at `t_enter = 10s`, why must `Climb`'s `climb-positive-rate` (`Historically[0, 4s](vrate > 200.0)`) receive `epoch_start = t_enter = 10s` rather than `0s`?
3. Look ahead to `StepReport`: how should you represent the three distinct outcomes of evaluating one rule on one tick (`Satisfied(rho)`, `Violated(rho)`, `WarmingUp`)? Why is an explicit `enum RuleEval` cleaner than raw `Option<f64>` in reports?
4. When multiple outgoing transitions leave the same state (later in `Approach`: `Approach -> Ground` and `Approach -> Climb`), what guarantees priority or determinism if two guards ever tie?

**Definition of done**
Script a takeoff sequence starting in `Ground` (`t_enter = 0s`):
- `t = 0s`: `alt = 0, speed = 15, vrate = 0`
  - Remains `Ground`; `ground-taxi-speed` = `Satisfied(20.0)`.
- `t = 5s`: `alt = 0, speed = 28, vrate = 0`
  - Remains `Ground`; `ground-taxi-speed` = `Satisfied(7.0)`.
- `t = 10s`: `alt = 120, speed = 135, vrate = 900`
  - Transition `Ground -> Climb` fires (`t_enter` updates to `10s`)!
  - `ground-taxi-speed` is **not** evaluated (`speed = 135` does **not** report a Ground violation!).
  - `climb-positive-rate` (`Historically[0, 4s]`) reports `WarmingUp` (`10s < 10s + 4s`).
  - `terminal-speed-cap` reports `Satisfied(115.0)`.
- `t = 12s`: `alt = 600, speed = 160, vrate = 1200`
  - Remains `Climb`; `climb-positive-rate` still `WarmingUp`.
- `t = 14s`: `alt = 1200, speed = 180, vrate = 1400`
  - `14s >= 10s + 4s`: `climb-positive-rate` becomes `Satisfied(700.0)` (minimum of `900-200`, `1200-200`, `1400-200` — `t = 5s`'s `vrate = 0` was strictly excluded!).

<details><summary>Hint 1 — nudge</summary>

`PolicyEngine` holds `phase: Phase`, `t_enter: Timestamp`, `history: History`, `policies: HashMap<Phase, Policy>`, and `transitions: Vec<Transition>`. Inside `step(frame)`, record the frame first (setting `t_enter` on the very first frame if uninitialized), then iterate over transitions whose `from == self.phase`. The first guard returning `Some(r)` with `r >= 0.0` updates `self.phase`, resets `self.t_enter = frame.t`, logs the transition, and stops checking guards. Then evaluate every rule in `self.policies[&self.phase]` at `(frame.t, self.t_enter)`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]` on `Phase` so it works cleanly as a `HashMap` or `BTreeMap` key
- `Option<Timestamp>` for initial `t_enter` (or initialize from the first frame in `step`)
- Look up `Iterator::find_map` for finding the first satisfied outgoing transition

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Phase { Ground, Climb, Cruise, Approach }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionKind { Nominal, Recovery }

#[derive(Clone, Debug)]
pub struct Transition {
    pub from: Phase,
    pub to: Phase,
    pub kind: TransitionKind,
    pub guard: Formula,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuleEval {
    WarmingUp,
    Satisfied(f64),
    Violated(f64),
}

pub struct PolicyEngine { /* phase, t_enter, history, policies, transitions, ... */ }

impl PolicyEngine {
    pub fn step(&mut self, frame: SampleFrame) -> StepReport
}
```

</details>

---

## Milestone 3 — Debounced Switching (Hysteresis via STL)

**Goal:** Upgrade all 5 transition guards to the **M3 debounced** `Historically[0, W](...)` formulas and verify that sensor chatter no longer causes premature phase switches, while genuine sustained maneuvers (including `Approach -> Climb` go-around) switch cleanly.

**Design questions**
1. In `adsbrust/examples/common/dynamic_stl.rs`, phase transitions use an imperative poll counter (`PHASE_HYSTERESIS_POLLS = 2`). What does replacing that counter with `Historically[0, W](...)` give you for irregular sample intervals (e.g. `1 Hz` vs `0.2 Hz`)?
2. Look closely at `Ground -> Climb`: during a real takeoff roll, ground speed rises above `35 kt` *before* altitude clears `50 ft`. Why did Milestone 3's contract keep `speed <= 35` during the ground wait or require thinking about `Ground`'s rule vs. takeoff roll? (Think: if you modeled takeoff cleanly, would you add a `TakeoffRoll` phase or relax `Ground` to `alt < 50 && vrate < 200`?)
3. Why must a transition guard's `Historically[0, W]` window also be clamped by `t_enter`? What could happen right after a `GoAround` (`Approach -> Climb`) if `Climb -> Cruise` weren't clamped to the new `t_enter`?

**Definition of done**
Verify both scenarios in tests:
1. **Noisy glitch stays in `Ground`:**
   - `t = 0s`: `alt = 0, speed = 25, vrate = 0` (`Ground`)
   - `t = 10s`: `alt = 60, speed = 30, vrate = 300` (1-tick spike above thresholds — M2 would immediately jump to `Climb`! Under M3, `Historically[0, 3s]` sees `vrate = 0` at `lo = 7s`, guard returns `Some(-250.0)`, stays `Ground`.)
   - `t = 11s`: `alt = 10, speed = 25, vrate = 0` (stays `Ground`, zero transitions recorded).
   - Sustained liftoff:
     - `t = 20s`: `alt = 80, speed = 34, vrate = 600` (stays `Ground`: `lo = 17s` still has `vrate = 0`)
     - `t = 21s`: `alt = 150, speed = 35, vrate = 700` (stays `Ground`: `lo = 18s` still has `vrate = 0`)
     - `t = 23s`: `alt = 300, speed = 35, vrate = 800` (`[20s, 23s]` satisfies `alt > 50 && vrate > 250` everywhere with `rho = 30.0`! Transitions `Ground -> Climb`, `t_enter = 23s`.)
2. **Go-around recovery (`Approach -> Climb`):**
   - Starting in `Approach` at `t_enter = 0s`:
     - `t = 0s`: `alt = 1500, speed = 150, vrate = -700`
     - `t = 5s`: `alt = 1000, speed = 145, vrate = 400` (stays `Approach`)
     - `t = 6s`: `alt = 1050, speed = 150, vrate = 500` (stays `Approach`)
     - `t = 7s`: `alt = 1150, speed = 155, vrate = 600` (`Historically[0, 2s](vrate > 300)` evaluates `[5s, 7s]`, `rho = 100.0` -> transitions `Approach -> Climb` with `TransitionKind::Recovery`, `t_enter = 7s`).

<details><summary>Hint 1 — nudge</summary>

No new engine machinery is needed if Milestone 1 and 2 are right! You are swapping the 5 `Transition.guard` formulas from instantaneous `And(...)` to `Historically { window, child }`. If your M3 chatter test fails immediately at `t = 10s`, check whether `step` forgot to pass `self.t_enter` into `eval_at` for guards, or whether your M1 ZOH check missed `lo = t - W`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- Reuse small constructor functions `atom(...)`, `and(...)`, `historically(secs, child)` so all 5 debounced transition definitions stay readable
- `PolicyEngine::new_in(Phase::Approach, ...)` or feeding a short setup sequence makes testing `Approach -> Climb` clean

</details>

<details><summary>Hint 3 — shape</summary>

```rust
// Builder helper signatures you can use to keep policy definitions crisp:
fn atom(channel: &str, op: Op, threshold: f64) -> Formula
fn and(children: Vec<Formula>) -> Formula
fn or(children: Vec<Formula>) -> Formula
fn implies(ante: Formula, cons: Formula) -> Formula
fn historically(secs: u64, child: Formula) -> Formula
```

</details>

---

## Milestone 4 — Strong vs. Weak Implication (Vacuity Tracking)

**Goal:** Distinguish `RuleStrength::Weak` (safety guarantees) from `RuleStrength::Strong` (features/obligations that must actually be exercised), and track per-rule antecedent hits in a `VacuityTracker` emitting `ActiveOk`, `TestedOk`, or `ArmedVacuous`.

**Design questions**
1. Recall LeanFM's rule of thumb: *"Features need strong implication; security/safety guarantees need weak implication."* Explain why `high-alt-overspeed` (`alt > 25_000 -> speed <= 480`) in a `12_000 ft` flight should be `Weak` (`ArmedVacuous` is fine), whereas `terminal-speed-cap` (`alt < 10_000 -> speed <= 250`) in a `Climb` policy should be `Strong`.
2. What if a rule is violated (`rule_rho < 0.0`) or `WarmingUp` (`None`) on the current tick — should `VacuityTracker` attach a `VacuityBadge` (`ActiveOk`/`TestedOk`/`ArmedVacuous`) or `None`? Why?
3. What if a formula contains `Implies` nested inside `Historically[0, W](Implies(A, B))` instead of at the top level? How can a tiny helper inspect every `Implies` node in a `Formula` without complicating `eval_at`?
4. When a flight leaves `Climb` and later re-enters `Climb` (say after a `GoAround`), should `VacuityTracker` key hits by `(Phase, rule_id)` so historical coverage across the flight is preserved?

**Definition of done**
1. **Active → Tested (`terminal-speed-cap` in `Climb`):**
   - Start in `Climb`:
   - Tick 1 (`alt = 5_000, speed = 220, vrate = 1000`): antecedent `alt < 10_000` is `+5_000 >= 0`, rule is `+30 >= 0` → `VacuityBadge::ActiveOk { hits: 1 }`.
   - Tick 2 (`alt = 10_500, speed = 280, vrate = 1000`): antecedent is `-500 < 0`, rule is `+500 >= 0` → `VacuityBadge::TestedOk { hits: 1 }`!
2. **Never exercised (`terminal-speed-cap` starting above 10,000 ft):**
   - Start in `Climb`, feed `alt = 12_000, speed = 280, vrate = 1000` → `VacuityBadge::ArmedVacuous`.
   - Calling `vacuity.vacuous_strong_rules(&policies)` flags `(Phase::Climb, "terminal-speed-cap")` as an unexercised `Strong` rule!
3. **Safely vacuous (`high-alt-overspeed` in `Cruise` at 12,000 ft):**
   - In `Cruise` with `alt = 12_000, speed = 320, vrate = 0`, `high-alt-overspeed` reports `VacuityBadge::ArmedVacuous`, and `vacuous_strong_rules` does **not** flag it because its strength is `RuleStrength::Weak`.

<details><summary>Hint 1 — nudge</summary>

Keep `eval_at` returning plain `Option<f64>`. Add a separate small inspection helper `inspect_implications(formula, history, t, epoch_start) -> Option<(bool, bool)>` (meaning `(any_antecedent_active, all_vacuous_now)`) that walks the `Formula` tree looking for `Formula::Implies(ante, _cons)` and calls `eval_at(ante, ...)`! Only invoke it when the rule's overall `RuleEval` is `RuleEval::Satisfied(_)`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `HashMap<(Phase, String), RuleVacuity>` (or `BTreeMap<(Phase, String), RuleVacuity>`) for deterministic iteration
- `HashMap::entry(...).or_default()` to increment `samples` and `antecedent_hits`
- Notice `StepReport` can include `vacuity: Option<VacuityBadge>` alongside each rule's `RuleEval`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleStrength { Weak, Strong }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VacuityBadge {
    ActiveOk { hits: u64 },
    TestedOk { hits: u64 },
    ArmedVacuous,
}

#[derive(Clone, Debug, Default)]
pub struct RuleVacuity {
    pub samples: u64,
    pub antecedent_hits: u64,
    pub currently_vacuous: bool,
}

#[derive(Clone, Debug, Default)]
pub struct VacuityTracker {
    records: BTreeMap<(Phase, String), RuleVacuity>,
}
```

</details>

---

## Milestone 5 — Active Obligations (`session_next`)

**Goal:** Add `ObligationSpec`s to states so triggers arm live forward countdowns (`Pending { remaining }` → `Fulfilled` | `Expired`), and enforce `OnExit` settlement when switching out of a state while an obligation is still open.

**Design questions**
1. Why are past-time STL formulas **zero-lag** (immediately decidable once history exists), and why does a rule like *"when `|vrate| > 400`, stabilize within 8 seconds"* still create a forward countdown in the UI/API (`session_next`) even before 8 seconds have passed?
2. When evaluating `require` for an armed obligation (`Historically[0, 2s](|vrate| <= 200)`), should `epoch_start` be the phase's `t_enter` or the obligation's `armed_at`? Trace what happens if `t_enter = 0s`, upset triggers at `t = 10s`, and `vrate` was `0` from `t = 0..9s`!
3. On the exact tick `frame.t == expires_at`, suppose `require` becomes satisfied right on the deadline. Should you check `Fulfilled` **before** `Expired` (LeanFM's *"deadline equality is fulfillment"*), or vice versa?
4. Why does `stabilize-sink-rate` in `Approach` use `CancelOnRecoveryElseBreach`? Compare what happens physically if the pilot executes a `GoAround` (`Approach -> Climb`, `Recovery`) vs. slamming onto the runway (`Approach -> Ground`, `Nominal`) with an unrecovered `-1700 fpm` sink rate.

**Definition of done**
All four obligation outcomes pass unit tests:
1. **Fulfilled (`cruise-stabilize`):**
   - Start in `Cruise` (`t_enter = 0s`).
   - `t = 10s`: `alt = 12_000, speed = 300, vrate = 500` → arms `cruise-stabilize` (`armed_at = 10s`, `expires_at = 18s`, `Pending { remaining: 8s }`).
   - `t = 12s`: `vrate = 100` → `require` (`epoch_start = 10s`, needs `12s`, `lo = 10s` has `500` → not satisfied yet) → `Pending { remaining: 6s }`.
   - `t = 13s`: `vrate = 100` → `[11s, 13s]`, `lo = 11s` still holds ZOH `500` → `Pending { remaining: 5s }`.
   - `t = 14s`: `vrate = 50` → `[12s, 14s]`, ZOH at `lo = 12s` is `100`, `13s` is `100`, `14s` is `50` (all in `[-200, 200]`) → **`Fulfilled` at `t = 14s`!**
2. **Expired (`cruise-stabilize`):**
   - Same trigger at `t = 10s`, keep `vrate = 450` at `t = 14s, 18s` → at `t = 18s`, status becomes **`Expired`**.
3. **Mitigated on `Recovery` (`stabilize-sink-rate`):**
   - Start in `Approach` (`t_enter = 0s`):
   - `t = 10s`: `alt = 1_500, speed = 150, vrate = -1_700` → arms `stabilize-sink-rate` (`expires_at = 16s`).
   - `t = 11s`: `vrate = 500` (`Pending { remaining: 5s }`; `require` has `11s < 10s + 3s` so `WarmingUp`, `GoAround` guard sees `-1700` at `9s`).
   - `t = 12s`: `vrate = 500` (`Pending { remaining: 4s }`).
   - `t = 13s`: `vrate = 500` → transition-first runs `GoAround` (`[11s, 13s]` all `500 > 300`), switching `Approach -> Climb` (`TransitionKind::Recovery`) before `stabilize-sink-rate` could finish its 3s hold! `CancelOnRecoveryElseBreach` settles it as **`Cancelled`**.
4. **Breached on `Nominal` exit (`stabilize-sink-rate`):**
   - Start in `Approach` (`t_enter = 0s`):
   - `t = 10s`: `alt = 30, speed = 40, vrate = -1_700` → arms `stabilize-sink-rate`.
   - `t = 11s`: `alt = 20, speed = 35, vrate = -1_600`
   - `t = 12s`: `alt = 10, speed = 30, vrate = -1_600`
   - `t = 13s`: `alt = 0, speed = 25, vrate = -1_600` → `Approach -> Ground` (`TransitionKind::Nominal`) fires! `stabilize-sink-rate` is still `Pending` and `Nominal != Recovery`, so `CancelOnRecoveryElseBreach` settles it as **`BreachedOnExit`**.

<details><summary>Hint 1 — nudge</summary>

Store `pending: Vec<TrackedObligation>` (or a `HashMap<(Phase, String), TrackedObligation>`) and a `settled: Vec<ObligationOutcome>` log. Inside `step(frame)`:
1. When a transition fires (`from -> to`, `kind`), settle every currently `Pending` obligation of `from` according to its `OnExit` rule (`Cancel`, `Breach`, or `CancelOnRecoveryElseBreach` checking `kind == TransitionKind::Recovery`).
2. After settling/switching, for the active state's `obligations`:
   - If currently `Pending`, evaluate `spec.require` at `(frame.t, ob.armed_at)`: if `Some(r)` with `r >= 0.0`, mark `Fulfilled`; else if `frame.t >= ob.expires_at`, mark `Expired`.
   - Else if no `Pending` obligation for `spec.id` is active, evaluate `spec.trigger` at `(frame.t, self.t_enter)`: if `Some(r)` with `r >= 0.0`, push a new `Pending` entry with `armed_at = frame.t`, `expires_at = frame.t + spec.deadline`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `Duration::saturating_sub` for computing `remaining` cleanly without underflow panics
- `Vec::drain(..)` or `Vec::retain` when removing settled obligations out of `pending` into `settled`
- Notice how passing `ob.armed_at` (not `self.t_enter`) into `eval_at(&spec.require, ...)` prevents pre-trigger samples from silently satisfying `Historically[0, W]`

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

#[derive(Clone, Debug)]
pub struct ObligationOutcome {
    pub phase: Phase,
    pub id: String,
    pub armed_at: Timestamp,
    pub settled_at: Timestamp,
    pub status: ObligationStatus,
}
```

</details>

---

## Milestone 6 — Signal Observability Audit & `sorry` Assumptions

**Goal:** Implement static policy auditing `audit(&engine, known_channels, strict) -> Result<AuditReport, AuditError>` that walks every `Formula` in the engine to verify channel observability and collect/enforce `Assumption` (`sorry`) annotations before any telemetry runs.

**Design questions**
1. In a `PolicyEngine`, formulas appear in **three** different places — what are they? What bug happens if `audit` checks standing rules (`Policy.rules`) and forgets `Transition.guard` or `ObligationSpec`?
2. Why does LeanFM treat a proxy like `"speed"` for `"ias"` (indicated airspeed) as a `sorry` assumption rather than silently renaming `"ias"` to `"speed"`?
3. When should `strict = true` fail: only on missing channels, or also whenever any `Assumption` (`sorry`) remains in the policies?
4. How should `AuditError` implement `Display` and `std::error::Error` so callers can print actionable errors naming both the location (`phase`/`rule_id`) and the unobservable channel or `sorry` id?

**Definition of done**
Your tests verify all three audit outcomes:
1. **Default flight policy, `strict = false`:**
   With `known_channels = ["alt", "speed", "vrate", "target_alt"]`, `audit(&engine, &known, false)` returns `Ok(report)` containing:
   - `observable_signals` = `{"alt", "speed", "vrate"}` (or includes `"target_alt"` if audited alongside M7)
   - `assumptions` length `== 2`: `"gs-not-ias"` (on `Climb / terminal-speed-cap`) and `"tailwind-margin"` (on `Approach / approach-speed-envelope`).
2. **Default flight policy, `strict = true`:**
   `audit(&engine, &known, true)` returns `Err(AuditError::UnprovenAssumptions(...))` listing both `"gs-not-ias"` and `"tailwind-margin"`.
3. **Unobservable channel (even when `strict = false`):**
   Add a rule `Atom { channel: "ias", op: Op::Le, threshold: 250.0 }` (or `"mach"` inside a `Transition.guard`) and run `audit(&engine, &known, false)` → returns `Err(AuditError::UnobservableSignals(...))` naming `"ias"` and where it was referenced!

<details><summary>Hint 1 — nudge</summary>

Write a recursive helper `collect_channels(formula: &Formula, out: &mut BTreeSet<String>)` that handles every `Formula` variant (`Atom` inserts `channel.clone()`, recursive variants walk children). Walk `policies` (every `Rule.formula` and every `ObligationSpec`'s `trigger` + `require`) and `transitions` (every `Transition.guard`). Compare collected channels against `known_channels`, collect `Assumption`s from all rules, and return `Err` if any unobservable channels exist or `strict && !assumptions.is_empty()`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `BTreeSet<&str>` or `HashSet<&str>` for `known_channels`
- `std::fmt::Display` and `std::error::Error` on `AuditError`
- Recursive pattern match over `&Formula` (no `Box` move needed if you match on `&**child` or rely on match ergonomics)

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assumption {
    pub id: String,
    pub proxy: Option<String>,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnobservableRef {
    pub location: String,
    pub channel: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditReport {
    pub observable_signals: BTreeSet<String>,
    pub assumptions: Vec<(Phase, String, Assumption)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditError {
    UnobservableSignals(Vec<UnobservableRef>),
    UnprovenAssumptions(Vec<(Phase, String, Assumption)>),
}

pub fn audit(
    engine: &PolicyEngine,
    known_channels: &[&str],
    strict: bool,
) -> Result<AuditReport, AuditError>
```

</details>

---

## Milestone 7 — Dynamic Fork/Join Scoped Sessions (`TargetAltEpoch`)

**Goal:** Add fork/join parameterized child sessions: whenever `target_alt` appears or shifts by more than `200.0 ft`, fork a `TargetAltEpoch` with its own generated `Policy`, capture obligation, and independent `t_enter` epoch boundary, running alongside the standing `Phase` policy until `Captured`, `Superseded`, or `Expired`.

**Design questions**
1. Why shouldn't `TargetAltEpoch` share `t_enter` with the standing flight `Phase`? Suppose an aircraft is already in `Climb` (`t_enter = 0s`) and ATC dials a new `target_alt = 8_000` at `t = 25s`: what would happen to `mcp-direction`'s `Historically[0, 4s]` window if the child didn't have its own `t_enter = 25s`?
2. What order should you check within a child epoch on tick `t`: does a new `target_alt` (> 200 ft change) supersede the old epoch *before* checking capture/expiry, or after? What if the old target was already `Captured` on an earlier tick?
3. When a `Hold` epoch forks (`|target_alt - alt_now| <= 200.0`), notice there is no `mcp-capture` obligation — only the standing `mcp-hold` rule (`Historically[0, 6s]`). How does `TargetAltEpoch` represent "Hold stays `Active` until `Superseded` or end of trace" vs. `Climb`/`Descend` which can finish as `Captured` or `Expired`?
4. Notice the `200.0 ft` deadband: why is a deadband critical against noisy autopilot/MCP telemetry (e.g. `5000 -> 5050 -> 5000`), and where should the **latest `alt`** come from when computing `intent` and `horizon` on fork?

**Definition of done**
Verify all three dynamic epoch endings on scripted traces:
1. **Captured:**
   - `t = 0s`: `alt = 3_000, speed = 180, vrate = 1_000, target_alt = 5_000`
     - `gap = 2_000` → `horizon = ((2000/1000)*10 + 10) = 30s` (`expires_at = 30s`), `intent = Climb`.
     - `mcp-direction` (`Historically[0, 4s](vrate > -100)`) is `WarmingUp` (`0s < 0s + 4s`).
   - `t = 4s`: `alt = 4_200, speed = 180, vrate = 1_000, target_alt = 5_000`
     - `mcp-direction` = `Satisfied(1100.0)`; `mcp-capture` still `Pending { remaining: 26s }`.
   - `t = 12s`: `alt = 4_900, speed = 200, vrate = 300, target_alt = 5_000`
     - `|4_900 - 5_000| = 100 <= 200` → epoch status becomes **`Captured` at `t = 12s`**!
   - Also check deadband: a subsequent tick `t = 15s` with `target_alt = 5_100` (`|5100 - 5000| = 100 <= 200`) does **not** fork a new epoch if `active` wasn't cleared, or wait: once `Captured` retires into history, should `5_000` re-fork a `Hold` epoch if `target_alt` stays `5_000`? Decide explicitly! (Cleanest rule: keep `last_target_ft: Option<f64>` or retain the retired `target_ft` for deadband suppression so holding steady at `5_000` after capture does **not** endlessly spawn duplicate `Hold` epochs!)
2. **Superseded:**
   - `t = 0s`: `alt = 3_000, vrate = 1_000, target_alt = 5_000` → Epoch #1 (`Climb`, `target = 5_000`, `horizon = 30s`).
   - `t = 5s`: `alt = 3_800, vrate = 800, target_alt = 8_000` → `|8_000 - 5_000| = 3_000 > 200`!
     - Epoch #1 retires with status **`Superseded`** at `t = 5s`.
     - Epoch #2 forks at `t = 5s` with `target = 8_000`, `gap = 4_200`, `horizon = 52s` (`expires_at = 57s`), and independent `t_enter = 5s` (`mcp-direction` reports `WarmingUp` at `t = 5s`!).
3. **Expired:**
   - `t = 0s`: `alt = 3_000, vrate = 200, target_alt = 5_000` → Epoch #1 (`horizon = 30s`).
   - `t = 30s`: `alt = 4_500, vrate = 150, target_alt = 5_000` → `|4_500 - 5_000| = 500 > 200` and `30s >= 30s` → Epoch #1 retires with status **`Expired`** at `t = 30s`.

<details><summary>Hint 1 — nudge</summary>

Give `PolicyEngine` an `active_epoch: Option<TargetAltEpoch>` plus `archived_epochs: Vec<EpochOutcome>` and `last_target_ft: Option<f64>`. On each tick after the standing policy runs:
- If `frame.channels.get("target_alt")` is `Some(&tgt)` and `last_target_ft.is_none_or(|prev| (tgt - prev).abs() > 200.0)`:
  - If an `Active` epoch exists in `active_epoch`, move it to `archived_epochs` marked `Superseded`.
  - Fork a new `TargetAltEpoch` with `t_enter = frame.t`, `target_ft = tgt`, computed `intent`, computed `horizon`, generated rules + `mcp-capture` obligation, and update `last_target_ft = Some(tgt)`.
- If `active_epoch` is `Some(epoch)` (and still `Active`):
  - Evaluate its rules against `(self.history, frame.t, epoch.t_enter)`.
  - If it has a capture obligation, check `require` (`|alt - target| <= 200`) then `frame.t >= epoch.expires_at`; when it settles (`Captured` or `Expired`), move it into `archived_epochs` and clear `active_epoch` (keeping `last_target_ft` so unchanged `target_alt` doesn't re-fork!).

</details>

<details><summary>Hint 2 — API pointers</summary>

- `Option::is_none_or` (stabilized in Rust 1.82; works great in edition 2024)
- `f64::clamp`, `f64::round`
- Reuse the exact same `eval_at` and `Rule`/`ObligationSpec` types inside `TargetAltEpoch` — zero duplicated STL evaluator logic!

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpochIntent { Climb, Descend, Hold }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpochStatus { Active, Captured, Superseded, Expired }

#[derive(Clone, Debug)]
pub struct TargetAltEpoch {
    pub id: u64,
    pub target_ft: f64,
    pub intent: EpochIntent,
    pub t_enter: Timestamp,
    pub expires_at: Timestamp,
    pub rules: Vec<Rule>,
    pub capture_formula: Option<Formula>,
    pub status: EpochStatus,
}

#[derive(Clone, Debug)]
pub struct EpochOutcome {
    pub id: u64,
    pub target_ft: f64,
    pub intent: EpochIntent,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub status: EpochStatus,
}
```

</details>

---

## Milestone 8 — Conformance Replay (`session_conform`) & Counterexample Witnesses

**Goal:** Build `conform(&mut engine, frames: &[SampleFrame]) -> ConformanceReport` to replay a recorded trace, validate observed transitions (using optional `reported_phase`), summarize vacuity and obligations, and capture the earliest counterexample witness.

**Design questions**
1. What are the three distinct top-level verdicts (`Conforming`, `ConformingWithVacuousStrong`, `NonConforming`), and why does `ConformingWithVacuousStrong` deserve its own variant rather than passing silently or failing like a violation?
2. Suppose `frames` include `"reported_phase"` (`0.0 = Ground`, `1.0 = Climb`, `2.0 = Cruise`, `3.0 = Approach`). How do you check whether consecutive `reported_phase` values (`prev_rep -> curr_rep`, when `prev_rep != curr_rep`) obey the 5-edge legal transition graph, and flag `AnomalousJump` when someone teleports `Ground -> Cruise`?
3. When should `first_counterexample` be recorded: on the *first* rule violation (`RuleEval::Violated(rho)` in either standing policy or active `TargetAltEpoch`), on an obligation `Expired` / `BreachedOnExit`, or on an `AnomalousJump`? How do you represent the scope (`Scope::Phase(Phase)` vs `Scope::Epoch(id)`) cleanly?
4. If the input trace has out-of-order timestamps, should `conform` reject it with an error or assume monotonic input? Make your contract explicit.

**Definition of done**
All four end-to-end replay scenarios pass assertions:
1. **Nominal full flight (`Ground -> Climb -> Cruise -> Approach -> Ground`) with `target_alt` capture:**
   - `verdict == ConformanceVerdict::Conforming` (both `Strong` rules — `terminal-speed-cap` in `Climb` and `approach-speed-envelope` in `Approach` — had `hits >= 1`, zero violations, zero expired/breached obligations, zero anomalous jumps).
   - `visited_phases == [Ground, Climb, Cruise, Approach, Ground]`.
2. **Vacuous-strong flight (starts in `Climb` at `alt = 12_000` and stays above `10_000` into `Cruise`):**
   - Zero violations, `terminal-speed-cap` has `hits == 0` → `verdict == ConformanceVerdict::ConformingWithVacuousStrong`.
3. **Overspeed violation with exact witness:**
   - During `Climb` at `t = 25s`, `alt = 6_000, speed = 268, vrate = 1_000` (all prior ticks compliant).
   - `verdict == ConformanceVerdict::NonConforming`.
   - `first_counterexample == Some(Counterexample { at: 25s, scope: Scope::Phase(Climb), rule_id: "terminal-speed-cap", rho: -18.0 })` (because `max(-(10000 - 6000), 250 - 268) = max(-4000, -18) = -18.0`).
4. **Anomalous jump via `reported_phase`:**
   - Frame 1 has `reported_phase: 0.0` (`Ground`); Frame 2 jumps directly to `reported_phase: 2.0` (`Cruise`).
   - `anomalous_jumps` records `Ground -> Cruise` at Frame 2's timestamp, and `verdict == ConformanceVerdict::NonConforming`.

<details><summary>Hint 1 — nudge</summary>

`conform` does not need to reinvent evaluation: it feeds each cloned `SampleFrame` into `engine.step(frame)`, records visited phases whenever the phase changes, inspects `step_report` for the first `Violated(rho)` or newly `Expired`/`BreachedOnExit` obligation (only filling `first_counterexample` if `None`), and checks consecutive `reported_phase` values against `(prev, next)` existing in the engine's legal transitions (plus `prev == next`). At the end of the trace, assemble remaining active obligations/epochs, query `vacuity`, and derive `ConformanceVerdict`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `f64` conversion from `reported_phase`: `(val.round() as i64)` matched against `0 | 1 | 2 | 3`
- `Option::get_or_insert_with` for capturing `first_counterexample` on the earliest failure
- Deduplicating consecutive phases in `visited_phases`: push only when `visited_phases.last() != Some(&report.phase)`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConformanceVerdict {
    Conforming,
    ConformingWithVacuousStrong,
    NonConforming,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Phase(Phase),
    Epoch(u64),
    Protocol,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Counterexample {
    pub at: Timestamp,
    pub scope: Scope,
    pub rule_id: String,
    pub rho: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnomalousJump {
    pub at: Timestamp,
    pub from: Phase,
    pub to: Phase,
}

#[derive(Clone, Debug)]
pub struct ConformanceReport {
    pub verdict: ConformanceVerdict,
    pub visited_phases: Vec<Phase>,
    pub transitions: Vec<TransitionRecord>,
    pub anomalous_jumps: Vec<AnomalousJump>,
    pub obligations: Vec<ObligationOutcome>,
    pub epochs: Vec<EpochOutcome>,
    pub vacuous_strong_rules: Vec<(Phase, String)>,
    pub first_counterexample: Option<Counterexample>,
}

pub fn conform(engine: &mut PolicyEngine, frames: &[SampleFrame]) -> ConformanceReport
```

</details>

---

## Compiler errors you'll probably meet

- **E0072 — recursive type `Formula` has infinite size.**
  Hitting this on `Not(Formula)` or `Implies(Formula, Formula)` means you forgot `Box<Formula>`. A Rust `enum` needs a statically known size; `Box<Formula>` puts the child on the heap behind a pointer. (Note `Vec<Formula>` inside `And`/`Or` is already heap-indirected, so `And(Vec<Formula>)` compiles without `Box`.)
- **E0502 / E0499 — cannot borrow `self` (or `self.history`) as immutable because `self` is also borrowed as mutable.**
  Inside `PolicyEngine::step(&mut self, ...)`, you'll want to read `&self.history` while mutating `self.vacuity`, `self.obligations`, or `self.active_epoch`. Taking `&mut self` in a helper method borrows *every* field of `self` exclusively! Fix it by passing individual fields (`eval_policy(&self.policies[&self.phase], &self.history, &mut self.vacuity, ...)`), or bundling engine state into sub-structs so Rust sees disjoint field borrows.
- **E0277 — the trait bound `Phase: Hash` / `Phase: Ord` is not satisfied.**
  `HashMap<Phase, Policy>` needs `#[derive(PartialEq, Eq, Hash)]`; `BTreeMap<(Phase, String), _>` needs `Ord, PartialOrd`.
- **E0277 — the trait `Eq` cannot be implemented for `StepReport` / `Counterexample`.**
  Because `f64` has `NaN`, `f64` implements `PartialEq`, not `Eq` or `Ord`. Derive `PartialEq` (without `Eq`) on structs containing `f64`, and use `.total_cmp` or explicit comparisons if you ever sort floats.
- **E0308 — mismatched types (`Option<f64>` vs `f64`).**
  `eval_at` returns `Option<f64>` (`None` = warming up / missing sample), not `f64`. Avoid `.unwrap()` inside the engine — propagate `None` with `?` inside `eval_at`, and convert at the boundary into `RuleEval::{WarmingUp, Satisfied, Violated}`.

---

## Stretch goals

1. **Try the compile-time typestate edition:** Now that your runtime automaton works, open [`TUTORIAL-TYPESTATE.md`](TUTORIAL-TYPESTATE.md) and rebuild the same contract using `PhantomData<S>` and sealed transition traits — compare what the compiler guarantees for you vs. what becomes harder.
2. **Bounded rolling history:** In a long-running monitor, `History` shouldn't grow without bound. Walk every `Formula` at engine construction to compute `max_past_horizon(f) -> Duration`, then evict frames strictly older than `now - max_past_horizon` (always keeping the single latest frame at or before `lo` so ZOH at `lo` stays intact!).
3. **JSON/TOML-free macro expansion (`$def` / `$ref`):** Add a lightweight `MacroDef` + parameter substitution step (mirroring `adsbrust`'s `phase-aware-envelope.policy.json`) so repeated patterns like `valid_lt(sig, limit)` expand into `Formula` ASTs before `audit` runs.
4. **Pairwise `Encounter(a, b)` dynamic epochs:** Generalize Milestone 7 from one `active_epoch: Option<TargetAltEpoch>` to a `BTreeMap<String, DynamicMonitor>` keyed by aircraft pair ID `(hex_a, hex_b)` that forks when two tracks converge within `20 nm` and retires when they separate.
