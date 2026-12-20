# Streaming 04 — Size history for nested windows

← [03 · Give each phase its own guard](03-guards.md) · [Chapters](README.md) · [05 · Replay both machines](05-replay.md) →

**What you'll have at the end** — A six-frame ring that answers two different questions about speed.

**Before you start** — Continue from [03 · Give each phase its own guard](03-guards.md).

**Where your code goes** — `x_stl_phases/src/bin/streaming.rs`. Add the width helpers and update the pipeline constructor, guards and rule dispatch. Run commands from the workspace root.

## 1. Count the frames you need

Remove the hard-coded capacity. Add two rules that run only in Inspecting. Both use speed. They differ in how far back they may read.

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

## 2. Build the two windows from the same history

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

## Check your work

```sh
cargo test -p x_stl_phases --bin streaming reentry_separates_the_two_windows
```

At tick 9 Settled is Warming and Recent pause passes.

## Compare your work

<details><summary>Hint 1 · Nudge</summary>

Count how many steps back you must walk, then count the current frame once. Apply the visit boundary to the oldest sample a nested expression can reach.

</details>
<details><summary>Hint 2 · APIs</summary>

Try `checked_add`, `NonZeroUsize`, `Iterator::max` and `slice::windows`. If using slices, remember the two physical slices of a deque can split a logical window. Test across that split.

</details>
<details><summary>Hint 3 · Shape</summary>

Represent a rule with a scope and an expression. An expression can be a predicate or a trailing Any or All with a width and boxed child. Give the expression both a history requirement and an evaluation operation. A fixed set of named rules is also fine for a first pass.

</details>

<details><summary>Solution · Separate local and continuous windows</summary>

Replace the constants, width functions and temporal methods from the exercise. Also replace `new`, `decide` and `evaluate` on `Pipeline` and add the extra test. Keep `step` unchanged. The oldest tick tells us whether the entire local window belongs to the current visit. Recent pause ignores the visit boundary.

```rust
const NEAR: usize = 2;
const SLOW: usize = 3;
const ENDINGS: usize = 4;

fn nested_width(outer: usize, inner: usize) -> Result<usize, Error> {
    if outer == 0 || inner == 0 {
        return Err(Error::BadWidth);
    }
    outer.checked_add(inner - 1).ok_or(Error::Overflow)
}

fn required_frames() -> Result<usize, Error> {
    if NEAR == 0 {
        return Err(Error::BadWidth);
    }
    Ok(1.max(NEAR).max(SLOW).max(nested_width(ENDINGS, SLOW)?))
}
impl Pipeline {
    fn new(driver: Driver) -> Result<Self, Error> {
        Ok(Self {
            history: History::new(required_frames()?)?,
            driver,
            visit: Visit {
                phase: Phase::Idle,
                entered: 0,
            },
        })
    }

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
                    let Some(near) = self.history.last(NEAR).expect("NEAR fits") else {
                        return Decision::Warming;
                    };
                    if near[0].tick < self.visit.entered {
                        return Decision::Warming;
                    }
                    if near.iter().all(|x| x.distance <= 2) {
                        Decision::Change(Phase::Inspecting, "distance")
                    } else {
                        Decision::Stay
                    }
                }
                Phase::Idle | Phase::Inspecting => Decision::Stay,
            },
        }
    }

    fn evaluate(&self) -> Vec<(&'static str, Verdict)> {
        let f = self
            .history
            .frames
            .back()
            .expect("step just accepted a frame");
        match self.visit.phase {
            Phase::Idle => vec![("Parked", verdict(f.speed == 0))],
            Phase::Transit => vec![("Progress", verdict(f.distance < 10))],
            Phase::Inspecting => vec![
                ("Camera", verdict(f.camera_ready)),
                ("Settled", self.settled()),
                ("Recent pause", self.recent_pause()),
            ],
        }
    }

    fn settled(&self) -> Verdict {
        let Some(frames) = self.history.last(SLOW).expect("SLOW fits") else {
            return Verdict::Warming;
        };
        if frames[0].tick < self.visit.entered {
            return Verdict::Warming;
        }
        verdict(frames.iter().all(|f| f.speed <= 10))
    }

    fn recent_pause(&self) -> Verdict {
        let n = nested_width(ENDINGS, SLOW).expect("width validated at construction");
        let Some(frames) = self.history.last(n).expect("nested window fits") else {
            return Verdict::Warming;
        };
        verdict(
            frames
                .windows(SLOW)
                .any(|w| w.iter().all(|f| f.speed <= 10)),
        )
    }
}
#[test]
fn check_inspection_reports() -> Result<(), Error> {
    use Verdict::*;
    for (driver, expected) in [
        (
            Driver::Selector,
            vec![
                (3, Warming, Warming),
                (4, Warming, Warming),
                (5, Fail, Fail),
                (6, Pass, Pass),
            ],
        ),
        (
            Driver::Guards,
            vec![
                (4, Warming, Warming),
                (5, Warming, Fail),
                (6, Pass, Pass),
                (9, Warming, Pass),
            ],
        ),
    ] {
        let mut p = Pipeline::new(driver)?;
        let mut seen = Vec::new();
        for f in trace() {
            let r = p.step(f)?;
            if r.visit.phase == Phase::Inspecting {
                seen.push((r.tick, r.rules[1].1, r.rules[2].1));
            }
        }
        assert_eq!(seen, expected);
    }
    Ok(())
}
```

</details>

---

← [03 · Give each phase its own guard](03-guards.md) · [Chapters](README.md) · [05 · Replay both machines](05-replay.md) →
