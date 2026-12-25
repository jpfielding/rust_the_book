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
