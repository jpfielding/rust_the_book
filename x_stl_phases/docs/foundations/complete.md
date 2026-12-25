# Foundations — Complete program

← [07 · Switch phases and replay the trip](07-phases.md) · [Chapters](README.md) · [Continue to streaming](../streaming/README.md) →

After writing `x_stl_phases/src/bin/foundations.rs` through chapter 07, run your implementation from the workspace root. Compare its output below before opening the folded solution.

```sh
cargo test -p x_stl_phases --bin foundations
cargo run -p x_stl_phases --bin foundations
```

## Expected replay

```text
5 speed samples (cm/s)
0s  Transit  speed margin unknown
2s  Transit  speed margin -70
3s  Transit  speed margin -70
4s  Transit  speed margin -20
5s  Transit  speed margin -20
6s  Inspecting  speed margin +5
8s  Transit  speed margin -50
```

<details><summary>Solution · All eight chapters and tests</summary>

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

struct Signal {
    channel: Channel,
    samples: Vec<Sample>,
}
impl Signal {
    fn new(channel: Channel) -> Self {
        Self {
            channel,
            samples: Vec::new(),
        }
    }
    fn push(&mut self, s: Sample) -> Result<(), OutOfOrder> {
        if self.samples.last().is_some_and(|last| s.at <= last.at) {
            return Err(OutOfOrder);
        }
        self.samples.push(s);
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

// 03 — Frames and traces
use std::collections::BTreeMap;
#[derive(Debug, PartialEq, Eq)]
struct Frame {
    at: u64,
    values: BTreeMap<Channel, u32>,
}
impl Frame {
    fn new(at: u64, distance: Option<u32>, speed: Option<u32>) -> Self {
        let mut values = BTreeMap::new();
        if let Some(d) = distance {
            values.insert(Distance, d);
        }
        if let Some(s) = speed {
            values.insert(Speed, s);
        }
        Self { at, values }
    }
}
struct Trace(Vec<Frame>);
impl Trace {
    fn signal(&self, channel: Channel) -> Result<Signal, OutOfOrder> {
        let mut result = Signal::new(channel);
        for f in &self.0 {
            if let Some(&value) = f.values.get(&channel) {
                result.push(Sample { at: f.at, value })?;
            }
        }
        Ok(result)
    }
}
fn trip() -> Trace {
    Trace(vec![
        Frame::new(0, Some(9), Some(80)),
        Frame::new(2, Some(3), Some(30)),
        Frame::new(3, Some(2), None),
        Frame::new(4, None, Some(5)),
        Frame::new(5, Some(1), Some(0)),
        Frame::new(6, Some(1), None),
        Frame::new(8, Some(5), Some(60)),
    ])
}
#[test]
fn project_one_column() -> Result<(), OutOfOrder> {
    let speed = trip().signal(Speed)?;
    let times: Vec<_> = speed.samples.iter().map(|s| s.at).collect();
    assert_eq!(times, [0, 2, 4, 5, 8]);
    Ok(())
}

// 04 — History
use std::collections::VecDeque;
struct History {
    horizon: u64,
    frames: VecDeque<Frame>,
}
impl History {
    fn new(horizon: u64) -> Self {
        Self {
            horizon,
            frames: VecDeque::new(),
        }
    }
    fn push(&mut self, f: Frame) -> Result<(), OutOfOrder> {
        if self.frames.back().is_some_and(|last| f.at <= last.at) {
            return Err(OutOfOrder);
        }
        let cutoff = f.at.saturating_sub(self.horizon);
        self.frames.push_back(f);
        // Keep the last frame at or before the cutoff, including held sparse values.
        while self.frames.get(1).is_some_and(|next| next.at <= cutoff) {
            if let Some(old) = self.frames.pop_front()
                && let Some(first) = self.frames.front_mut()
            {
                for (channel, value) in old.values {
                    first.values.entry(channel).or_insert(value);
                }
            }
        }
        Ok(())
    }
}
#[test]
fn preserve_the_left_boundary() -> Result<(), OutOfOrder> {
    let mut h = History::new(2);
    for f in trip().0.into_iter().take(5) {
        h.push(f)?;
    }
    let first = h.frames.front().unwrap();
    assert_eq!(first.at, 3);
    assert_eq!(first.values[&Speed], 30);
    assert_eq!(h.frames.len(), 3);
    assert_eq!(h.push(Frame::new(5, None, None)), Err(OutOfOrder));
    assert_eq!(h.frames.front().unwrap().at, 3);
    Ok(())
}

// 05 — Zero-order hold
impl History {
    fn at(&self, channel: Channel, t: u64) -> Option<u32> {
        let now = self.frames.back()?.at;
        if t > now || t < now.saturating_sub(self.horizon) {
            return None;
        }
        self.frames
            .iter()
            .rev()
            .filter(|f| f.at <= t)
            .find_map(|f| f.values.get(&channel).copied())
    }
}
#[test]
fn hold_only_inside_coverage() -> Result<(), OutOfOrder> {
    let mut h = History::new(2);
    h.push(Frame::new(0, None, Some(80)))?;
    h.push(Frame::new(3, Some(2), None))?;
    assert_eq!(h.at(Speed, 1), Some(80));
    assert_eq!(h.at(Distance, 1), None);
    assert_eq!(h.at(Speed, 0), None);
    assert_eq!(h.at(Speed, 4), None);
    Ok(())
}

// 06 — Temporal rules
#[derive(Clone, Copy)]
struct Cap {
    channel: Channel,
    limit: u32,
    seconds: u64,
}
const SLOW: Cap = Cap {
    channel: Speed,
    limit: 10,
    seconds: 2,
};
impl Cap {
    fn margin(self, h: &History) -> Option<i64> {
        let now = h.frames.back()?.at;
        let lo = now.checked_sub(self.seconds)?;
        let score = |t| Some(i64::from(self.limit) - i64::from(h.at(self.channel, t)?));
        let mut worst = score(lo)?;
        for f in h.frames.iter().filter(|f| f.at > lo) {
            worst = worst.min(score(f.at)?);
        }
        Some(worst)
    }
}
#[test]
fn the_left_edge_controls_the_margin() -> Result<(), OutOfOrder> {
    let mut h = History::new(SLOW.seconds);
    let mut margins = Vec::new();
    for f in trip().0 {
        h.push(f)?;
        margins.push(SLOW.margin(&h));
    }
    assert_eq!(
        margins,
        [
            None,
            Some(-70),
            Some(-70),
            Some(-20),
            Some(-20),
            Some(5),
            Some(-50)
        ]
    );
    Ok(())
}

// 07 — Phases
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Transit,
    Inspecting,
}
struct Monitor {
    phase: Phase,
    history: History,
}
impl Monitor {
    fn new() -> Self {
        Self {
            phase: Phase::Transit,
            history: History::new(SLOW.seconds),
        }
    }
    fn step(&mut self, f: Frame) -> Result<(Phase, Option<i64>), OutOfOrder> {
        let now = f.at;
        self.history.push(f)?;
        let distance = self.history.at(Distance, now);
        let margin = SLOW.margin(&self.history);
        self.phase = match (self.phase, distance) {
            (Phase::Transit, Some(0..=2)) if margin.is_some_and(|m| m >= 0) => Phase::Inspecting,
            (Phase::Inspecting, Some(d)) if d > 2 => Phase::Transit,
            (current, _) => current,
        };
        Ok((self.phase, margin))
    }
}
#[test]
fn arrive_then_leave() -> Result<(), OutOfOrder> {
    use Phase::*;
    let mut m = Monitor::new();
    let mut phases = Vec::new();
    for f in trip().0 {
        phases.push(m.step(f)?.0);
    }
    assert_eq!(
        phases,
        [
            Transit, Transit, Transit, Transit, Transit, Inspecting, Transit
        ]
    );
    Ok(())
}
fn main() -> Result<(), OutOfOrder> {
    let trace = trip();
    let speed = trace.signal(Speed)?;
    println!(
        "{} speed samples ({})",
        speed.samples.len(),
        speed.channel.unit()
    );
    let mut monitor = Monitor::new();
    for f in trace.0 {
        let t = f.at;
        let (phase, margin) = monitor.step(f)?;
        let value = margin.map_or_else(|| "unknown".to_owned(), |v| format!("{v:+}"));
        println!("{t}s  {phase:?}  speed margin {value}");
    }
    Ok(())
}
```

</details>
