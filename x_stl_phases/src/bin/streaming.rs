use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Transit,
    Inspecting,
}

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

fn main() {}

#[test]
fn first_frame() {
    let frames = trace();
    assert_eq!(frames.len(), 10);
    assert_eq!(frames[0].mode, Phase::Idle);
    assert_eq!(frames[0].tick, 0);
}
