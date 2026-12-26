# 01 · Bound arrivals and take a trace snapshot

[Back](00-events.md) · [Chapters](README.md) · [Next](02-selector.md)

Keep one ring per channel at the input. A small copy at each decision lets the original Vec-based evaluator stay unchanged.

## Build in `streaming.rs`

Build Feed with queues, a closed time, a lookback and a sample limit. push rejects nonfinite, late, duplicate, reversed and excess observations. close advances strictly. Retain the last reading at or before the left edge plus every later reading. Copy only the prefix through t into Trace.

For these fixtures allow one reading per second per channel, a predecessor and one future reading. Use lookback seconds + 2 slots. Duration alone cannot bound a burst. Return Full on overflow. Use a fixed set of keys.

## Check your work

```rust
#[test]
fn bounded() {
    let mut f = Feed::new(Duration::seconds(1), 2);
    f.push(SPEED, sample(1, 4.)).unwrap();
    f.push(SPEED, sample(4, 0.)).unwrap();
    assert_eq!(f.push(SPEED, sample(5, 1.)), Err(Error::Full));
    assert_eq!(f.close(sec(3)).unwrap().0[SPEED].at(sec(3)), Some(4.));
    assert_eq!(f.push(DIST, sample(3, 1.)), Err(Error::Late));
    f.close(sec(5)).unwrap();
    assert_eq!(f.queues[SPEED].len(), 1);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. Speed is 4 at second 3. Closing at 5 frees a slot.

<details>
<summary>Solution · compare after trying</summary>

```rust
use std::collections::VecDeque;
type Time = DateTime<Utc>;
#[derive(Debug, PartialEq)]
enum Error {
    Late,
    Order,
    Full,
    Invalid,
}
struct Feed {
    queues: HashMap<String, VecDeque<Sample>>,
    closed: Option<Time>,
    back: Duration,
    cap: usize,
}
impl Feed {
    fn new(back: Duration, cap: usize) -> Self {
        assert!(back >= Duration::zero() && cap > 0);
        Self {
            queues: HashMap::new(),
            closed: None,
            back,
            cap,
        }
    }
    fn push(&mut self, key: &str, s: Sample) -> Result<(), Error> {
        if !s.v.is_finite() {
            return Err(Error::Invalid);
        }
        if self.closed.is_some_and(|t| s.t <= t) {
            return Err(Error::Late);
        }
        let q = self.queues.entry(key.into()).or_default();
        if q.back().is_some_and(|x| s.t <= x.t) {
            return Err(Error::Order);
        }
        if q.len() >= self.cap {
            return Err(Error::Full);
        }
        q.push_back(s);
        Ok(())
    }
    fn close(&mut self, t: Time) -> Result<Trace, Error> {
        if self.closed.is_some_and(|last| t <= last) {
            return Err(Error::Late);
        }
        self.closed = Some(t);
        let mut tr = Trace(HashMap::new());
        for (key, q) in &mut self.queues {
            while q.get(1).is_some_and(|s| s.t <= t - self.back) {
                q.pop_front();
            }
            tr.0.insert(
                key.clone(),
                Signal(q.iter().take_while(|s| s.t <= t).copied().collect()),
            );
        }
        Ok(tr)
    }
}
```

</details>

[Continue →](02-selector.md)
