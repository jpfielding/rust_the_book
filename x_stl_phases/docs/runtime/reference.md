# Runtime enum — Flight reference

[Chapters](README.md) · [Start here](00-setup.md)

Use seconds for time, feet for altitude, feet per minute for vertical rate and knots for speed. Both aircraft tutorial tracks use this contract. The sample ages and limits are illustrative exercise settings.

## Observable & Stamped `f64` Channels
| Channel | Meaning | Units | Source |
|---|---|---|---|
| `alt_baro` | Barometric altitude (`0.0` on surface) | ft | Altimeter · age ≤ 8 s |
| `baro_rate` | Vertical rate (`+` climb, `-` descent) | fpm | Variometer · age ≤ 8 s |
| `gs` | Ground speed | kt | GPS · age ≤ 10 s |
| `flight_phase_id` | Current FSA phase ID (`-1.0` Unknown, `0.0..=5.0`) | enum id | Stamped by FSA after phase update |
| `flight_phase_prev_id` | Previous confirmed phase ID (`-1.0` if none) | enum id | Stamped by FSA after phase update |

## Decision contract

- Normalize event time to whole seconds on one aircraft timeline. Each source must advance its own clock strictly. Different sources may arrive in any order and share a timestamp.
- An evaluation closes time through its timestamp. Later messages for a closed second are rejected. Future observations remain buffered. No watermark or waiting for a slow producer is implied.
- Keep ten seconds of history per channel and a predecessor at the boundary. With integer time that requires up to eleven retained observations. A twelfth slot permits an additional queued reading. Excess input returns `Full`. The replay propagates errors.
- Raw signals expire independently. Phase IDs are derived state. They hold until the next decision. No usable candidate means `waiting` with the last confirmed phase retained. A known different candidate still awaiting proof sets `pending` instead. Both pause session rules. Standing rules keep evaluating.
- All formulas use strict missing-value propagation. For example, the low-altitude airborne disjunction reads both altitude and ground speed. High-altitude cruise needs only altitude and vertical rate.

## 6-Phase Aircraft Ribbon (`FlightPhase`)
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

**Boundary tie-break rule (`classify_phase`):** For every interior point in `(alt_baro, baro_rate, gs)` space, exactly one guard has strictly positive robustness `rho > 0.0`. On exact threshold boundaries where one or more guards tie at `rho == 0.0`, prefer any phase with `rho > 0.0`, and otherwise pick the first guard with `rho >= 0.0` in order: `[Cruise, EnrouteClimb, EnrouteDescent, TerminalApproach, DepartureClimb, Surface]`. For example, 10,000 feet and +250 feet per minute select Cruise.

## Transition Classification (`TransitionKind`)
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

## Phase-Scoped Session Rules (Activated on Entry, Retired on Exit)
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

## Standing Rules & AST-Derived `RuleGate`s
| Rule ID | Formula | Derived `RuleGate` |
|---|---|---|
| `vertical-rate-envelope` | `Historically[0, 10s](baro_rate > -4000.0 && baro_rate < 4000.0)` | `Always` |
| `terminal-speed-cap` | `Historically[0, 10s](Implies(alt_baro < 10_000.0, gs < 250.0))` | `Conditional` |
| `phase-climb-positive-rate` | `Historically[0, 6s](Implies(flight_phase_id == 1.0, baro_rate > 200.0))` | `Phases([DepartureClimb])` |
| `phase-approach-speed-envelope` | `Historically[0, 8s](Implies(flight_phase_id == 5.0, gs < 220.0))` | `Phases([TerminalApproach])` |

## Resulting `PhasePolicySet` Sizes (with `phase_sessions_enabled = true`)
- `Surface`: `1` (`phase-taxi-speed`)
- `DepartureClimb`: `3` (`phase-dep-climb-rate`, `phase-dep-speed-cap`, `phase-climb-positive-rate`)
- `EnrouteClimb`: `1` (`phase-enroute-climb-rate`)
- `Cruise`: `1` (`phase-cruise-level-hold`)
- `EnrouteDescent`: `1` (`phase-enroute-descent-rate`)
- `TerminalApproach`: `3` (`phase-terminal-speed-cap`, `phase-terminal-descent-rate`, `phase-approach-speed-envelope`)
- `always_on_standing`: `2` (`vertical-rate-envelope`, `terminal-speed-cap`)

## STL Quantitative Semantics & Clamping Rules
- `Gt` / `Ge`: `v - threshold`; `Lt` / `Le`: `threshold - v`.
- `Eq`: `if (v - threshold).abs() < 1e-6 { f64::INFINITY } else { f64::NEG_INFINITY }`.
- `Not(f)`: `-rho(f)`
- `And(fs)`: minimum over children (`f64::INFINITY` if empty)
- `Or(fs)`: maximum over children (`f64::NEG_INFINITY` if empty)
- `Implies(ante, cons)`: `(-rho(ante)).max(rho(cons))` *(kept as a distinct AST variant so `RuleGate` and `RuleActivity` can inspect `ante` directly)*
- `Historically { window: W, child }` / `Once { window: W, child }` at `(t, epoch_start)`:
  - If `t < epoch_start + W`, return `None` (`WarmingUp`).
  - Evaluate the child at **every integer second** from `t − W` through `t`, inclusive. A held value can expire even without an update. Fold with minimum for Historically or maximum for Once. Propagate missing evidence.
  - The supplied policy windows are single-level. At report time, insufficient time since the relevant epoch gives `WarmingUp`. A full window with missing or stale evidence gives `Unavailable`.
