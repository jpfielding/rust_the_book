# Runtime enum — Troubleshooting and extensions

[Chapters](README.md) · [Complete program](complete.md)

## Compiler errors


- **E0072 — recursive type `Formula` has infinite size.**
  Hitting this on `Not(Formula)` or `Implies(Formula, Formula)` means you forgot `Box<Formula>`. A Rust `enum` needs a statically known size; `Box<Formula>` puts the child on the heap behind a pointer. (`Vec<Formula>` inside `And`/`Or` is already heap-indirected.)
- **E0502 / E0499 — cannot borrow `self.history` as immutable because `self` is borrowed as mutable.**
  Taking `&mut self` in helper methods borrows *every* field of `PolicyEngine` exclusively. Pass individual fields (`&self.history`, `&self.automaton`) to helper functions so Rust sees disjoint field borrows.
- **E0277 — the trait bound `FlightPhase: Ord` / `FlightPhase: Hash` is not satisfied.**
  `BTreeSet<FlightPhase>` needs `Ord, PartialOrd`; `HashMap<FlightPhase, _>` needs `Hash, Eq`.
- **E0277 — the trait `Eq` cannot be implemented for `RuleEval` / `StepReport`.**
  Because `f64` has `NaN`, `f64` implements `PartialEq`, not `Eq`. Derive `PartialEq` (without `Eq`) on structs containing `f64`.
- **E0308 — mismatched types (`Option<f64>` vs `f64`).**
  `eval_at` returns `Option<f64>` (`None` = warming up / missing sample). Propagate `None` with `?` inside `eval_at`, and convert at the `StepReport` boundary into `RuleEval::{WarmingUp, Unavailable, Satisfied, Violated}`.

---

## Stretch goals

1. **Try the compile-time typestate edition:** Now that your runtime FSA works, open [typestate](../typestate/README.md) and encode the 6 phases and 16 legal edges using `PhantomData<fn() -> S>`, `CanTransitionTo`, and `GuardProof` tokens.
2. **Non-vacuous implication tracker (`ActiveOk` / `TestedOk` / `ArmedVacuous`):** Track antecedent hits per `(FlightPhase, rule_id)` inside `PolicyEngine` so `Armed` rules distinguish "never exercised yet (`ArmedVacuous`)" from "exercised earlier in the flight (`TestedOk { hits }`)".
3. **Active obligations (`session_next`) & `sorry` audits:** Add forward countdowns (`Pending` → `Fulfilled` | `Expired`) when a threshold triggers (like `baro_rate < -1500.0` on approach) and audit `Formula` trees against known channel schemas for proxy assumptions like `gs` standing in for indicated airspeed (`gs-not-ias`).
4. **Dynamic `McpEpoch` child sessions:** Fork a child `TargetAltEpoch` policy alongside `PhasePolicySet` whenever `nav_altitude_mcp` shifts by more than `200 ft` (matching `adsbrust`'s `McpEpochSpec`).
5. **Bounded rolling history:** Compute `max_past_horizon(f)` across all guard and policy formulas at startup and prune each signal’s samples strictly older than `now - max_past_horizon` (keeping the single latest ZOH anchor sample at or before `lo`).


## Exercise the coordinator

1. Deliver the second-5 altitude before the second-6 GPS observation. Confirm that reports are unchanged when both precede the same deadline.
2. Move that altitude update past the deadline. Assert `Late` and check the last committed phase.
3. Remove GPS during cruise. Altitude and rate still identify Cruise. Check the speed policy separately when GPS expires.
4. Give a second aircraft its own machine and interleave events. Verify that an observation from one cannot complete the other’s guard.
