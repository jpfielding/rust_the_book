use std::collections::{BTreeMap, btree_map::Range};

fn main() {}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    at: u64,
    value: u32,
}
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
        if let Some(last) = self.samples.last()
            && last.at >= s.at
        {
            return Err(OutOfOrder);
        }
        self.samples.push(s);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
enum Source {
    RangeFinder,
    WheelEncoder,
}
use Source::{RangeFinder, WheelEncoder};
impl Source {
    fn channel(self) -> Channel {
        match self {
            RangeFinder => Distance,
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
fn units_follow_the_channels() {
    assert_eq!(Distance.unit(), "m");
    assert_eq!(Speed.unit(), "cm/s");
}

#[test]
fn zero_is_an_observation() {
    let stopped = Sample { at: 5, value: 0 };
    assert_ne!(Some(stopped), None);
    assert_eq!(stopped.at, 5);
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

#[test]
fn independent_clocks() -> Result<(), OutOfOrder> {
    let mut trace = Trace::new();
    trace.ingest(event(WheelEncoder, 4, 5))?;
    trace.ingest(event(RangeFinder, 3, 2))?;
    trace.ingest(event(RangeFinder, 4, 1))?;
    assert_eq!(trace.speed.samples.len(), 1);
    assert_eq!(trace.distance.samples.len(), 2);
    assert_eq!(trace.ingest(event(WheelEncoder, 3, 80)), Err(OutOfOrder));
    Ok(())
}
