# Streaming 00 — Separate observations from decisions

[All tracks](../README.md) · [Chapters](README.md) · [01 · Bound each signal independently](01-history.md) →

**Goal** — Feed interleaved events and independent timer messages.

Work in `x_stl_phases/src/bin/streaming.rs`. Start with the scaffold below.

## 1. Separate the two clocks

Create `x_stl_phases/src/bin/streaming.rs` and put the scaffold below at file scope. It includes an empty `main`. `Observe(at, event)` carries the observation time in seconds. Its enum variant identifies the channel and gives its value a type. `Evaluate(t)` is a deadline. No observation initiates a decision. One timer message does, even when all six senders are silent.

## 2. Write the fixture

Replace the body of `trip` with a vector in the exact arrival order below. On each row, append the observations left to right and then one `Evaluate`. For example, the first message is `Observe(0, Mode(Idle))`. The first number in each cell belongs to its producer. You never have to fill in a missing column.

| Evaluate at | Observations received since the previous deadline |
|---:|---|
| 0 | 0 Mode(Idle), 0 Start(false), 0 Speed(0) |
| 1 | 1 Start(true), 1 Distance(7), 1 Mode(Transit) |
| 2 | 2 Speed(150), 2 Distance(4) |
| 3 | **4 Speed(5)**, 3 Distance(2), 3 Camera(true), 3 Mode(Inspecting) |
| 4 | 4 Distance(1), 4 Done(false) |
| 5 | 5 Speed(0), 5 Camera(true) |
| 6 | No observations |
| 7 | 7 Done(true), 7 Mode(Idle), 7 Speed(0) |
| 8 | 8 Mode(Transit), 8 Start(true), 8 Distance(1), 8 Speed(80) |
| 9 | 9 Distance(1), 9 Speed(60), 9 Camera(false) |

Distance is in meters and speed in cm/s. At the 3 s decision the speed producer is ahead. At 6 s only the timer advances. Predict which speed is visible each time.

## Write the code

Use the empty `main` shown here. Fill each `todo!()` yourself.

```rust
// 00 — Independent observations and decisions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Transit,
    Inspecting,
}
use Phase::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Mode(Phase),
    Start(bool),
    Distance(u32),
    Done(bool),
    Speed(u32),
    Camera(bool),
}
use Event::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Message {
    Observe(u64, Event),
    Evaluate(u64),
}
use Message::*;

fn trip() -> Vec<Message> {
    todo!()
}

fn main() {}
```

## Check your work

Add these checks at file scope.

```rust
#[test]
fn decisions_have_their_own_clock() {
    let messages = trip();
    let times: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            Evaluate(t) => Some(*t),
            _ => None,
        })
        .collect();
    assert_eq!(times, (0..10).collect::<Vec<_>>());
    assert!(
        messages
            .windows(2)
            .any(|pair| pair == [Evaluate(5), Evaluate(6)])
    );
}
```

From the workspace root, run `cargo test -p x_stl_phases --bin streaming`. Expect 1 passing test.

<details><summary>Hint · Where to look</summary>

The first event at 4 s appears before the decision at 3 s. Keep that order.

</details>

<details><summary>Solution · Separate observations from decisions</summary>

Keep the blank main and the visible test. Replace only the body of `trip`.

```rust
fn trip() -> Vec<Message> {
    vec![
        Observe(0, Mode(Idle)),
        Observe(0, Start(false)),
        Observe(0, Speed(0)),
        Evaluate(0),
        Observe(1, Start(true)),
        Observe(1, Distance(7)),
        Observe(1, Mode(Transit)),
        Evaluate(1),
        Observe(2, Speed(150)),
        Observe(2, Distance(4)),
        Evaluate(2),
        Observe(4, Speed(5)), // queued ahead of the next deadline
        Observe(3, Distance(2)),
        Observe(3, Camera(true)),
        Observe(3, Mode(Inspecting)),
        Evaluate(3),
        Observe(4, Distance(1)),
        Observe(4, Done(false)),
        Evaluate(4),
        Observe(5, Speed(0)),
        Observe(5, Camera(true)),
        Evaluate(5),
        Evaluate(6),
        Observe(7, Done(true)),
        Observe(7, Mode(Idle)),
        Observe(7, Speed(0)),
        Evaluate(7),
        Observe(8, Mode(Transit)),
        Observe(8, Start(true)),
        Observe(8, Distance(1)),
        Observe(8, Speed(80)),
        Evaluate(8),
        Observe(9, Distance(1)),
        Observe(9, Speed(60)),
        Observe(9, Camera(false)),
        Evaluate(9),
    ]
}
```

</details>

[All tracks](../README.md) · [Chapters](README.md) · [01 · Bound each signal independently](01-history.md) →
