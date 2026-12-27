fn main() {}

use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;

const DIST: &str = "distance";
const SPEED: &str = "speed";

fn sec(n: i64) -> DateTime<Utc> {
    DateTime::<Utc>::from_timestamp(n, 0).unwrap()
}

pub struct Sample {
    pub t: DateTime<Utc>,
    pub v: f64,
}

fn sample(n: i64, v: f64) -> Sample {
    Sample { t: sec(n), v }
}

// A signal is a sequence of samples, ordered by time. We assume zero-order hold semantics, so the value of the signal at any time t is the value of the most recent sample at or before t.
pub struct Signal(Vec<Sample>);
/// Returns the value of the signal at time t, using zero-order hold semantics. If t is before the first sample, returns the value of the first sample. If t is after the last sample, returns the value of the last sample. If there are no samples, returns None.
impl Signal {
    pub fn at(&self, t: DateTime<Utc>) -> Option<f64> {
        let s = &self.0;
        if s.is_empty() {
            return None;
        }
        if t < s[0].t {
            return Some(s[0].v);
        }
        let i = s.partition_point(|s| s.t <= t);
        if i == 0 {
            return Some(s[0].v);
        }
        Some(s[i - 1].v)
    }
}

#[test]
fn clock() {
    assert_ne!(DIST, SPEED);
    assert_eq!(sec(4) - sec(1), Duration::seconds(3));
}

#[test]
fn timestamp() {
    let x = sample(3, 1.5);
    assert_eq!((x.t, x.v), (sec(3), 1.5));
}

#[test]
fn hold() {
    let s = Signal(vec![sample(1, 4.), sample(4, 0.)]);
    assert_eq!(s.at(sec(3)), Some(4.));
    assert_eq!(s.at(sec(0)), Some(4.));
    assert_eq!(Signal(vec![]).at(sec(1)), None);
}
