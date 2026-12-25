# Typestate 00 — Bind three independent producers

[All tracks](../README.md) · [Chapters](README.md) · [01 · Keep and query separate histories](01-signals.md) →

**What you'll have at the end** — Separate incoming telemetry from requests to evaluate.

**Before you start** — Start here.

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Create this file if needed. Keep an empty `fn main() {}` until chapter 05.

## 1. Give every producer a binding

Use one monitor per aircraft. The input adapter has already normalized timestamps to elapsed whole seconds and values to the units below. Messages may arrive out of order **across** channels. Their timestamps must increase within each channel.

| Producer | Name used by formulas | Units |
|---|---|---|
| Altimeter | `alt_baro` | feet |
| Variometer | `baro_rate` | feet per minute |
| GPS | `gs` | knots |

## 2. Separate observations from decisions

A reading carries exactly one sample. A timer carries only a timestamp. For example, a vertical-rate observation stamped 5 can arrive before an altitude observation stamped 4. Neither one asks for a phase change.

```rust
type Name = &'static str;
type Timestamp = u64;
#[derive(Debug, Clone, Copy)]
enum Source { Altimeter, Variometer, Gps }
use Source::*;
impl Source {
    fn channel(self) -> Name { todo!() }
}
#[derive(Debug, Clone, Copy)]
struct Sample { at: Timestamp, value: f64 }
#[derive(Debug, Clone, Copy)]
enum Message { Observe(Source, Sample), Evaluate(Timestamp) }
use Message::*;
fn reading(source: Source, at: Timestamp, value: f64) -> Message { todo!() }
```

## 3. Try a message sequence

Implement the binding with an exhaustive match. Have `reading` construct `Observe`. Write a three-item array with `reading(Variometer, 5, 900.)`, `reading(Altimeter, 4, 120.)` and `Evaluate(5)`. The third item is the only decision. Chapter 02 will use this exact ordering.

## Check your work

Add the tests below at file scope. Keep one copy of each test. Run these commands from the workspace root.

```rust
#[test]
fn source_binding() {
    assert_eq!(Altimeter.channel(), "alt_baro");
    assert_eq!(Variometer.channel(), "baro_rate");
    assert_eq!(Gps.channel(), "gs");
}
```

```sh
cargo test -p x_stl_phases --bin typestate
```

Each producer maps to exactly one channel.

<details><summary>Hint · What to check first</summary>

The source chooses the channel. Keep derived phase IDs out of the producer enum.

</details>

<details><summary>Solution · Bind three independent producers</summary>

Keep the empty main alongside these items. The block includes this chapter’s tests and replaces its partial snippets.

```rust
// 00 — One aircraft, three producers
use std::collections::{BTreeMap, VecDeque};
type Name = &'static str;
type Timestamp = u64;

#[derive(Debug, Clone, Copy)]
enum Source {
    Altimeter,
    Variometer,
    Gps,
}
use Source::*;
impl Source {
    fn channel(self) -> Name {
        match self {
            Altimeter => "alt_baro",
            Variometer => "baro_rate",
            Gps => "gs",
        }
    }
}
#[derive(Debug, Clone, Copy)]
struct Sample {
    at: Timestamp,
    value: f64,
}
#[derive(Debug, Clone, Copy)]
enum Message {
    Observe(Source, Sample),
    Evaluate(Timestamp),
}
use Message::*;
fn reading(source: Source, at: Timestamp, value: f64) -> Message {
    Observe(source, Sample { at, value })
}
#[test]
fn source_binding() {
    assert_eq!(Altimeter.channel(), "alt_baro");
    assert_eq!(Variometer.channel(), "baro_rate");
    assert_eq!(Gps.channel(), "gs");
}
```

</details>

---

[All tracks](../README.md) · [Chapters](README.md) · [01 · Keep and query separate histories](01-signals.md) →
