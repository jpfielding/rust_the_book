# Foundations 03 — Route independent producers

← [02 · Build a signal](02-signals.md) · [Chapters](README.md) · [04 · Bound each signal’s history](04-history.md) →

**What you'll have at the end** — Accept interleaved events without pairing their timestamps.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. If you started the former frame exercise, read the migration note below before editing.

## 1. Separate the sender from the measurement

A roadside rangefinder reports the distance to an inspection point. A wheel encoder on the vehicle reports speed. They have separate senders, rates and delivery delays. The only association is that both describe **the same vehicle**. Use one trace per vehicle. In a fleet, route by vehicle ID before calling this code.

A **source** identifies the producer. A **channel** identifies what a rule reads. Bind Rangefinder to Distance and WheelEncoder to Speed. This exercise has one producer per channel. If a second device also measures speed, keep its identity until you choose an explicit selection or fusion policy.

**Continuing from the old exercise?** Keep `Channel`, `Sample`, `Signal`, `OutOfOrder` and their tests from chapters 00–02. Set aside the unfinished `Frame`, row-based `Trace` and `trip` definitions. You will replace them here and in chapter 07.

## 2. Write the smallest message

An event contains one source and one sample. The sample carries **event time**, expressed in seconds on the same trip timeline. Assume an adapter has already aligned clock origins and units. **Arrival order** is simply the order you call `ingest`. The senders never have to submit a joint reading.

| Arrival | Sender | Event time | Value |
|---|---|---|---|
| 1 | Wheel encoder | 4 | 5 cm/s |
| 2 | Rangefinder | 3 | 2 m |
| 3 | Rangefinder | 4 | 1 m |

## 3. Route before checking order

Construct a `Trace` with one `Signal` per channel. Implement `Source::channel`, then dispatch to the matching mutable signal and reuse its `push`. The range reading at 3 is legal even though speed at 4 arrived first. A later speed reading at 3 is out of order for that specific signal.

## Write the code

Add this outline at file scope and fill in each placeholder in the order described above.

```rust
// 03 — Independent producers
#[derive(Debug, Clone, Copy)]
enum Source {
    Rangefinder,
    WheelEncoder,
}
use Source::{Rangefinder, WheelEncoder};
impl Source {
    fn channel(self) -> Channel { todo!() }
}
#[derive(Debug, Clone, Copy)]
struct Event {
    source: Source,
    sample: Sample,
}
fn event(source: Source, at: u64, value: u32) -> Event { todo!() }

struct Trace {
    distance: Signal,
    speed: Signal,
}
impl Trace {
    fn new() -> Self { todo!() }
    fn ingest(&mut self, e: Event) -> Result<(), OutOfOrder> { todo!() }
}
```

## Check your work

Add the following at file scope. Run the commands from the workspace root.

```rust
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
```

```sh
cargo test -p x_stl_phases --bin foundations
```

The two range observations survive. The reversed speed update fails.

<details><summary>Hint · What to watch for</summary>

A global last-seen timestamp would incorrectly reject the second arrival. Borrow only the destination signal.

</details>

<details><summary>Solution · Route independent producers</summary>

Keep the tests above. Replace this chapter’s outline with the following implementation.

```rust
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
```

</details>

---

← [02 · Build a signal](02-signals.md) · [Chapters](README.md) · [04 · Bound each signal’s history](04-history.md) →
