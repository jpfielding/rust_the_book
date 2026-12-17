# x_stl_phases — Build a signal-driven phase pipeline

A hands-on Rust lab in phase changes and bounded history

A vehicle stops near an inspection site. In Transit, stopping can mean a lack of progress. In Inspecting, holding still is exactly what you want. **Which rule should see the sample that changes the phase?** Build a small monitor that can answer that question one frame at a time.

This is a standalone warm-up for the [six-phase aircraft tutorial](TUTORIAL.md) and its [typestate edition](TUTORIAL-TYPESTATE.md). You'll write every line. Use the existing `x_stl_phases` package, standard library only. Create `src/bin/streaming.rs` yourself with an empty entry point and put tests alongside it. From the workspace root, use `cargo test -p x_stl_phases --bin streaming` as you go and `cargo run -p x_stl_phases --bin streaming` for the final replay. These targets exist once you create the file.

Practice exhaustive matching (Book ch. 6), borrowing (4), collections (8), errors (9), tests (11) and iterators (13). Try each milestone before opening the hints. A pencil and a six-cell sketch are useful here.

## 0. Get the first test running

Work in `x_stl_phases/src/bin/streaming.rs` throughout. Create the `bin` directory if needed. Leave the aircraft entry point in `src/main.rs` alone. Each Rust block below **adds** items at file scope unless the text asks you to replace one. Type them in order. Use `todo!()` to let the compiler check your interfaces while you work. Replace each placeholder yourself, one failing test at a time.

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

Run `cargo test -p x_stl_phases --bin streaming first_frame`. Expect one passing test. Unused items are fine while the pipeline is incomplete. Now transcribe the remaining nine rows from [the experiment](#the-experiment) into `trace`. Convert flags to booleans. Add `assert_eq!(frames.len(), 10);` to the test and rerun it.

For each milestone run `cargo check -p x_stl_phases --bin streaming --tests` first, then `cargo test -p x_stl_phases --bin streaming`. A panic at `todo!()` means you've reached the next piece to write. Keep earlier tests passing as you add behavior.

**Working agreement** — Treat these types as a starting design. When you change a decision, first add a short trace that distinguishes the old behavior from the new one. Update the expected report and the relevant milestone together. Keep the input loop unchanged whenever possible.

## Start with one step

A **phase** is the current state of a finite-state automaton (FSA). A **visit** begins when you enter that state and ends when you leave. Returning to Inspecting starts a new visit even if the ring still contains samples from the previous one.

Build one synchronous operation called `step`. Give it one frame and get back one report or an input error. A loop over the trace below is your first data source. Keep the loop ignorant of the transition rules so you can swap in a live feed later.

| Stage | What you write | What passes forward |
|---|---|---|
| Ingest | Validate the tick before mutating anything. Append once to the bounded history. | A view ending at the current frame |
| Decide | Ask the selected driver for a decision using the visit at the start of the tick. | Stay, Warming, or a destination with a reason |
| Switch | Apply at most one change. Update the entry tick only when the phase changes. | The visit that owns this tick's checks |
| Evaluate | Select that phase's rules and read only the history each rule needs. | Active verdicts |
| Report | Capture the old and new phase, entry tick, reason and verdicts. | An owned result you can print or test |

The pipeline owns the ring, driver and current visit. Keep the rule definitions fixed. Switching phases can be as simple as choosing a different set of rules with a `match`. Let the decision borrow end before updating the visit.

**First replay** — After milestones 1 and 2, stop at tick 3. The selector should produce this sequence even with a one-frame ring.

| Tick | Before → after | Entry tick | Only rule run |
|---|---|---|---|
| 0 | Idle → Idle | 0 | Parked passes |
| 1 | Idle → Transit | 1 | Progress passes |
| 2 | Transit → Transit | 1 | Progress passes |
| 3 | Transit → Inspecting | 3 | Camera passes |

Now swap only the driver in milestone 3. Use at least two frames for the distance guard. At tick 3 the guarded machine still runs Progress. At tick 4 it reads distance to leave Transit, then camera readiness to check Inspecting. It waits until tick 5 to read done as a guard. If you need a second replay loop to make that work, look for phase decisions hiding in your input or reporting code.

## The experiment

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

Before coding, circle the first tick where the two machines might disagree. Predict whether a camera reading taken in Transit will ever matter.

## 1. Feed a bounded history

**Goal** — Accept one owned frame at a time. Keep the most recent three for now. Reject a first tick other than zero, duplicates, reversals and gaps before changing anything. A missing second would invalidate our window arithmetic.

Give the reader a way to ask for the last N frames in chronological order. Require a full window. Distinguish a valid request still warming up from an impossible request larger than the logical limit. Reject zero widths.

### Write the storage layer

```rust
#[derive(Debug, PartialEq, Eq)]
enum Error { BadWidth, BadTick, Overflow }

struct History {
    limit: usize,
    frames: VecDeque<Frame>,
}

impl History {
    fn new(limit: usize) -> Result<Self, Error> { todo!() }
    fn push(&mut self, frame: Frame) -> Result<(), Error> { todo!() }
    fn last(&self, n: usize) -> Result<Option<Vec<&Frame>>, Error> { todo!() }
}

#[test]
fn ring_wraps_without_losing_order() -> Result<(), Error> {
    let mut h = History::new(3)?;
    let frames = trace();
    h.push(frames[0].clone())?;
    assert_eq!(h.last(3)?, None);
    assert_eq!(h.last(4), Err(Error::BadWidth));
    for f in &frames[1..5] { h.push(f.clone())?; }
    assert_eq!(h.push(frames[6].clone()), Err(Error::BadTick));
    let ticks: Vec<_> = h.last(3)?.unwrap().iter().map(|f| f.tick).collect();
    assert_eq!(ticks, [2, 3, 4]);
    Ok(())
}
```

1. Implement `new`. Reject zero and reserve the requested space.
2. Implement `push`. Read the back tick and use `checked_add` to find the expected tick. Validate before eviction. Pop the oldest only when full, then move the frame into the deque.
3. Implement `last`. Validate the width first. Return `Ok(None)` during warm-up. Otherwise skip the older prefix and collect references in time order. This first version allocates a small vector per read. The frames stay in place.
4. Run the test, then add the boundary cases below. Keep the clones in the test fixture. The pipeline will consume each frame by value.

**Test** — After ticks 0 through 4, reading three gives 2, 3, 4. Reading two gives 3, 4. Reject tick 6, then accept 5. Verify the retained ticks are 3, 4, 5. Repeat with capacity one.

**Think** — Who owns a frame while a rule reads it? Can you append another while that borrow is live?

<details><summary>Hint 1 · Nudge</summary>

Imagine a queue with one entrance and one exit. Decide which end represents now.

</details>
<details><summary>Hint 2 · APIs</summary>

Look up `VecDeque`, `pop_front`, `push_back` and `iter`. Allocation capacity can exceed the requested limit. A deque can also grow. Enforce your own limit before pushing.

</details>
<details><summary>Hint 3 · Shape</summary>

Give History a logical limit and a deque of Frames. Let a window borrow Frames. Iterating across a wrapped deque avoids copying it into a contiguous vector.

</details>

## 2. Let one signal select all phases

**Goal** — Implement Selector first. Store the phase and the tick of entry. Append a valid frame, select the phase, record any change, then evaluate only the selected phase's rules, including the current tick. Begin with just the instantaneous rule in each row.

| Active phase | Rule | Signal read |
|---|---|---|
| Idle | Parked when speed equals 0 | speed |
| Transit | Progress when distance is strictly less than 10 | distance |
| Inspecting | Camera available when ready equals 1 | camera ready |

Return a report with tick, previous phase, active phase, entry tick, transition reason if any, and the rule IDs and outcomes actually evaluated. Inactive rules produce no verdict. In milestone 5 you’ll count calls at the point each rule runs so discarded results can’t disguise extra work.

### Wire one frame through the pipeline

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Visit { phase: Phase, entered: usize }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Driver { Selector }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision { Stay, Warming, Change(Phase, &'static str) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict { Pass, Fail, Warming }
#[derive(Debug, PartialEq, Eq)]
struct Report {
    tick: usize,
    before: Phase,
    visit: Visit,
    decision: Decision,
    rules: Vec<(&'static str, Verdict)>,
}

struct Pipeline { history: History, driver: Driver, visit: Visit }

impl Pipeline {
    fn new(driver: Driver) -> Result<Self, Error> { todo!() }
    fn decide(&self) -> Decision { todo!() }
    fn evaluate(&self) -> Vec<(&'static str, Verdict)> { todo!() }
    fn step(&mut self, frame: Frame) -> Result<Report, Error> { todo!() }
}

#[test]
fn selector_switches_before_evaluation() -> Result<(), Error> {
    let mut p = Pipeline::new(Driver::Selector)?;
    let mut reports = Vec::new();
    for f in trace() { reports.push(p.step(f)?); }
    assert_eq!(reports[3].before, Phase::Transit);
    assert_eq!(reports[3].visit, Visit { phase: Phase::Inspecting, entered: 3 });
    assert_eq!(reports[3].rules.first(), Some(&("Camera", Verdict::Pass)));
    assert_eq!(reports[6].visit.entered, 3);
    Ok(())
}
```

1. Construct an Idle visit at tick 0 and a three-frame history. Keep the driver on the pipeline.
2. Write `decide`. Match on the driver and compare the newest frame's mode with the current phase. Use `Stay` for equality and `Change` with reason `"mode"` otherwise.
3. Write `evaluate`. Match the active phase and return a single named verdict using the table above. Keep Camera first when you add more rules. Both helpers run only after a successful push, so document that invariant when unwrapping `frames.back()`.
4. Write `step` last. Copy the tick and previous phase before moving the frame into `push`. Propagate errors with `?`. Save the owned decision, update the visit only on `Change`, then evaluate and assemble the report.
5. Run the selector test. If the compiler reports a moved frame, identify the last use of `frame` and move that read earlier. You can do this without cloning the frame.

**Test** — At tick 3 only Camera runs. At tick 6 the entry tick is still 3. At tick 7 only Parked runs. Change tick 1's mode to Inspecting in a separate test. Camera should fail immediately despite the direct jump.

**Think** — Can the rule evaluator tell which mechanism selected its phase? Should it need to?

<details><summary>Hint 1 · Nudge</summary>

Keep the decision about where to go separate from the work of entering a phase.

</details>
<details><summary>Hint 2 · APIs</summary>

Use an exhaustive `match` on a phase enum. Try deriving `Copy`, `PartialEq` and `Debug` for small identifiers.

</details>
<details><summary>Hint 3 · Shape</summary>

A Visit holds a Phase and an entry tick. A Report owns its results so the next push can evict a frame without invalidating earlier reports.

</details>

## 3. Change the governing signal with the state

**Goal** — Replace only the decision step. Evaluate one outgoing guard from the phase at the start of the tick. A guard can use only samples from that visit, including its entry frame. If it lacks history, stay and report Warming. Keep running the current phase's rules.

| Source | Guard | Destination |
|---|---|---|
| Idle | start is 1 now | Transit |
| Transit | distance ≤ 2 on both of the latest two frames | Inspecting |
| Inspecting | done is 1 now | Idle |

Commit at most one edge per tick. The destination's rules run immediately. Its outgoing guard first runs on the next tick. Flags are levels, so a flag that stays high can matter on a later visit.

### Add the second driver

Add `Guards` to the existing `Driver` enum. Run the check command and find the incomplete match in `decide`. Fill in the new arm by matching `self.visit.phase`. Keep `step` and `evaluate` unchanged.

For Transit, first ask whether the previous tick belongs to this visit. Then request `last(2)`. A short window means `Warming`. A width error indicates a broken capacity calculation, so keep it distinct from warm-up. With the current infallible `decide` signature you can assert the configured width with `expect`. Return `Stay` if either distance exceeds 2. Use `"start"`, `"distance"` and `"done"` as reasons.

```rust
#[test]
fn guards_use_the_source_phase_once() -> Result<(), Error> {
    let mut p = Pipeline::new(Driver::Guards)?;
    let mut frames = trace();
    frames[4].done = true;
    for f in frames.into_iter().take(5) {
        let r = p.step(f)?;
        if r.tick == 3 { assert_eq!(r.visit.phase, Phase::Transit); }
        if r.tick == 4 {
            assert_eq!(r.decision, Decision::Change(Phase::Inspecting, "distance"));
            assert_eq!(r.visit.entered, 4);
            assert_eq!(r.visit.phase, Phase::Inspecting);
        }
    }
    Ok(())
}
```

Run both driver tests. The extra done flag makes a second transition on tick 4 observable.

**Test** — Compare your phase log against this answer key. Change every mode to Idle and verify the Guards log is unchanged. Flip every start and done flag and verify the Selector phase log is unchanged.

| Tick | Selector | Guards | Why Guards chose it |
|---|---|---|---|
| 0 | Idle | Idle | No start |
| 1 | Transit | Transit | Start |
| 2 | Transit | Transit | Far away |
| 3 | Inspecting | Transit | Only one near sample |
| 4–6 | Inspecting | Inspecting | Entered at 4 after two near samples |
| 7 | Idle | Idle | Done |
| 8 | Transit | Transit | Start, even though distance is already small |
| 9 | Transit | Inspecting | Ticks 8 and 9 both qualify |

**Think** — At tick 4 both the distance guard and Camera read the frame. Which phase owns each read? Set done to 1 at tick 4 only. Can you accidentally take two edges?

<details><summary>Hint 1 · Nudge</summary>

Write down the old phase before you decide anything. Share the commit step across both machines.

</details>
<details><summary>Hint 2 · APIs</summary>

Try `Iterator::all` after checking window length. What does it return on an empty iterator?

</details>
<details><summary>Hint 3 · Shape</summary>

A Driver enum selects Selector or Guards. A Decision can distinguish Stay, Warming and Change carrying a destination and reason. Borrow history to produce an owned Decision before mutating the visit.

</details>

## 4. Size the ring from the deepest rule

**Goal** — Remove the hard-coded capacity. Add two rules that run only in Inspecting. Both use speed. They differ in how far back they may read.

- **Settled** requires speed ≤ 10 on the last three frames **of this visit**.
- **Recent pause** asks whether, at any of the last four ticks, the vehicle had speed ≤ 10 for three consecutive frames ending at that tick. It may use **continuous** history across phases.

Require the entire specified window before returning Pass or Fail, even when a shortcut seems possible. Otherwise return Warming. This convention keeps the exercise deterministic and simple.

Draw the four candidate windows for Recent pause at tick 6. They end at 3, 4, 5 and 6. The earliest starts at 1. That's six distinct frames. The inner window and outer window share an endpoint.

| Rule shape | Required frames |
|---|---|
| Instantaneous predicate | 1 |
| Two children evaluated at the same tick | Larger child requirement |
| Last N ticks of a child requiring K frames | N + K − 1 |

Compute this from rule descriptions, including **every phase and every guard**, once before ingest. Use the maximum for the shared ring. Reject invalid widths and arithmetic overflow. A lookback of five seconds at 1 Hz includes both endpoints, so it takes six frames. Tree depth alone tells you little about storage.

### Build the two windows from the same history

```rust
const NEAR: usize = 2;
const SLOW: usize = 3;
const ENDINGS: usize = 4;

fn nested_width(outer: usize, inner: usize) -> Result<usize, Error> { todo!() }
fn required_frames() -> Result<usize, Error> { todo!() }

impl Pipeline {
    fn settled(&self) -> Verdict { todo!() }
    fn recent_pause(&self) -> Verdict { todo!() }
}

#[test]
fn reentry_separates_the_two_windows() -> Result<(), Error> {
    assert_eq!(nested_width(0, 3), Err(Error::BadWidth));
    assert_eq!(nested_width(usize::MAX, 2), Err(Error::Overflow));
    assert_eq!(required_frames()?, 6);
    let mut p = Pipeline::new(Driver::Guards)?;
    for f in trace() { p.step(f)?; }
    assert_eq!(p.visit.entered, 9);
    assert_eq!(p.settled(), Verdict::Warming);
    assert_eq!(p.recent_pause(), Verdict::Pass);
    Ok(())
}
```

1. Validate both widths before subtracting one from the inner width. Use checked addition. Compute the maximum of the instantaneous width, `NEAR`, `SLOW` and the nested requirement. Use `required_frames()?` in `Pipeline::new` and `NEAR` in the guard.
2. In `settled`, request `SLOW` frames. Return Warming if any predate the visit or the window is short. Otherwise check every speed.
3. In `recent_pause`, request exactly the nested width. Slide `windows(SLOW)` over the returned references. Ask whether any window has all speeds at most 10. Keep the visit boundary out of this calculation.
4. Extend the Inspecting arm of `evaluate` with `"Settled"` and `"Recent pause"`. Run the re-entry test. Add assertions against the actual report as well, since calling the helpers alone cannot prove the dispatch is wired correctly.

**Test** — Your computed capacity should be six. Compare the two rules below. At tick 5, Selector has enough local history to see the fast sample at 3. Guards entered later. At tick 9, Guards has a fresh visit but can still see the pause at 4–6.

| Tick | Selector Settled | Guards Settled | Recent pause wherever active |
|---|---|---|---|
| 3 | Warming | Inactive | Warming |
| 4 | Warming | Warming | Warming |
| 5 | Fail | Warming | Fail |
| 6 | Pass | Pass | Pass |
| 7–8 | Inactive | Inactive | Inactive |
| 9 | Inactive | Warming | Pass |

**Think** — Why would clearing the ring on entry break tick 9? Why would keeping the ring without tracking entry also break it? Replace the outer four with seven and check that capacity becomes nine without changing the buffer code.

<details><summary>Hint 1 · Nudge</summary>

Count how many steps back you must walk, then count the current frame once. Apply the visit boundary to the oldest sample a nested expression can reach.

</details>
<details><summary>Hint 2 · APIs</summary>

Try `checked_add`, `NonZeroUsize`, `Iterator::max` and `slice::windows`. If using slices, remember the two physical slices of a deque can split a logical window. Test across that split.

</details>
<details><summary>Hint 3 · Shape</summary>

Represent a rule with a scope and an expression. An expression can be a predicate or a trailing Any or All with a width and boxed child. Give the expression both a history requirement and an evaluation operation. A fixed set of named rules is also fine for a first pass.

</details>

## 5. Prove the switch saves work

**Goal** — Print one line per tick per driver. Include guard reads and rule reads separately. At Guards tick 4 expect distance for the transition, camera readiness for Camera, and two warming temporal rules. At tick 7 expect done and speed. No inspection rule should execute at tick 7.

Start by retaining all raw frames while dispatching only active rules. Then try dropping speed samples outside Inspecting. Replay tick 9. Which fact can you no longer prove? Restore correctness by keeping speed continuously. Raw input retention, guard selection and rule execution are three separate decisions.

### Connect the replay loop

Replace the empty `main` with a function returning `Result<(), Error>`. Construct one pipeline per driver before the loop. Iterate over `trace()` once. Give a clone to the first pipeline and move the original into the second. Print each report with `Debug` and return `Ok(())`. Run `cargo run -p x_stl_phases --bin streaming`. Expect 20 reports.

Add a field named `rule_calls` to `Pipeline` and initialize it to zero in `new`. Make it a test-only counter using `std::cell::Cell<usize>` on each pipeline. Increment it at the start of each rule evaluation, including a Warming result. Guard decisions are separate. If the counter lives behind `#[cfg(test)]`, apply the same attribute to its initialization and accesses. Use the same technique to record the signal names at the actual reads.

```rust
#[test]
fn only_active_rules_execute() -> Result<(), Error> {
    for (driver, expected) in [(Driver::Selector, 18), (Driver::Guards, 18)] {
        let mut p = Pipeline::new(driver)?;
        for f in trace() { p.step(f)?; }
        assert_eq!(p.rule_calls.get(), expected);
    }
    Ok(())
}
```

Each driver visits Inspecting on four ticks, so expect ten base checks plus eight additional checks. Also compare per-tick counts against the active phase. The total alone cannot detect a check executed on the wrong tick.

**Finish line**

- Compare the bounded monitor against a test-only replay that retains the entire trace. Compare reports tick by tick, including reasons and Warming.
- Repeat the ten-row input 100 times with increasing ticks. Check the ring never exceeds six and the first tick of each new visit resets local history.
- Inject a rejected frame. Check history, visit and rule counters are unchanged.
- Explain what you save by skipping inactive evaluations and what you still pay to store a complete frame.

<details><summary>Hint 1 · Nudge</summary>

The reference replay should answer each window from the full prefix. Sharing the ring's indexing logic would hide the same bug in both versions.

</details>
<details><summary>Hint 2 · APIs</summary>

Look up `enumerate`, `cycle`, `take` and `assert_eq!`. Use the replay index as the new timestamp.

</details>
<details><summary>Hint 3 · Shape</summary>

A test fixture can own a vector of Frames and two independent monitors. A read log entry can carry tick, consumer ID and signal ID. Keep that unbounded log out of the streaming monitor.

</details>

## Take it further

1. **One numeric governor.** Replace mode with a scalar workload. Pick separate rising and falling thresholds on each edge. Replay values that jitter around a boundary. Does the current phase now affect how you interpret the same value?
2. **Selective ingestion.** Keep a short history per channel. For each channel, derive which guards and continuous rules might need it before you can collect enough new samples. If the source was disconnected, report missing history explicitly. Never fill the gap with zeros.
3. **Irregular arrivals.** Replace frame counts with elapsed time. Under zero-order hold, retain the last sample at or before the window boundary as well as newer samples. Without an event-rate bound, a time horizon alone cannot guarantee a fixed sample capacity. Decide how to report lost coverage before adding a hard cap.
4. **Aircraft handoff.** Return to [the runtime enum guide](TUTORIAL.md). Identify which flight rules require continuous history, which restart at entry, and where that guide pauses evaluation while a guard is pending. Contrast that with this lab's choice to keep evaluating the source phase.
