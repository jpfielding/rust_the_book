# Streaming 00 — Build a ten-frame trace

[All approaches](../README.md) · [Chapters](README.md) · [01 · Keep the last three frames](01-history.md) →

**What you'll have at the end** — A ten-frame fixture and your first passing test.

**Before you start** — Start here. You only need the Rust toolchain and this workspace.

**Where your code goes** — `x_stl_phases/src/bin/streaming.rs`. Create the file and the `bin` directory if needed. Run commands from the workspace root.

## 1. Start with a single frame

Add the following at file scope. Convert each 0 or 1 flag to a boolean.

```rust
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase { Idle, Transit, Inspecting }

#[derive(Debug, Clone, PartialEq, Eq)]
struct Frame {
    tick: usize,
    mode: Phase,
    start: bool,
    distance: u32,
    done: bool,
    speed: u32,
    camera_ready: bool,
}

fn trace() -> Vec<Frame> {
    vec![
        Frame { tick: 0, mode: Phase::Idle, start: false, distance: 9,
                done: false, speed: 0, camera_ready: false },
    ]
}

fn main() {}

#[test]
fn first_frame() {
    let frames = trace();
    assert_eq!(frames[0].mode, Phase::Idle);
    assert_eq!(frames[0].tick, 0);
}
```

Run `cargo test -p x_stl_phases --bin streaming first_frame`. Expect one passing test. Unused items are fine while the pipeline is incomplete. Now transcribe the remaining nine rows from [the table below](#2-fill-in-the-trace) into `trace`. Convert flags to booleans. Add `assert_eq!(frames.len(), 10);` to the test and rerun it.


## 2. Fill in the trace

Feed the **same frames** to two independent monitors. Both start in Idle at tick 0. Both use the same policy evaluator.

- **Selector** reads one signal, `mode`, in every phase. Its value names the phase directly. Permit jumps and repeats. A repeated value continues the current visit.
- **Guards** ignores `mode`. The current phase chooses which signal can advance the machine. Idle watches `start`, Transit watches `distance`, Inspecting watches `done`.

Each row is one simultaneous frame, one second apart. Use integer meters and centimeters per second, nonnegative speed, and flags 0 or 1. Start with these values as test data in Rust. Parsing a file can wait.

| Tick | mode | start | distance | done | speed | camera ready |
|---:|---|---:|---:|---:|---:|---:|
| 0 | Idle | 0 | 9 | 0 | 0 | 0 |
| 1 | Transit | 1 | 7 | 0 | 200 | 0 |
| 2 | Transit | 0 | 4 | 0 | 150 | 0 |
| 3 | Inspecting | 0 | 2 | 0 | 40 | 1 |
| 4 | Inspecting | 0 | 1 | 0 | 5 | 1 |
| 5 | Inspecting | 0 | 1 | 0 | 0 | 1 |
| 6 | Inspecting | 0 | 1 | 0 | 0 | 1 |
| 7 | Idle | 0 | 1 | 1 | 0 | 0 |
| 8 | Transit | 1 | 1 | 0 | 80 | 0 |
| 9 | Transit | 0 | 1 | 0 | 60 | 0 |

Circle the first tick where the two machines might disagree. Predict whether a camera reading taken in Transit will ever matter.

## Check your work

```sh
cargo test -p x_stl_phases --bin streaming first_frame
```

The test passes with all ten frames. Check that tick 3 reports Inspecting and distance 2.

## Compare your work

<details><summary>Solution · Build all ten frames</summary>

Replace `trace` and `first_frame`. Enumerating the rows gives each frame its zero-based tick. Keep the original types and empty `main`.

```rust
fn trace() -> Vec<Frame> {
    use Phase::*;
    [
        (Idle, false, 9, false, 0, false),
        (Transit, true, 7, false, 200, false),
        (Transit, false, 4, false, 150, false),
        (Inspecting, false, 2, false, 40, true),
        (Inspecting, false, 1, false, 5, true),
        (Inspecting, false, 1, false, 0, true),
        (Inspecting, false, 1, false, 0, true),
        (Idle, false, 1, true, 0, false),
        (Transit, true, 1, false, 80, false),
        (Transit, false, 1, false, 60, false),
    ]
    .into_iter()
    .enumerate()
    .map(
        |(tick, (mode, start, distance, done, speed, camera_ready))| Frame {
            tick,
            mode,
            start,
            distance,
            done,
            speed,
            camera_ready,
        },
    )
    .collect()
}
#[test]
fn first_frame() {
    let frames = trace();
    assert_eq!(frames.len(), 10);
    assert_eq!(frames[0].mode, Phase::Idle);
    assert_eq!(frames[0].tick, 0);
}
```

</details>

---

[All approaches](../README.md) · [Chapters](README.md) · [01 · Keep the last three frames](01-history.md) →
