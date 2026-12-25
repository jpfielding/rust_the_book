# Foundations — Complete coordinator

← [07 · Orchestrate phase changes](07-phases.md) · [Chapters](README.md) · [Streaming comparison](../streaming/README.md)

Run your practice binary from the workspace root. The complete implementation is folded below.

```sh
cargo test -p x_stl_phases --bin foundations
cargo run -p x_stl_phases --bin foundations
```

## Expected replay

```text
0s  Transit  Stay
3s  Transit  Wait
5s  Transit  Stay
6s  Inspecting  Switch
7s  Inspecting  Stay
8s  Inspecting  Wait
9s  Transit  Switch
```

The timer alone changes the phase at second 6. At second 9, the rangefinder alone ends inspection. Try removing the reading at second 5 from the wheel encoder. The coordinator then lacks fresh speed evidence at second 6.

<details><summary>Solution · Complete program and tests</summary>

```rust
// 00 — Channels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Channel {
    Distance,
    Speed,
}
use Channel::{Distance, Speed};

impl Channel {
    fn unit(self) -> &'static str {
        match self {
            Distance => "m",
            Speed => "cm/s",
        }
    }
}

#[test]
fn units_follow_the_channel() {
    assert_eq!(Distance.unit(), "m");
    assert_eq!(Speed.unit(), "cm/s");
}

// 01 — Samples
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sample {
    at: u64,
    value: u32,
}

#[test]
fn zero_is_an_observation() {
    let stopped = Sample { at: 5, value: 0 };
    assert_ne!(Some(stopped), None);
    assert_eq!(stopped.at, 5);
}

// 02 — Signals
#[derive(Debug, PartialEq, Eq)]
struct OutOfOrder;

use std::collections::VecDeque;
struct Signal {
    channel: Channel,
    samples: VecDeque<Sample>,
}
impl Signal {
    fn new(channel: Channel) -> Self {
        Self {
            channel,
            samples: VecDeque::new(),
        }
    }
    fn push(&mut self, s: Sample) -> Result<(), OutOfOrder> {
        if self.samples.back().is_some_and(|last| s.at <= last.at) {
            return Err(OutOfOrder);
        }
        self.samples.push_back(s);
        Ok(())
    }
}

#[test]
fn reject_backwards_time() -> Result<(), OutOfOrder> {
    let mut speed = Signal::new(Speed);
    speed.push(Sample { at: 2, value: 30 })?;
    for at in [2, 1] {
        assert_eq!(speed.push(Sample { at, value: 5 }), Err(OutOfOrder));
    }
    assert_eq!(speed.samples.len(), 1);
    Ok(())
}

// 03 — Independent producers
#[derive(Debug, Clone, Copy)]
enum Source {
    Rangefinder,
    WheelEncoder,
}
use Source::{Rangefinder, WheelEncoder};
impl Source {
    fn channel(self) -> Channel {
        match self {
            Rangefinder => Distance,
            WheelEncoder => Speed,
        }
    }
}
#[derive(Debug, Clone, Copy)]
struct Event {
    source: Source,
    sample: Sample,
}
fn event(source: Source, at: u64, value: u32) -> Event {
    Event {
        source,
        sample: Sample { at, value },
    }
}

struct Trace {
    distance: Signal,
    speed: Signal,
}
impl Trace {
    fn new() -> Self {
        Self {
            distance: Signal::new(Distance),
            speed: Signal::new(Speed),
        }
    }
    fn ingest(&mut self, e: Event) -> Result<(), OutOfOrder> {
        let signal = match e.source.channel() {
            Distance => &mut self.distance,
            Speed => &mut self.speed,
        };
        signal.push(e.sample)
    }
}
#[test]
fn independent_clocks() -> Result<(), OutOfOrder> {
    let mut trace = Trace::new();
    trace.ingest(event(WheelEncoder, 4, 5))?;
    trace.ingest(event(Rangefinder, 3, 2))?;
    trace.ingest(event(Rangefinder, 4, 1))?;
    assert_eq!(trace.speed.samples.len(), 1);
    assert_eq!(trace.distance.samples.len(), 2);
    assert_eq!(trace.ingest(event(WheelEncoder, 3, 80)), Err(OutOfOrder));
    Ok(())
}

// 04 — Bounded history
const LOOKBACK: u64 = 2;
const BUFFER_LIMIT: usize = LOOKBACK as usize + 2;
#[derive(Debug, PartialEq, Eq)]
enum InputError {
    Late,
    OutOfOrder,
    Full,
}
struct History {
    trace: Trace,
    closed: Option<u64>,
}
impl History {
    fn new() -> Self {
        Self {
            trace: Trace::new(),
            closed: None,
        }
    }
    fn accept(&mut self, e: Event) -> Result<(), InputError> {
        if self.closed.is_some_and(|t| e.sample.at <= t) {
            return Err(InputError::Late);
        }
        let signal = match e.source.channel() {
            Distance => &self.trace.distance,
            Speed => &self.trace.speed,
        };
        if signal.samples.len() >= BUFFER_LIMIT {
            return Err(InputError::Full);
        }
        self.trace.ingest(e).map_err(|_| InputError::OutOfOrder)
    }
    fn close(&mut self, t: u64) -> Result<(), InputError> {
        if self.closed.is_some_and(|last| t <= last) {
            return Err(InputError::Late);
        }
        let cutoff = t.saturating_sub(LOOKBACK);
        for signal in [&mut self.trace.distance, &mut self.trace.speed] {
            while signal.samples.get(1).is_some_and(|s| s.at <= cutoff) {
                signal.samples.pop_front();
            }
        }
        self.closed = Some(t);
        Ok(())
    }
}
#[test]
fn prune_each_signal_separately() -> Result<(), InputError> {
    let mut h = History::new();
    h.accept(event(Rangefinder, 1, 2))?;
    for t in 2..=5 {
        h.accept(event(WheelEncoder, t, 5))?;
    }
    assert_eq!(h.accept(event(WheelEncoder, 6, 0)), Err(InputError::Full));
    h.close(5)?;
    assert_eq!(h.trace.speed.samples[0].at, 3);
    assert_eq!(h.trace.distance.samples[0].at, 1);
    assert_eq!(h.accept(event(Rangefinder, 4, 8)), Err(InputError::Late));
    h.accept(event(WheelEncoder, 6, 0))?;
    Ok(())
}

// 05 — As-of lookup
#[derive(Debug, PartialEq, Eq)]
enum Reading {
    Missing,
    Stale(Sample),
    Fresh(Sample),
}
impl Signal {
    fn at(&self, t: u64) -> Reading {
        let max_age = match self.channel {
            Distance => 2,
            Speed => 1,
        };
        match self.samples.iter().rev().find(|s| s.at <= t).copied() {
            None => Reading::Missing,
            Some(s) if t - s.at > max_age => Reading::Stale(s),
            Some(s) => Reading::Fresh(s),
        }
    }
}
#[test]
fn no_future_or_expired_values() -> Result<(), OutOfOrder> {
    let mut speed = Signal::new(Speed);
    let s = Sample { at: 4, value: 5 };
    speed.push(s)?;
    speed.push(Sample { at: 8, value: 60 })?;
    assert_eq!(speed.at(3), Reading::Missing);
    assert_eq!(speed.at(5), Reading::Fresh(s));
    assert_eq!(speed.at(6), Reading::Stale(s));
    Ok(())
}

// 06 — Coordinate a decision
#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Wait,
    Stay,
    Switch,
}
fn slow_margin(speed: &Signal, t: u64) -> Option<i64> {
    let start = t.checked_sub(LOOKBACK)?;
    let mut worst = i64::MAX;
    for second in start..=t {
        let Reading::Fresh(sample) = speed.at(second) else {
            return None;
        };
        worst = worst.min(10 - i64::from(sample.value));
    }
    Some(worst)
}
fn arrival(trace: &Trace, t: u64) -> Decision {
    match trace.distance.at(t) {
        Reading::Fresh(d) if d.value > 2 => Decision::Stay,
        Reading::Fresh(_) => match slow_margin(&trace.speed, t) {
            Some(m) if m >= 0 => Decision::Switch,
            Some(_) => Decision::Stay,
            None => Decision::Wait,
        },
        _ => Decision::Wait,
    }
}
#[test]
fn evidence_must_cover_the_window() -> Result<(), OutOfOrder> {
    let mut trace = Trace::new();
    trace.ingest(event(Rangefinder, 5, 1))?;
    trace.ingest(event(WheelEncoder, 4, 5))?;
    assert_eq!(arrival(&trace, 6), Decision::Wait);
    trace.ingest(event(WheelEncoder, 5, 0))?;
    assert_eq!(slow_margin(&trace.speed, 6), Some(5));
    assert_eq!(arrival(&trace, 6), Decision::Switch);
    assert_eq!(arrival(&trace, 8), Decision::Wait);
    Ok(())
}

// 07 — Orchestrate phases
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Transit,
    Inspecting,
}
use Phase::{Inspecting, Transit};
struct Coordinator {
    phase: Phase,
    history: History,
}
impl Coordinator {
    fn new() -> Self {
        Self {
            phase: Transit,
            history: History::new(),
        }
    }
    fn evaluate(&mut self, t: u64) -> Result<Decision, InputError> {
        self.history.close(t)?;
        let trace = &self.history.trace;
        let decision = match self.phase {
            Transit => arrival(trace, t),
            Inspecting => match trace.distance.at(t) {
                Reading::Fresh(d) if d.value > 2 => Decision::Switch,
                Reading::Fresh(_) => Decision::Stay,
                _ => Decision::Wait,
            },
        };
        if decision == Decision::Switch {
            self.phase = match self.phase {
                Transit => Inspecting,
                Inspecting => Transit,
            };
        }
        Ok(decision)
    }
}
enum Message {
    Observe(Event),
    Evaluate(u64),
}
fn trip() -> Vec<Message> {
    use Message::*;
    vec![
        Observe(event(Rangefinder, 0, 9)),
        Evaluate(0),
        Observe(event(WheelEncoder, 2, 30)),
        Observe(event(WheelEncoder, 4, 5)),
        Observe(event(Rangefinder, 3, 2)),
        Evaluate(3),
        Observe(event(Rangefinder, 5, 1)),
        Observe(event(WheelEncoder, 5, 0)),
        Evaluate(5),
        Evaluate(6),
        Evaluate(7),
        Evaluate(8),
        Observe(event(Rangefinder, 9, 5)),
        Evaluate(9),
    ]
}
fn replay() -> Result<Vec<(u64, Phase, Decision)>, InputError> {
    let mut c = Coordinator::new();
    let mut reports = Vec::new();
    for message in trip() {
        match message {
            Message::Observe(e) => c.history.accept(e)?,
            Message::Evaluate(t) => {
                let decision = c.evaluate(t)?;
                reports.push((t, c.phase, decision));
            }
        }
    }
    Ok(reports)
}
fn main() -> Result<(), InputError> {
    for (t, phase, decision) in replay()? {
        println!("{t}s  {phase:?}  {decision:?}");
    }
    Ok(())
}
#[test]
fn timers_and_phase_dependencies() -> Result<(), InputError> {
    use Decision::*;
    assert_eq!(
        replay()?,
        [
            (0, Transit, Stay),
            (3, Transit, Wait),
            (5, Transit, Stay),
            (6, Inspecting, Switch),
            (7, Inspecting, Stay),
            (8, Inspecting, Wait),
            (9, Transit, Switch)
        ]
    );
    Ok(())
}
#[test]
fn same_time_sources_commute() -> Result<(), InputError> {
    let a = event(Rangefinder, 5, 1);
    let b = event(WheelEncoder, 5, 0);
    for order in [[a, b], [b, a]] {
        let mut c = Coordinator::new();
        c.history.accept(event(WheelEncoder, 4, 5))?;
        for e in order {
            c.history.accept(e)?;
        }
        assert_eq!(c.evaluate(6)?, Decision::Switch);
        assert_eq!(c.evaluate(6), Err(InputError::Late));
        assert_eq!(c.phase, Inspecting);
    }
    Ok(())
}
```

</details>
