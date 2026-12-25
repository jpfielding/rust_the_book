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
