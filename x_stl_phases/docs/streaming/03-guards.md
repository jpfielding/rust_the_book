# Streaming 03 — Give each phase its own guard

← [02 · Switch rules with one signal](02-selector.md) · [Chapters](README.md) · [04 · Size history for nested windows](04-windows.md) →

**What you'll have at the end** — A second driver that waits until tick 4 to run Camera.

**Before you start** — Continue from [02 · Switch rules with one signal](02-selector.md).

**Where your code goes** — `x_stl_phases/src/bin/streaming.rs`. Extend `Driver` and replace only `decide`. Run commands from the workspace root.

## 1. Choose the outgoing edge

Replace only the decision step. Evaluate one outgoing guard from the phase at the start of the tick. A guard can use only samples from that visit, including its entry frame. If it lacks history, stay and report Warming. Keep running the current phase's rules.

| Source | Guard | Destination |
|---|---|---|
| Idle | start is 1 now | Transit |
| Transit | distance ≤ 2 on both of the latest two frames | Inspecting |
| Inspecting | done is 1 now | Idle |

Commit at most one edge per tick. The destination's rules run immediately. Its outgoing guard first runs on the next tick. Flags are levels, so a flag that stays high can matter on a later visit.

## 2. Add the second driver

Add `Guards` to the existing `Driver` enum. Run `cargo check -p x_stl_phases --bin streaming --tests` and find the incomplete match in `decide`. Fill in the new arm by matching `self.visit.phase`. Keep `step` and `evaluate` unchanged.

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

Run both driver tests with `cargo test -p x_stl_phases --bin streaming`. The extra done flag makes a second transition on tick 4 observable.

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

## Check your work

```sh
cargo test -p x_stl_phases --bin streaming guards_use_the_source_phase_once
```

The extra done flag at tick 4 cannot trigger a second transition.

## Compare your work

<details><summary>Hint 1 · Nudge</summary>

Write down the old phase before you decide anything. Share the commit step across both machines.

</details>
<details><summary>Hint 2 · APIs</summary>

Try `Iterator::all` after checking window length. What does it return on an empty iterator?

</details>
<details><summary>Hint 3 · Shape</summary>

A Driver enum selects Selector or Guards. A Decision can distinguish Stay, Warming and Change carrying a destination and reason. Borrow history to produce an owned Decision before mutating the visit.

</details>

<details><summary>Solution · Read only the source guard</summary>

Replace the driver declaration and the `decide` method, then add the extra test below. Remove the previous `decide` before adding this second `impl` block. Only the phase at the start of a tick gets a turn.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Driver {
    Selector,
    Guards,
}
impl Pipeline {
    fn decide(&self) -> Decision {
        let f = self
            .history
            .frames
            .back()
            .expect("step just accepted a frame");
        match self.driver {
            Driver::Selector if f.mode != self.visit.phase => Decision::Change(f.mode, "mode"),
            Driver::Selector => Decision::Stay,
            Driver::Guards => match self.visit.phase {
                Phase::Idle if f.start => Decision::Change(Phase::Transit, "start"),
                Phase::Inspecting if f.done => Decision::Change(Phase::Idle, "done"),
                Phase::Transit => {
                    let Some(pair) = self.history.last(2).expect("two frames fit") else {
                        return Decision::Warming;
                    };
                    if pair[0].tick < self.visit.entered {
                        return Decision::Warming;
                    }
                    if pair.iter().all(|x| x.distance <= 2) {
                        Decision::Change(Phase::Inspecting, "distance")
                    } else {
                        Decision::Stay
                    }
                }
                Phase::Idle | Phase::Inspecting => Decision::Stay,
            },
        }
    }
}
#[test]
fn each_driver_ignores_the_other_controls() -> Result<(), Error> {
    use Phase::*;
    for (driver, expected) in [
        (
            Driver::Selector,
            [
                Idle, Transit, Transit, Inspecting, Inspecting, Inspecting, Inspecting, Idle,
                Transit, Transit,
            ],
        ),
        (
            Driver::Guards,
            [
                Idle, Transit, Transit, Transit, Inspecting, Inspecting, Inspecting, Idle, Transit,
                Inspecting,
            ],
        ),
    ] {
        let mut p = Pipeline::new(driver)?;
        for (mut f, phase) in trace().into_iter().zip(expected) {
            match driver {
                Driver::Selector => {
                    f.start = !f.start;
                    f.done = !f.done;
                }
                Driver::Guards => f.mode = Idle,
            }
            assert_eq!(p.step(f)?.visit.phase, phase);
        }
    }
    Ok(())
}
```

</details>

---

← [02 · Switch rules with one signal](02-selector.md) · [Chapters](README.md) · [04 · Size history for nested windows](04-windows.md) →
