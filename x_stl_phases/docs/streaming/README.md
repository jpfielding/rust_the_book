# Streaming

[All approaches](../README.md) · [Start chapter 00](00-frames.md)

If channels, signals or traces are unfamiliar, start with [Foundations](../foundations/README.md). This track uses a new trace with one complete frame per second.

At tick 3 a vehicle reports that it is inspecting a site. Its distance sensor has only one near reading. Build two monitors over the same frames and see which one waits for a second reading.

Work in `x_stl_phases/src/bin/streaming.rs`. Each chapter builds on the previous one. Run the checkpoint before you move on. The folded answers show what to add or replace if you get stuck.

| Chapter | What changes | Rust practice |
|---|---|---|
| [00 · Build a ten-frame trace](00-frames.md) | A ten-frame fixture and your first passing test. | Structs, enums, tests |
| [01 · Keep the last three frames](01-history.md) | A bounded queue that rejects bad ticks without losing a frame. | VecDeque, borrowing, Result |
| [02 · Switch rules with one signal](02-selector.md) | A mode change that runs Camera on tick 3. | Ownership, match |
| [03 · Give each phase its own guard](03-guards.md) | A second driver that waits until tick 4 to run Camera. | Exhaustive matching |
| [04 · Size history for nested windows](04-windows.md) | A six-frame ring that answers two different questions about speed. | Checked arithmetic, iterators |
| [05 · Replay both machines](05-replay.md) | Twenty reports and a count of the checks each driver ran. | Cell, test configuration |

[Complete program](complete.md) · [Worked example](../../examples/streaming.rs) · [Further exercises](further.md)

To preview the finished replay without editing your practice file, run this from the workspace root.

```sh
cargo run -p x_stl_phases --example streaming
```
