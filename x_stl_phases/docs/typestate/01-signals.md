# Typestate 01 — Keep and query separate histories

← [00 · Bind three independent producers](00-setup.md) · [Chapters](README.md) · [02 · Require proof for each legal transition](02-transitions.md) →

**What you'll have at the end** — Evaluate a speed window without borrowing future or stale readings.

**Before you start** — Continue from [00 · Bind three independent producers](00-setup.md).

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Keep the producer types. Add history and formula evaluation.

## 1. Route and validate one observation

Use `BTreeMap<Name, VecDeque<Sample>>` as the trace. One deque per channel lets GPS update without changing the order of altitude samples. Import both collections from `std::collections`.

```rust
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
    fn accept(&mut self, source: Source, s: Sample) -> Result<(), InputError> { todo!() }
    fn close(&mut self, t: Timestamp) -> Result<(), InputError> { todo!() }
    fn at(&self, key: Name, t: Timestamp) -> Reading { todo!() }
    fn get(&self, t: Timestamp, key: Name) -> Option<f64> { todo!() }
}
```

Reject non-finite values, observations at or before closed time, and non-increasing timestamps in the selected queue. Reject overflow before appending. Keep other queues untouched.

## 2. Close time and prune each ring

A timer is a deadline. Reject repeated or decreasing deadlines. Keep the newest observation at or before `t.saturating_sub(LOOKBACK)` and every later one. While the **second** sample is still at or before the cutoff, pop the first. Do this independently per channel. Store the deadline in `closed`. The [reference](reference.md) explains the twelve-slot limit and what happens when a source runs ahead.

## 3. Read only available evidence

For `at`, find the newest sample at or before the query. Return Missing when absent. A GPS reading lasts ten seconds and the other instruments last eight. At the exact age limit the value is fresh. The phase channels introduced next chapter hold until updated. Use `get` to expose only fresh values as `Some`. Query within the retained lookback.

**Checkpoint.** Add `separate_rings` from below now. Run it before adding formulas.

## 4. Evaluate a past-time rule

```rust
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
fn past(seconds: u64, f: Formula) -> Formula { todo!() }
fn eval_at(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> Option<f64> { todo!() }
```

Implement atoms and Boolean operators using the [margin table](reference.md). Build `past` with `Historically`. For each window, use checked subtraction and reject a start before the epoch. Probe **every integer second**, including both ends. A sensor can expire between observations. Use minimum for Historically and maximum for Once, propagating missing input.

At second 4, the last three seconds start at 1. Speed was 50 at 0 and 25 at 2. The held speed at 1 violates a 45-knot cap by 5. Checking only observation times would miss it.

## Check your work

Add the tests below at file scope. Keep one copy of each test. Run these commands from the workspace root.

```rust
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
```

```sh
cargo test -p x_stl_phases --bin typestate
```

A sample stamped 4 is invisible at 3. A gap in coverage produces no margin even if the endpoint is fresh.

<details><summary>Hint · What to check first</summary>

Use `iter().rev().find(...)` on the selected queue. Only subtract the timestamp after excluding future observations.

</details>

<details><summary>Solution · Keep and query separate histories</summary>

Add these items alongside chapter 00. The block includes this chapter’s tests and replaces its partial snippets.

```rust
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
```

</details>

---

← [00 · Bind three independent producers](00-setup.md) · [Chapters](README.md) · [02 · Require proof for each legal transition](02-transitions.md) →
