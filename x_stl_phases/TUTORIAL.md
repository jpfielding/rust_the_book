# x_stl_phases — Simple STL Engine with `PhasePolicySet` & Phased Policy Shifting (Runtime Enum Edition)

Start with the [streaming pipeline](TUTORIAL-STREAMING.md) to practice switching rules in a three-state FSA before building the aircraft monitor.

> **Two companion tutorials, one domain:**
> - **This guide (`TUTORIAL.md`)** builds the engine around a **runtime `enum` FSA** (`PhaseAutomaton` + `PolicyEngine`), where states, transition policies, `PhasePolicySet`s, and `PolicyHandoff`s are plain data you can inspect, reconfigure, and query dynamically.
> - **Companion ([`TUTORIAL-TYPESTATE.md`](TUTORIAL-TYPESTATE.md))** builds the exact same 6-phase aircraft monitor around **compile-time phantom-type typestates** (`Monitor<Surface>`, `Monitor<DepartureClimb>`, …), where legal edges are checked by `rustc` via `CanTransitionTo` and guarded by unforgeable `GuardProof` tokens.
>
> Work directly in `src/main.rs` (driven by `cargo test -p x_stl_phases`), or put Milestone 1's shared STL core in `src/stl.rs` and run both editions side by side as `src/bin/runtime.rs` and `src/bin/typestate.rs`.

---

## What you'll build

A **`std`-only**, zero-dependency Signal Temporal Logic (STL) engine that couples a simple past-time STL evaluator to a **signal-driven finite-state automaton (FSA)** modeled directly after [`../adsbrust`](../../adsbrust) (`examples/common/dynamic_stl.rs`, `examples/common/typestate_ui.rs`, `examples/ch07-gui.rs`, and `policies/optional/phase-aware-envelope.policy.json`).

The earlier STL crates in this workspace each evaluate **one static formula over one flat trace**:
- `x_stl_ast_demo` — closed `enum Formula`, `Timestamp(Duration)`, zero-order hold (ZOH).
- `x_stl_blind` — past-time operators (`Historically`, `Once`, `Since`).
- `x_stl_horizon_dichotomy` — `Option<f64>` as decidability across a data wavefront `now`.

Real aircraft monitoring does not live under one flat rule. An aircraft transitions through six discrete flight phases (`Surface` → `DepartureClimb` → `EnrouteClimb` → `Cruise` → `EnrouteDescent` → `TerminalApproach` → `Surface`, plus `GoAround` and `StepClimb` transitions) driven by incoming kinematic signals (`alt_baro`, `baro_rate`, `gs`). In each phase:
- Some rules are **phase-scoped session policies** that activate fresh on phase entry (epoch-clamped to `t_enter`) and retire when leaving that phase.
- Other rules live in a **standing policy** and stay always-on or conditionally gated—some explicitly gated on `flight_phase_id == k` (`RuleGate::Phases`), shifting between `Live`, `Armed`, and `Dormant` as the FSA moves.
- Together, the phase's own session rules plus its phase-gated standing rules form that state's **`PhasePolicySet`**, and moving from one state to another produces a **`PolicyHandoff`** showing exactly what retired and what activated.

By the end of the 5 milestones, your engine will:
1. Evaluate past-time STL formulas with zero-order hold (ZOH), epoch warm-up clamping (`t_enter`), and discrete phase equality (`Op::Eq`).
2. Run a signal-driven 6-phase aircraft FSA (`PhaseAutomaton`) that shifts states using STL guard policies and stamps `flight_phase_id` / `flight_phase_prev_id` onto the trace.
3. Debounce phase shifts with `Historically[0, W]` hysteresis guards so single-tick sensor glitches arm a pending transition without shifting prematurely.
4. Classify standing rules statically by inspecting their AST (`RuleGate`: `Always`, `Phases`, `Conditional`), assemble each phase's **`PhasePolicySet`**, and compute per-tick **`RuleActivity`** (`Live`, `Armed`, `Dormant`).
5. Execute **phased policy shifting (`PolicyHandoff`)** on every transition—retiring outgoing rules, activating incoming rules with `t_enter` clamping, pausing outgoing session checks while a transition is arming, and printing a full flight timeline via `cargo run -p x_stl_phases --bin x_stl_phases`.

---

## Concepts you'll practice

### Rust Book concepts
- Closed recursive ASTs with `Box<Formula>` — Book ch. 6, ch. 15.1
- Newtype wrappers (`Timestamp(Duration)`) & `Add` / `Sub` / `Ord` — Book ch. 5, ch. 19.3
- Exhaustive `match`, match guards, `Option<f64>` with `?` — Book ch. 6.2, ch. 9.2, ch. 18
- Collections (`HashMap`, `BTreeMap`, `BTreeSet`) & iterators — Book ch. 8, ch. 13
- Disjoint struct borrows (`&self.history` vs `&mut self.automaton`) — Book ch. 4.2
- Test-driven milestones (`#[cfg(test)]`, `#[test]`) — Book ch. 11

### STL + FSA + `PhasePolicySet` concepts
- **Past-time STL + discrete gates (`Op::Eq`):** keeping continuous margins (`baro_rate > 200`) unit-pure when gated by discrete FSA state (`flight_phase_id == 1.0`).
- **Signal-driven FSA transitions:** each phase's entry condition is itself an STL formula over `(alt_baro, baro_rate, gs)`.
- **STL hysteresis (`Historically[0, W]`):** debouncing phase transitions in time rather than poll counters, while pausing outgoing session rules during pending arming (`RuleEval::Paused`).
- **`t_enter` epoch clamping:** phase-scoped `Historically[0, W]` rules start warming up at `t_enter` so samples from the previous flight phase never cause false violations.
- **AST inspection (`RuleGate` & `PhasePolicySet`):** extracting `flight_phase_id == k` gates straight from `Implies` antecedents so the monitor and UI know which standing rules belong to which phase.
- **Phased policy shifting (`PolicyHandoff`):** diffing `from` vs `to` `PhasePolicySet`s on every transition to emit `retired`, `activated`, and `always_on_standing` counts.

---

## Ground rules

Each milestone ends with a closed **Solution** after the hints. The five answers build one program. Use a separate scratch file to follow the answers, since their private helper names can differ from the suggested shapes. The [complete program](#complete-program) also runs as [an example](examples/runtime.rs) without changing your practice files.

- **No external crates.** Keep `[dependencies]` empty (`std`-only).
- **Empty `src/main.rs` means you drive.** Write your code in `src/` and verify every milestone with `cargo test -p x_stl_phases`.
- **Fight for 20+ minutes before opening hints.**
  - **Hint 1 — nudge:** conceptual direction only.
  - **Hint 2 — API pointers:** which `std` types/methods to look up.
  - **Hint 3 — shape:** struct/enum shapes and function signatures only — never function bodies.
- **Never skip the boundary math.** Every milestone's Definition of Done gives concrete timestamps, inputs, and expected robustness values. Assert them in tests.

---

## The Aircraft Flight Phases & Policy Contract

Keep these exact channel names, phase IDs, guards, transition classifications, and policy rules across all 5 milestones (and when comparing against [`TUTORIAL-TYPESTATE.md`](TUTORIAL-TYPESTATE.md)). All names and thresholds match `../adsbrust/examples/common/dynamic_stl.rs` and `policies/optional/phase-aware-envelope.policy.json`.

### Observable & Stamped `f64` Channels
| Channel | Meaning | Units | Source |
|---|---|---|---|
| `alt_baro` | Barometric altitude (`0.0` on surface) | ft | Input telemetry |
| `baro_rate` | Vertical rate (`+` climb, `-` descent) | fpm | Input telemetry |
| `gs` | Ground speed | kt | Input telemetry |
| `flight_phase_id` | Current FSA phase ID (`-1.0` Unknown, `0.0..=5.0`) | enum id | Stamped by FSA after phase update |
| `flight_phase_prev_id` | Previous confirmed phase ID (`-1.0` if none) | enum id | Stamped by FSA after phase update |

### 6-Phase Aircraft Ribbon (`FlightPhase`)
| Variant | ID | Short | Guard Summary |
|---|---|---|---|
| `Unknown` | `-1` | `UNK` | Missing required telemetry (`alt_baro` absent or all guards `None`) |
| `Surface` | `0` | `SURF` | `alt_baro < 50.0 && gs < 45.0` |
| `DepartureClimb` | `1` | `DEP` | `(alt_baro >= 50.0 \|\| gs >= 45.0) && alt_baro < 10_000.0 && baro_rate > 250.0` |
| `EnrouteClimb` | `2` | `CLIMB` | `alt_baro >= 10_000.0 && baro_rate > 250.0` |
| `Cruise` | `3` | `CRUISE` | `alt_baro >= 10_000.0 && baro_rate >= -250.0 && baro_rate <= 250.0` |
| `EnrouteDescent` | `4` | `DESC` | `alt_baro >= 10_000.0 && baro_rate < -250.0` |
| `TerminalApproach` | `5` | `TERM` | `(alt_baro >= 50.0 \|\| gs >= 45.0) && alt_baro < 10_000.0 && baro_rate <= 250.0` |

`FlightPhase::RIBBON = [Surface, DepartureClimb, EnrouteClimb, Cruise, EnrouteDescent, TerminalApproach]`.

**Boundary tie-break rule (`classify_phase`):** For every interior point in `(alt_baro, baro_rate, gs)` space, exactly one guard has strictly positive robustness `rho > 0.0`. On exact threshold boundaries where one or more guards tie at `rho == 0.0`, prefer any phase with `rho > 0.0`, and otherwise pick the first guard with `rho >= 0.0` in order: `[Cruise, EnrouteClimb, EnrouteDescent, TerminalApproach, DepartureClimb, Surface]`. (This reproduces `adsbrust::classify_aircraft_phase`'s `if/else` precedence on every boundary, e.g. `alt_baro = 10_000, baro_rate = 250 -> Cruise` and `alt_baro = 50, gs = 40, baro_rate = 0 -> TerminalApproach`.)

### Transition Classification (`TransitionKind`)
Variants: `Nominal`, `GoAround`, `StepClimb`, `AnomalousJump`.
- `(Unknown, _)` or `(_, Unknown)` → `Nominal` (initial phase acquisition / signal loss)
- `(TerminalApproach, DepartureClimb)` → `GoAround`
- `(EnrouteDescent, EnrouteClimb)` or `(EnrouteDescent, Cruise)` → `StepClimb`
- **Nominal (13 edges):**
  `Surface -> DepartureClimb`, `Surface -> TerminalApproach`,
  `DepartureClimb -> EnrouteClimb`, `DepartureClimb -> Cruise`, `DepartureClimb -> TerminalApproach`,
  `EnrouteClimb -> Cruise`, `EnrouteClimb -> DepartureClimb`, `EnrouteClimb -> EnrouteDescent`,
  `Cruise -> EnrouteDescent`, `Cruise -> EnrouteClimb`,
  `EnrouteDescent -> TerminalApproach`,
  `TerminalApproach -> Surface`, `TerminalApproach -> EnrouteDescent`
- **Any other pair** (such as `Surface -> Cruise`, `Cruise -> Surface`, `Surface -> EnrouteClimb`) → `AnomalousJump`

*(Total legal non-`Unknown` edges: `13 Nominal + 1 GoAround + 2 StepClimb = 16`.)*

### Phase-Scoped Session Rules (Activated on Entry, Retired on Exit)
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
- `Surface`: `1` (`phase-taxi-speed`)
- `DepartureClimb`: `3` (`phase-dep-climb-rate`, `phase-dep-speed-cap`, `phase-climb-positive-rate`)
- `EnrouteClimb`: `1` (`phase-enroute-climb-rate`)
- `Cruise`: `1` (`phase-cruise-level-hold`)
- `EnrouteDescent`: `1` (`phase-enroute-descent-rate`)
- `TerminalApproach`: `3` (`phase-terminal-speed-cap`, `phase-terminal-descent-rate`, `phase-approach-speed-envelope`)
- `always_on_standing`: `2` (`vertical-rate-envelope`, `terminal-speed-cap`)

### STL Quantitative Semantics & Clamping Rules
- `Gt` / `Ge`: `v - threshold`; `Lt` / `Le`: `threshold - v`.
- `Eq`: `if (v - threshold).abs() < 1e-6 { f64::INFINITY } else { f64::NEG_INFINITY }`.
- `Not(f)`: `-rho(f)`
- `And(fs)`: minimum over children (`f64::INFINITY` if empty)
- `Or(fs)`: maximum over children (`f64::NEG_INFINITY` if empty)
- `Implies(ante, cons)`: `(-rho(ante)).max(rho(cons))` *(kept as a distinct AST variant so `RuleGate` and `RuleActivity` can inspect `ante` directly)*
- `Historically { window: W, child }` / `Once { window: W, child }` at `(t, epoch_start)`:
  - If `t < epoch_start + W`, return `None` (`WarmingUp`).
  - Otherwise let `lo = t - W` (`>= epoch_start`). Evaluate `child` at `lo` (via ZOH) **and** at every recorded sample timestamp `s` with `lo <= s <= t`. Fold with `min` (`Historically`) or `max` (`Once`). Any `None` propagates via `?`.

---

## Milestone 1 — Simple Past-Time STL Core

**Goal:** Build `Timestamp(Duration)`, `SampleFrame`, rolling `History` with zero-order hold (ZOH) lookup, the closed `Formula` AST (including `Op::Eq` and explicit `Implies`, `Historically`, `Once`), and `eval_at(&Formula, &History, t, epoch_start) -> Option<f64>`.

**Design questions**
1. Why wrap `Duration` in a `Timestamp(Duration)` newtype instead of passing `Duration` everywhere? Which illegal arithmetic (`t1 + t2` vs `t + window`) does `Timestamp` stop from compiling?
2. **Why must `Op::Eq` return `±f64::INFINITY` rather than `-(v - threshold).abs()`?** Work through `Implies(flight_phase_id == 1.0, gs < 200.0)` when `flight_phase_id = 1.0` and `gs = 220.0`: if `Eq` returned `0.0` instead of `+inf`, what would `(-0.0).max(-20.0)` evaluate to?! And when `gs = 150.0` inside `Historically`, what would `min` do with `-(1.0 - 0.0).abs()` vs `-inf`?
3. Why does evaluating `Historically[0, W](phi)` at `(t, epoch_start)` **have** to probe `lo = t - W` via ZOH in addition to sample timestamps strictly inside `(lo, t]`? Trace what fails if `gs = 50.0` at `t = 0s`, `gs = 25.0` at `t = 2s`, and you evaluate `Historically[0, 3s](gs < 45.0)` at `t = 4s`.
4. Why return `Option<f64>` instead of `f64::NEG_INFINITY` when `t < epoch_start + W` or a channel has no sample yet?

**Definition of done**
Your unit tests pass for all six checks:
1. **Atoms, `Implies`, and discrete `Op::Eq`:** With frame `t = 0s: { alt_baro: 4_000.0, gs: 220.0, flight_phase_id: 1.0 }`:
   - `alt_baro < 10_000.0` → `Some(6_000.0)`
   - `gs < 250.0` → `Some(30.0)`
   - `Implies(alt_baro < 10_000.0, gs < 250.0)` → `Some(30.0)`
   - `flight_phase_id == 1.0` → `Some(f64::INFINITY)`
   - `flight_phase_id == 5.0` → `Some(f64::NEG_INFINITY)`
   - `Implies(flight_phase_id == 1.0, gs < 200.0)` → `Some(-20.0)` (proving `Eq` preserves violations and margins!)
2. **ZOH boundary at `lo = t - W`:** Trace has `t = 0s: { gs: 50.0 }` and `t = 2s: { gs: 25.0 }`. With `epoch_start = 0s`, `Historically[0, 3s](gs < 45.0)` at `t = 4s` (`lo = 1s`):
   - At `lo = 1s`, ZOH holds `50.0` (`-5.0`); at `s = 2s`, `25.0` (`+20.0`).
   - Result MUST be `Some(-5.0)` (violated), **not** `Some(20.0)`.
3. **No-sample gap inside `[lo, t]`:** Trace has only `t = 0s: { gs: 25.0 }`, `epoch_start = 0s`. At `t = 4s` (`lo = 1s`), `Historically[0, 3s](gs < 45.0)` probes `lo = 1s` via ZOH and returns `Some(20.0)`.
4. **Epoch warm-up (`t < epoch_start + W`):** Trace has `t = 0s: { gs: 50.0 }`, `t = 2s: { gs: 25.0 }`, `t = 4s: { gs: 25.0 }`, `t = 5s: { gs: 25.0 }`. With `epoch_start = 2s`:
   - At `t = 4s`, `Historically[0, 3s](gs < 45.0)` MUST return `None` (`4s < 2s + 3s`).
   - At `t = 5s`, `lo = 2s` (`5s >= 2s + 3s`), MUST return `Some(20.0)`.
5. **Once window:** Trace has `t = 0s: { gs: 50.0 }`, `t = 2s: { gs: 25.0 }`, `t = 4s: { gs: 50.0 }`, `epoch_start = 0s`. `Once[0, 3s](gs < 45.0)` at `t = 4s` returns `Some(20.0)`.
6. **Missing channel:** Evaluating `Atom { channel: "nav_altitude_mcp", ... }` before any sample sets it returns `None`.

<details><summary>Hint 1 — nudge</summary>

Start with the timeline: a `SampleFrame` holds a `Timestamp` and a `HashMap<String, f64>`, and `History` stores frames in non-decreasing timestamp order. For ZOH lookup at query time `q`, find the latest frame at or before `q` that actually contains `channel` (or if every frame supplies all baseline channels, find the latest frame `<= q` and check its map). For `Historically`/`Once`, first return `None` when `t < epoch_start + window`, then fold over `lo = t - window` followed by every frame timestamp `s` in `[lo, t]`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `std::time::Duration` (`Duration::from_secs`, `checked_sub`)
- `std::ops::Add<Duration>` and `std::ops::Sub<Duration>` on `Timestamp`
- `slice::partition_point(|f| f.t <= q)` for O(log n) ZOH lookup on sorted frames
- `?` inside recursive `eval_at` so any `None` short-circuits `And`/`Or`/`Implies`/`Historically`/`Once`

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

<details><summary>Solution · Evaluate a held sample at the window boundary</summary>

Start a fresh Rust file with this block. For milestones 1–4 use the Rust test harness as the entry point. For example, save your cumulative work as `answer.rs` and run `rustc --edition 2024 --test answer.rs -o answer-tests && ./answer-tests`. The last block supplies `main`.

The deque keeps one predecessor for a window starting between observations. When an older frame leaves, its sparse channel values carry forward only if the next frame lacks them. The lower-bound probe catches the speed violation at second 1 even though no sample arrived then.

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
```

</details>

---

## Milestone 2 — Signal-Driven Flight-Phase FSA

**Goal:** Build `FlightPhase`, the 6 STL entry guard formulas (`phase_guard`), `classify_phase` (using STL evaluation + the tie-break rule), `TransitionKind` + `classify_transition`, and `PhaseAutomaton` with **instantaneous** switching (pre-hysteresis), stamping `flight_phase_id` and `flight_phase_prev_id` onto frames.

**Design questions**
1. Why is `classify_phase` written in terms of `phase_guard(phase)` + `eval_at` instead of duplicating thresholds in a hard-coded `if/else` block? What does expressing each state's condition as a `Formula` buy you in Milestone 3?
2. Trace `alt_baro = 10_000.0, baro_rate = 250.0, gs = 200.0`: multiple guards tie at `rho == 0.0`. Why must `classify_phase` prefer `rho > 0.0` first and only apply `[Cruise, EnrouteClimb, EnrouteDescent, TerminalApproach, DepartureClimb, Surface]` when breaking `rho == 0.0` ties?
3. When `PhaseAutomaton` starts in `Unknown` and receives its very first valid frame (`Surface`), should `transitions` record an entry, or is initial phase acquisition distinct from a phase-to-phase transition? (Check `adsbrust::AircraftTypestate::update`!)
4. Look closely at `PhaseAutomaton::step`: should `flight_phase_id` be stamped onto the frame **before** or **after** the automaton evaluates `classify_phase` and updates `current`?

**Definition of done**
Your unit tests verify:
1. **All 6 phases & exact boundary tie-breaks (`classify_phase`):**
   - Interior points map to `Surface`, `DepartureClimb`, `EnrouteClimb`, `Cruise`, `EnrouteDescent`, `TerminalApproach`.
   - `(alt_baro: 10_000.0, baro_rate: 250.0, gs: 200.0)` → `Cruise`
   - `(alt_baro: 10_000.0, baro_rate: 251.0, gs: 200.0)` → `EnrouteClimb`
   - `(alt_baro: 50.0, baro_rate: 0.0, gs: 40.0)` → `TerminalApproach`
   - Missing `alt_baro` → `Unknown`
2. **Transition classification (`classify_transition`):**
   - `Surface -> DepartureClimb` → `Nominal`
   - `TerminalApproach -> DepartureClimb` → `GoAround`
   - `EnrouteDescent -> Cruise` → `StepClimb`
   - `Surface -> Cruise` → `AnomalousJump`
   - Count all non-`Unknown` pairs `(from, to)` where `from != to`: verify `13` `Nominal`, `1` `GoAround`, `2` `StepClimb`, and `14` `AnomalousJump`.
3. **Instantaneous FSA step & channel stamping:**
   - Frame 1 (`t = 0s: alt_baro = 0, baro_rate = 0, gs = 15`): acquires `Surface`, `t_enter == Some(0s)`, `previous == None`, `transitions.is_empty()`, stamped `flight_phase_id == 0.0`, `flight_phase_prev_id == -1.0`.
   - Frame 2 (`t = 5s: alt_baro = 120, baro_rate = 900, gs = 135`): switches `Surface -> DepartureClimb` (`Nominal`), `t_enter == Some(5s)`, `previous == Some(Surface)`, `transitions.len() == 1`, stamped `flight_phase_id == 1.0`, `flight_phase_prev_id == 0.0`.

<details><summary>Hint 1 — nudge</summary>

Model `phase_guard(phase: FlightPhase) -> Option<Formula>` returning `None` for `Unknown` and the entry `Formula` for the 6 phases in `RIBBON`. Evaluate each of the 6 guards at `(t, t)` via `eval_at`, pick the first `rho > 0.0` (every interior point has only one!), or else the first `rho >= 0.0` following the tie-break slice `[Cruise, EnrouteClimb, EnrouteDescent, TerminalApproach, DepartureClimb, Surface]`. Inside `PhaseAutomaton`, handle `current == Unknown` as initial acquisition (setting `current`, `entered_at`, `visited`) without pushing a `PhaseTransition`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]` on `FlightPhase`
- `BTreeSet<FlightPhase>` for `visited`
- `Vec<PhaseTransition>` (or `VecDeque`) for `transitions`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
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

impl FlightPhase {
    pub const RIBBON: [FlightPhase; 6] = [ /* ... */ ];
    pub fn id(self) -> f64;
    pub fn from_id(id: i64) -> Option<Self>;
    pub fn short(self) -> &'static str;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionKind { Nominal, GoAround, StepClimb, AnomalousJump }

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseTransition {
    pub at: Timestamp,
    pub from: FlightPhase,
    pub to: FlightPhase,
    pub kind: TransitionKind,
    pub guard_rho: f64,
}

pub fn phase_guard(phase: FlightPhase) -> Option<Formula>
pub fn classify_phase(history: &History, t: Timestamp) -> FlightPhase
pub fn classify_transition(from: FlightPhase, to: FlightPhase) -> TransitionKind
```

</details>

<details><summary>Solution · Acquire and stamp the first phase</summary>

Append this block. Pass zero seconds to reproduce instantaneous transitions. The newest observation chooses the candidate, then the machine stamps the confirmed phase. The example treats a frame without altitude as an unknown candidate and keeps any previously confirmed visit. It assumes increasing timestamps and finite input values.

The mutable automaton handles the state change. The small consuming `feed` adapter gives both editions the same test harness. Initial acquisition skips the transition log.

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
#[derive(Default)]
struct PhaseAutomaton {
    core: Core,
    current: FlightPhase,
}
impl PhaseAutomaton {
    fn step(&mut self, f: SampleFrame, hold: u64) {
        let target = self.core.ingest(f, hold);
        if target != self.current && target != Unknown {
            if let Some(rho) = self.core.evidence(target, hold) {
                self.core.enter(self.current, target, rho);
                self.current = target;
            } else {
                self.core.pending = Some(target);
            }
        }
        self.core.stamp(self.current);
    }
}
type Machine = PhaseAutomaton;
impl Machine {
    fn feed(mut self, f: SampleFrame, hold: u64) -> Self {
        self.step(f, hold);
        self
    }
    fn view(&self) -> (FlightPhase, &Core) {
        (self.current, &self.core)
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

## Milestone 3 — Debounced Switching (Hysteresis via STL)

**Goal:** Upgrade `PhaseAutomaton` so transitions out of an active phase require the candidate phase's guard to hold over a hysteresis window via `Historically[0, hysteresis](phase_guard(candidate))`, clamped by `t_enter`, while tracking `pending_phase: Option<FlightPhase>`.

**Design questions**
1. In `adsbrust/examples/common/dynamic_stl.rs`, transitions use a discrete poll counter (`PHASE_HYSTERESIS_POLLS = 2`). What does replacing that counter with `Historically[0, 3s](phase_guard(candidate))` give you when telemetry arrives at irregular intervals (e.g., `1 Hz` vs `0.2 Hz` vs bursts)?
2. When `candidate != current`, we only need to check `Historically[0, hysteresis](phase_guard(candidate))` at `(t, t_enter)`. Why is clamping the guard window to `t_enter` critical right after a transition—for example, immediately after `Surface -> DepartureClimb` at `t_enter = 23s`?
3. Look carefully at `Unknown -> candidate` (first valid frame): why should initial acquisition still fire immediately without waiting `3s` of `Historically` warm-up, while `Surface -> DepartureClimb` requires the full `3s` window?
4. Suppose `current = Surface`, at `t = 10s` telemetry spikes to `DepartureClimb`, and at `t = 11s` telemetry drops back to `Surface`. Why must `pending_phase` reset to `None` immediately when `candidate == current`?

**Definition of done**
Verify all four scenarios with `hysteresis = 3s`:
1. **Single-tick glitch stays in `Surface`:**
   - `t = 0s`: `(alt_baro: 0, baro_rate: 0, gs: 20)` → acquires `Surface` (`t_enter = 0s`).
   - `t = 10s`: `(alt_baro: 80, baro_rate: 600, gs: 120)` → `pending_phase == Some(DepartureClimb)`, stays `Surface` (`lo = 7s` holds `0, 0, 20`, guard returns `Some(-250.0)`).
   - `t = 11s`: `(alt_baro: 0, baro_rate: 0, gs: 22)` → `pending_phase == None`, stays `Surface`, `transitions.is_empty()`.
2. **Sustained liftoff (`Surface -> DepartureClimb`):**
   - Continuing from above:
   - `t = 20s`: `(alt_baro: 120, baro_rate: 1200, gs: 135)` → stays `Surface`, `pending_phase == Some(DepartureClimb)`.
   - `t = 21s`: `(alt_baro: 220, baro_rate: 1400, gs: 150)` → stays `Surface`, `pending_phase == Some(DepartureClimb)`.
   - `t = 23s`: `(alt_baro: 500, baro_rate: 1500, gs: 170)` → `Historically[0, 3s]` over `[20s, 23s]` evaluates to `Some(90.0)`! Confirms `Surface -> DepartureClimb` (`Nominal`, `guard_rho == 90.0`, `t_enter == Some(23s)`, `pending_phase == None`).
3. **Go-around (`TerminalApproach -> DepartureClimb`):**
   - Start in `TerminalApproach` (`t = 0s`: `alt_baro: 1500, baro_rate: -700, gs: 150`).
   - `t = 5s`: `(1100, 600, 150)` → `pending_phase == Some(DepartureClimb)`.
   - `t = 6s`: `(1150, 800, 155)` → `pending_phase == Some(DepartureClimb)`.
   - `t = 8s`: `(1400, 1000, 165)` → confirms `TerminalApproach -> DepartureClimb` (`TransitionKind::GoAround`, `guard_rho == 350.0`, `t_enter == Some(8s)`).
4. **Immediate post-entry `t_enter` clamp:**
   - Continuing from `DepartureClimb` entered at `t_enter = 23s`:
   - `t = 24s`: `(10_200, 1000, 260)` → `24s < 23s + 3s`, `eval_at` returns `None` (`WarmingUp`), stays `DepartureClimb`, `pending_phase == Some(EnrouteClimb)`.
   - `t = 26s`: `(10_500, 1000, 260)` → `lo = 23s` has `alt_baro = 500`, guard returns `Some(-9500.0)`, stays `DepartureClimb`, `pending_phase == Some(EnrouteClimb)`.
   - `t = 27s`: `(10_700, 1000, 260)` → `lo = 24s` (`alt_baro = 10_200`, `baro_rate = 1000`), confirms `DepartureClimb -> EnrouteClimb` (`Nominal`, `guard_rho == 200.0`, `t_enter == Some(27s)`).

<details><summary>Hint 1 — nudge</summary>

Give `PhaseAutomaton` a `hysteresis: Duration` (default `Duration::from_secs(3)`) and `pending_phase: Option<FlightPhase>`. When `current != Unknown` and `candidate != Unknown`:
- If `candidate == current`, set `pending_phase = None` and return `None`.
- Otherwise wrap `phase_guard(candidate)` in `Historically { window: self.hysteresis, child }` and evaluate it at `(t, self.t_enter.unwrap_or(t))`. Only transition when `eval_at` returns `Some(rho)` with `rho >= 0.0`; otherwise set `self.pending_phase = Some(candidate)`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- Reuse small AST helper constructors `atom(...)`, `and(...)`, `or(...)`, `implies(...)`, `historically(secs, child)` so guard and policy specs read cleanly
- Keep `guard_cache` or construct `Historically` dynamically per candidate check

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Debug)]
pub struct PhaseAutomaton {
    pub current: FlightPhase,
    pub previous: Option<FlightPhase>,
    pub pending_phase: Option<FlightPhase>,
    pub t_enter: Option<Timestamp>,
    pub hysteresis: Duration,
    pub visited: BTreeSet<FlightPhase>,
    pub transitions: Vec<PhaseTransition>,
}

impl PhaseAutomaton {
    pub fn new(hysteresis: Duration) -> Self;
    pub fn update(&mut self, history: &History, t: Timestamp) -> Option<PhaseTransition>;
    pub fn stamp_frame(&self, frame: &mut SampleFrame);
}
```

</details>

<details><summary>Solution · Require sustained evidence</summary>

Remove the final `impl Core` block from solution 2 (the one defining only `evidence`). Append this replacement and test. Leave the earlier `ingest`, `enter` and `stamp` methods in place.

The current visit bounds the lookback. A zero hold still supports the earlier instantaneous test. With a three-second hold, the sample at second 20 first qualifies at second 23. The next visit starts its own clock there.

```rust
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
```

</details>

---

## Milestone 4 — `PhasePolicySet`, `RuleGate`, and `RuleActivity`

**Goal:** Define the standing rules and phase-scoped session rules from the contract, inspect standing `Formula` ASTs to derive `RuleGate` (`Always`, `Phases`, `Conditional`), assemble each phase's **`PhasePolicySet`**, and classify runtime **`RuleActivity`** (`Live`, `Armed`, `Dormant`).

**Design questions**
1. In `adsbrust`, `rule_gate_of_formula` walks the `Formula` AST looking for `Implies(antecedent, _)` where `antecedent` constrains `flight_phase_id == k`. Why derive `RuleGate` by inspecting the AST instead of maintaining a separate manual tag `gated_phase: Option<FlightPhase>` on every `Rule`?
2. Trace `required_phases(v: &Formula)` on `And([flight_phase_id == 1.0, gs < 250.0])` vs `Or([flight_phase_id == 1.0, flight_phase_id == 5.0])` vs `Or([flight_phase_id == 1.0, emergency > 0.5])`. Why should the first give `Some([DepartureClimb])`, the second `Some([DepartureClimb, TerminalApproach])`, and the third `None` (`RuleGate::Conditional`)?
3. Explain the difference between `RuleActivity::Armed` (`terminal-speed-cap` in `Cruise` above `10,000 ft`) and `RuleActivity::Dormant` (`phase-approach-speed-envelope` in `Cruise`). Why are both shown differently from `Live` in a cockpit UI?
4. When a `Phases([DepartureClimb])` standing rule is **violated** right after transitioning into `Cruise` (because its `Historically[0, 6s]` window still sees an earlier `DepartureClimb` sample!), should `rule_activity` classify it as `Dormant` or `Live`?

**Definition of done**
Your unit tests verify:
1. **`rule_gate_of` over all 4 standing rules + compound test:**
   - `vertical-rate-envelope` → `RuleGate::Always`
   - `terminal-speed-cap` → `RuleGate::Conditional`
   - `phase-climb-positive-rate` → `RuleGate::Phases(vec![FlightPhase::DepartureClimb])`
   - `phase-approach-speed-envelope` → `RuleGate::Phases(vec![FlightPhase::TerminalApproach])`
   - `Historically[0, 5s](Implies(Or([flight_phase_id == 1.0, flight_phase_id == 5.0]), gs < 250.0))` → `RuleGate::Phases(vec![FlightPhase::DepartureClimb, FlightPhase::TerminalApproach])`
   - `Historically[0, 5s](Implies(Or([flight_phase_id == 1.0, emergency > 0.5]), gs < 250.0))` → `RuleGate::Conditional`
2. **`PhasePolicySet` across all 6 ribbon phases (`phase_sessions_enabled = true`):**
   - `Surface`: `total_count() == 1`, `all_rules() == ["phase-taxi-speed"]`
   - `DepartureClimb`: `total_count() == 3`, `all_rules() == ["phase-dep-climb-rate", "phase-dep-speed-cap", "phase-climb-positive-rate"]`
   - `EnrouteClimb`: `total_count() == 1`, `all_rules() == ["phase-enroute-climb-rate"]`
   - `Cruise`: `total_count() == 1`, `all_rules() == ["phase-cruise-level-hold"]`
   - `EnrouteDescent`: `total_count() == 1`, `all_rules() == ["phase-enroute-descent-rate"]`
   - `TerminalApproach`: `total_count() == 3`, `all_rules() == ["phase-terminal-speed-cap", "phase-terminal-descent-rate", "phase-approach-speed-envelope"]`
   - With `phase_sessions_enabled = false`, `DepartureClimb` drops to `total_count() == 1` (`["phase-climb-positive-rate"]`) and `always_on_standing_count == 2`.
3. **`RuleActivity` in `Cruise` (`alt_baro = 30_000, baro_rate = 0, gs = 420`):**
   - `vertical-rate-envelope` (`Satisfied`) → `RuleActivity::Live`
   - `terminal-speed-cap` (`Satisfied`, antecedent `alt_baro < 10_000` is `-20_000 < 0`) → `RuleActivity::Armed`
   - `phase-climb-positive-rate` (`Satisfied`, `Phases([DepartureClimb])`) → `RuleActivity::Dormant`
   - `phase-approach-speed-envelope` (`Satisfied`, `Phases([TerminalApproach])`) → `RuleActivity::Dormant`
   - Any rule with `RuleEval::Violated(_)` → `RuleActivity::Live` regardless of `RuleGate`.

<details><summary>Hint 1 — nudge</summary>

Implement `required_phases(f: &Formula) -> Option<Vec<FlightPhase>>` matching `Atom { channel: "flight_phase_id", op: Op::Eq, threshold }`, `And` (intersecting any constrained children), `Or` (requiring *all* children to yield `Some`, then unioning), and `Historically` (delegating to `child`). Then `rule_gate_of` unwraps `Historically`, maps `Implies(ante, _)` via `required_phases(ante)`, and combines `And` children (`all Phases -> union Phases`, `none Always -> Conditional`, else `Always`).

For `rule_activity`, check in order: (1) `Violated(_)` → `Live`, (2) `RuleGate::Phases(ps)` when `phase != Unknown && !ps.contains(&phase)` → `Dormant`, (3) `Satisfied(_)` when every `Implies(ante, _)` in the formula currently has `ante < 0.0` → `Armed`, (4) `Live`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `BTreeMap<String, RuleGate>` for deterministic ordering in `PhasePolicySet.gated_standing_rules`
- `std::array::from_fn(|idx| ...)` to construct `[PhasePolicySet; 6]` directly from `FlightPhase::RIBBON`

</details>

<details><summary>Hint 3 — shape</summary>

```rust
#[derive(Clone, Debug)]
pub struct Rule {
    pub id: String,
    pub formula: Formula,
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

pub fn phase_session_rules(phase: FlightPhase) -> Vec<Rule>
pub fn standing_rules() -> Vec<Rule>
pub fn rule_gate_of(formula: &Formula) -> RuleGate
pub fn phase_policy_set(
    phase: FlightPhase,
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

<details><summary>Solution · Derive active policies from formulas</summary>

Append this block. Inspect the two kinds of membership separately. Session rules belong to one visit. Standing rules can retain a violation across the change even when their phase gate is now dormant. The gate determines which IDs appear in a handoff, while the verdict also affects the activity shown to the reader.

```rust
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
```

</details>

---

## Milestone 5 — Phased Policy Shifting (`PolicyHandoff`), Epoch Clamping & Flight Demo

**Goal:** Implement `PolicyHandoff` + `compute_policy_handoff`, wire the complete `PolicyEngine::step(frame) -> StepReport` pipeline (with `RuleEval::Paused` during arming and `t_enter` clamping on entry), and print a full scripted flight in `src/main.rs`.

**Design questions**
1. In `PolicyEngine::step(mut frame: SampleFrame) -> StepReport`, trace why this exact 5-step order matters:
   1. Record raw frame into `History` (initializing `t_start` on first frame).
   2. Run `automaton.update(&history, frame.t)`.
   3. Stamp `flight_phase_id` and `flight_phase_prev_id` onto the recorded frame in `History` (and if a transition fired, compute `PolicyHandoff`).
   4. Evaluate active `phase_session_rules(phase)` at `(frame.t, t_enter)` — or emit `RuleEval::Paused` when `pending_phase.is_some()`.
   5. Evaluate `standing_rules()` at `(frame.t, t_start)` and compute each rule's `RuleActivity`.
2. What breaks if you skip `RuleEval::Paused` during pending hysteresis (`t = 10s, 11s` as the aircraft accelerates to `135 kt` before `Surface -> DepartureClimb` confirms)?
3. In `adsbrust/examples/common/dynamic_stl.rs`, each phase session runs inside its own `DynamicGoverned` instance that skips `.ingest()` on a pending poll. In our single-`History` engine, what happens if a 1-tick glitch sets `pending_phase` (emitting `Paused`) and then reverts back to `Surface` on the next tick? How would an isolated session buffer fix that?
4. Why does `compute_policy_handoff` diff `from_set.all_rules()` against `to_set.all_rules()` instead of blindly listing all `from` rules as `retired` and all `to` rules as `activated`? (Think about a rule gated on `Or([DepartureClimb, TerminalApproach])`!)

**Definition of done**
All four unit test suites pass, plus `cargo run -p x_stl_phases --bin x_stl_phases` prints a clean timeline:
1. **`compute_policy_handoff`:**
   - On `DepartureClimb -> TerminalApproach` with the 4 standing rules (`phase_sessions_enabled = true`):
     - `retired == ["phase-dep-climb-rate", "phase-dep-speed-cap", "phase-climb-positive-rate"]`
     - `activated == ["phase-terminal-speed-cap", "phase-terminal-descent-rate", "phase-approach-speed-envelope"]`
     - `always_on_standing == 2`
   - Add a standing rule gated on `Or([flight_phase_id == 1.0, flight_phase_id == 5.0])` (`shared-terminal-cap`): verify it appears in **neither** `retired` nor `activated` during `DepartureClimb -> TerminalApproach`!
2. **Takeoff + debounced handoff + speed violation (`t = 0s, 6s, 10s, 11s, 13s, 21s, 22s`):**
   - `t = 0s`: `(alt_baro: 0, baro_rate: 0, gs: 20)` → acquires `Surface`.
   - `t = 6s`: `(0, 0, 25)` → `Surface`, `phase-taxi-speed == Satisfied(20.0)`.
   - `t = 10s`: `(120, 1200, 135)` → `pending_phase == Some(DepartureClimb)`, `phase-taxi-speed == Paused`!
   - `t = 11s`: `(220, 1400, 150)` → `pending_phase == Some(DepartureClimb)`, `phase-taxi-speed == Paused`!
   - `t = 13s`: `(500, 1500, 170)` → `PolicyHandoff` (`Surface -> DepartureClimb`, `Nominal`, `t_enter == 13s`):
     - `phase-dep-climb-rate == WarmingUp`
     - `phase-dep-speed-cap == WarmingUp`
     - `phase-climb-positive-rate == Satisfied(1300.0)` (`RuleActivity::Live`)
   - `t = 21s`: `(4_000, 1_200, 210)` → `phase-dep-climb-rate == Satisfied(1000.0)`, `phase-dep-speed-cap == Satisfied(40.0)`.
   - `t = 22s`: `(4_500, 1_200, 265)` → `phase-dep-speed-cap == Violated(-15.0)`, `terminal-speed-cap == Violated(-15.0)` (`RuleActivity::Live`).
3. **Approach vs. Terminal speed envelopes (`TerminalApproach` at `t = 0s..=8s`, `gs = 235.0`):**
   - `phase-terminal-speed-cap` (`gs < 250.0`) → `Satisfied(15.0)`
   - `phase-approach-speed-envelope` (`flight_phase_id == 5.0 -> gs < 220.0`) → `Violated(-15.0)` (`RuleActivity::Live`).
4. **Go-around reset & `AnomalousJump` handoff:**
   - **Go-around (`TerminalApproach -> DepartureClimb`):** Entering `DepartureClimb` at `t_enter = 8s` after `baro_rate = -1000` in `TerminalApproach` resets `t_enter = 8s` so `phase-dep-climb-rate` is `WarmingUp` on entry (never sees `-1000`).
   - **Anomalous jump (`Surface -> Cruise`):** Sustained teleport from `Surface` (`t = 0s: 0, 0, 15`) to `Cruise` (`t = 5s, 6s, 8s: 32_000, 0, 440`) emits `PolicyHandoff` at `t = 8s` with `kind == TransitionKind::AnomalousJump`, `retired == ["phase-taxi-speed"]`, `activated == ["phase-cruise-level-hold"]`, `always_on_standing == 2`.
5. **CLI demo (`cargo run -p x_stl_phases --bin x_stl_phases`):**
   - Script a full flight (`Surface` → `DepartureClimb` → `EnrouteClimb` → `Cruise` → `EnrouteDescent` → `TerminalApproach` → `GoAround` → `DepartureClimb` → `TerminalApproach` → `Surface`) and print phase transitions, `SEAMLESS HANDOFF` diffs (`-retired -> +activated`), and active rule verdicts.

<details><summary>Hint 1 — nudge</summary>

Give `History` a small `latest_mut(&mut self) -> Option<&mut SampleFrame>` helper so `PolicyEngine::step` can append the raw frame, update `self.automaton`, and immediately stamp `flight_phase_id` and `flight_phase_prev_id` onto the stored frame before evaluating rules. Keep `PolicyEngine` fields split cleanly (`history`, `automaton`, `standing`, `standing_gates`, `t_start`, `phase_sessions_enabled`) so evaluating rules borrows `&self.history` immutably without aliasing `&mut self`.

</details>

<details><summary>Hint 2 — API pointers</summary>

- `Vec::last_mut()` on `History`'s inner `Vec<SampleFrame>` for stamping `flight_phase_id` after `automaton.update`
- Derive `PartialEq` (without `Eq`) on `RuleEval` / `RuleStatus` / `StepReport` because they hold `f64`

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

pub fn compute_policy_handoff(
    tr: &PhaseTransition,
    standing_gates: &BTreeMap<String, RuleGate>,
    phase_sessions_enabled: bool,
) -> PolicyHandoff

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

pub struct PolicyEngine { /* history, automaton, standing, standing_gates, t_start, phase_sessions_enabled */ }

impl PolicyEngine {
    pub fn new(hysteresis: Duration, phase_sessions_enabled: bool) -> Self;
    pub fn step(&mut self, frame: SampleFrame) -> StepReport;
    pub fn policy_sets(&self) -> [PhasePolicySet; 6];
}
```

</details>

<details><summary>Solution · Commit a handoff and replay the flight</summary>

Replace the old `Core` declaration and its first `impl Core` block with the updated versions at the start of this answer. Keep the separate `evidence` implementation from milestone 3. Append everything starting at `PolicyHandoff`, including its derive attribute, at file scope. Run the tests again, then use `rustc --edition 2024 answer.rs -o answer && ./answer`.

Both legal and anomalous transitions reach `Core::enter`. That single operation resets the session epoch and records the handoff. The next input clears the event so it prints once. The policy engine evaluates standing rules from the start of the flight. The ten-second retention floor covers the longest supplied policy. Increase it if you add a longer or nested rule.

```rust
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

---

## Compiler errors you'll probably meet

- **E0072 — recursive type `Formula` has infinite size.**
  Hitting this on `Not(Formula)` or `Implies(Formula, Formula)` means you forgot `Box<Formula>`. A Rust `enum` needs a statically known size; `Box<Formula>` puts the child on the heap behind a pointer. (`Vec<Formula>` inside `And`/`Or` is already heap-indirected.)
- **E0502 / E0499 — cannot borrow `self.history` as immutable because `self` is borrowed as mutable.**
  Taking `&mut self` in helper methods borrows *every* field of `PolicyEngine` exclusively. Pass individual fields (`&self.history`, `&self.automaton`) to helper functions so Rust sees disjoint field borrows.
- **E0277 — the trait bound `FlightPhase: Ord` / `FlightPhase: Hash` is not satisfied.**
  `BTreeSet<FlightPhase>` needs `Ord, PartialOrd`; `HashMap<FlightPhase, _>` needs `Hash, Eq`.
- **E0277 — the trait `Eq` cannot be implemented for `RuleEval` / `StepReport`.**
  Because `f64` has `NaN`, `f64` implements `PartialEq`, not `Eq`. Derive `PartialEq` (without `Eq`) on structs containing `f64`.
- **E0308 — mismatched types (`Option<f64>` vs `f64`).**
  `eval_at` returns `Option<f64>` (`None` = warming up / missing sample). Propagate `None` with `?` inside `eval_at`, and convert at the `StepReport` boundary into `RuleEval::{WarmingUp, Satisfied, Violated}`.

---

## Stretch goals

1. **Try the compile-time typestate edition:** Now that your runtime FSA works, open [`TUTORIAL-TYPESTATE.md`](TUTORIAL-TYPESTATE.md) and encode the 6 phases and 16 legal edges using `PhantomData<fn() -> S>`, `CanTransitionTo`, and `GuardProof` tokens.
2. **Non-vacuous implication tracker (`ActiveOk` / `TestedOk` / `ArmedVacuous`):** Track antecedent hits per `(FlightPhase, rule_id)` inside `PolicyEngine` so `Armed` rules distinguish "never exercised yet (`ArmedVacuous`)" from "exercised earlier in the flight (`TestedOk { hits }`)".
3. **Active obligations (`session_next`) & `sorry` audits:** Add forward countdowns (`Pending` → `Fulfilled` | `Expired`) when a threshold triggers (like `baro_rate < -1500.0` on approach) and audit `Formula` trees against known channel schemas for proxy assumptions like `gs` standing in for indicated airspeed (`gs-not-ias`).
4. **Dynamic `McpEpoch` child sessions:** Fork a child `TargetAltEpoch` policy alongside `PhasePolicySet` whenever `nav_altitude_mcp` shifts by more than `200 ft` (matching `adsbrust`'s `McpEpochSpec`).
5. **Bounded rolling history:** Compute `max_past_horizon(f)` across all guard and policy formulas at startup and prune frames strictly older than `now - max_past_horizon` (keeping the single latest ZOH anchor frame at or before `lo`).


## Complete program

<details><summary>Solution · Full runtime aircraft monitor and tests</summary>

This is the entire [runnable example](examples/runtime.rs). From the workspace root, run `cargo test -p x_stl_phases --example runtime` and `cargo run -p x_stl_phases --example runtime`. Compare the handoffs with the other aircraft edition. Both should print the same eight changes, including a go-around.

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
#[derive(Default)]
struct PhaseAutomaton {
    core: Core,
    current: FlightPhase,
}
impl PhaseAutomaton {
    fn step(&mut self, f: SampleFrame, hold: u64) {
        let target = self.core.ingest(f, hold);
        if target != self.current && target != Unknown {
            if let Some(rho) = self.core.evidence(target, hold) {
                self.core.enter(self.current, target, rho);
                self.current = target;
            } else {
                self.core.pending = Some(target);
            }
        }
        self.core.stamp(self.current);
    }
}
type Machine = PhaseAutomaton;
impl Machine {
    fn feed(mut self, f: SampleFrame, hold: u64) -> Self {
        self.step(f, hold);
        self
    }
    fn view(&self) -> (FlightPhase, &Core) {
        (self.current, &self.core)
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
