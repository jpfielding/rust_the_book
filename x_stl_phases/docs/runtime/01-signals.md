# Runtime enum 01 — Read a signal between samples

← [00 · Set up the aircraft replay](00-setup.md) · [Chapters](README.md) · [02 · Classify a flight and change phase](02-transitions.md) →

**What you'll have at the end** — A speed check that catches a violation between observations.

**Before you start** — Continue from [00 · Set up the aircraft replay](00-setup.md).

**Where your code goes** — `x_stl_phases/src/bin/runtime.rs`. Keep the empty `main`. Add types and functions at file scope. Run commands from the workspace root.

## 1. Represent a sample

You observe 50 knots at second 0 and 25 knots at second 2. At second 4, ask whether speed stayed below 45 knots for the last three seconds. Checking only the recorded sample at second 2 would miss the violation. At second 1, the last known speed was still 50. This is the reason to implement held values before writing any phase code.

Wrap `Duration` in `Timestamp` and derive ordering. Write `sec` and `frame` so a test can say `frame(2, 0., 0., 25.)`. A frame owns a timestamp and a map from static channel names to floating-point values. Start with `alt_baro`, `baro_rate` and `gs`.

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
```

## 2. Hold a value across a gap

Build `History` around `VecDeque<SampleFrame>`. In `push`, require increasing time. Keep a predecessor at the retention boundary and carry sparse values forward before eviction. In `get`, search backward for the latest observation of the requested channel at or before the query time. Check that a 50-knot observation at second 0 still reads 50 at second 1.

```rust
#[derive(Default)]
struct History(VecDeque<SampleFrame>);
impl History {
    fn push(&mut self, f: SampleFrame, horizon: Duration) { todo!() }
    fn get(&self, t: Timestamp, key: Name) -> Option<f64> { todo!() }
}
```

**Try it now.** Push speed 50 at second 0, then 25 at second 2. Assert that `h.get(sec(1), "gs")` returns `Some(50.)`. Once that passes, move on to formulas.

## 3. Evaluate one predicate, then a window

Define `Op` and `Formula` using the [quantitative rules](reference.md). Start `eval_at` with atoms, then add negation, conjunction, disjunction and implication. Use `Box` for a single child and `Vec` for a list. Add `past` as a constructor for `Historically`. For both temporal operators, check the epoch before subtracting time, probe the held value at the lower bound, then fold over later samples. Propagate missing values with `?`.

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
    Historically(Duration, Box<Formula>),
    #[cfg_attr(not(test), allow(dead_code))]
    Once(Duration, Box<Formula>),
}
use Formula::*;
fn past(seconds: u64, f: Formula) -> Formula { todo!() }
fn eval_at(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> Option<f64> {
    todo!()
}
```

## 4. Add a regression test

Place this test at file scope. The folded solution includes it too. Keep one copy of each definition if you use the solution.

```rust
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

## Check your work

```sh
cargo test -p x_stl_phases --bin runtime
```

The three-second check at second 4 returns −5. With an epoch of 2 it is still warming.

## Compare your work

<details><summary>Hint 1 · Reasoning</summary>

Draw the window from second 1 to second 4. Which observation owns the first second?

</details>

<details><summary>Hint 2 · Rust APIs</summary>

Try `Duration::checked_sub`, `VecDeque::back` and `Iterator::try_fold`.

</details>

<details><summary>Hint 3 · Design</summary>

`eval_at(f: &Formula, h: &History, t: Timestamp, epoch: Timestamp) -> Option<f64>` returns one margin.

</details>

<details><summary>Solution · Evaluate a held sample at the window boundary</summary>

Append this block after the setup code. Keep the empty `main` until chapter 05.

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

← [00 · Set up the aircraft replay](00-setup.md) · [Chapters](README.md) · [02 · Classify a flight and change phase](02-transitions.md) →
