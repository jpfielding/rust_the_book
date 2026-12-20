# Runtime enum

[All approaches](../README.md) · [Start chapter 00](00-setup.md)

Follow an aircraft from taxi to landing. First recognize the phase, then wait through noisy telemetry, then evaluate the rules for that visit.

[Flight reference](reference.md) lists the channel units, thresholds, transitions and policies. Keep it open for lookups.

Work in `x_stl_phases/src/bin/runtime.rs`. Each chapter builds on the previous one. Run the checkpoint before you move on. The folded answers show what to add or replace if you get stuck.

| Chapter | What changes | Rust practice |
|---|---|---|
| [00 · Set up the aircraft replay](00-setup.md) | A separate practice binary and a passing smoke test. | Cargo targets |
| [01 · Read a signal between samples](01-signals.md) | A speed check that catches a violation between observations. | Duration, Option, Box |
| [02 · Classify a flight and change phase](02-transitions.md) | A monitor that stamps the current and previous phase on each frame. | Enums, pattern matching |
| [03 · Wait for sustained evidence](03-hysteresis.md) | A three-second hold that rejects a one-tick glitch. | Borrowing history |
| [04 · Choose the active policies](04-policies.md) | A policy set for each phase and a way to explain inactive rules. | Recursive enums, collections |
| [05 · Hand off policies in flight](05-flight.md) | A full flight with eight transitions, including a go-around. | Owned reports and state updates |

[Complete program](complete.md) · [Worked example](../../examples/runtime.rs) · [Further exercises](further.md)

To preview the finished replay without editing your practice file, run this from the workspace root.

```sh
cargo run -p x_stl_phases --example runtime
```
