# 01 · Keep one ring per channel

[Back](00-events.md) · [Chapters](README.md) · [Next](02-selector.md)

A speed reading may arrive before its timestamp is eligible. Keep the rings alive through every phase.

**★ Build here** · [View in context](../visual-guide.md#trace)

```text
★ push → speed [1→4, 4→0]
★ close(3) → Trace sees 4 mph at 3, keeps 4s queued
```

## Build in `streaming.rs`

1. Define Time, Error and Feed. Store a HashMap of VecDeque<Sample>, a closed time, a lookback Duration and a capacity per channel.
2. In push, reject nonfinite values, readings at or before the last decision, non-increasing timestamps within one channel and overflow. Fail before removing evidence.
3. In close, advance time strictly. Pop the front while the second reading is at or before the left edge. That preserves one held value at the boundary. Copy only samples through t into the trace.

For our drive the longest rule spans two seconds. At most one sample per channel per second and two seconds between closes require at most three retained samples and two arrivals. Reserve five slots. A faster source needs a new bound. The test below uses a smaller queue to force overflow.

## Check your work

```rust
#[test]
fn bounded() {
    let mut f = Feed::new(Duration::seconds(1), 2);
    f.push(SPEED, sample(1, 4.)).unwrap();
    f.push(SPEED, sample(4, 0.)).unwrap();
    assert_eq!(f.push(SPEED, sample(5, 1.)), Err(Error::Full));
    assert_eq!(f.close(sec(3)).unwrap().0[SPEED].at(sec(3)), Some(4.));
    assert_eq!(f.push(RED, sample(3, 1.)), Err(Error::Late));
    f.close(sec(5)).unwrap();
    assert_eq!(f.queues[SPEED].len(), 1);
}
```

Run `cargo test -p x_stl_phases --bin streaming`. The future sample stays queued. Late observations fail.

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
