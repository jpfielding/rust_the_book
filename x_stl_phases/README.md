# Signal-driven phases

**[Start the first chapter](docs/streaming/00-frames.md) · [Browse all three tracks](docs/README.md)**

Write your own monitor under `src/`, then open a folded solution to compare one milestone at a time. The two aircraft guides use the same inputs and policies so you can compare how Rust represents each transition.

## Examples

The completed programs live in `examples/`. Cargo selects them separately from your practice binaries, even if the names match.

| Guide | Completed code | What to look for |
|---|---|---|
| [Streaming](docs/streaming/README.md) | [streaming.rs](examples/streaming.rs) | Compare the selector and per-phase guards at ticks 3, 5 and 9. |
| [Runtime enum](docs/runtime/README.md) | [runtime.rs](examples/runtime.rs) | Watch a pending takeoff pause taxi checks before the phase changes. |
| [Typestate](docs/typestate/README.md) | [typestate.rs](examples/typestate.rs) | Follow a guard proof through a legal edge and compare the same flight with the enum version. |

From the workspace root, run any example independently or test all three.

```sh
cargo run -p x_stl_phases --example streaming
cargo run -p x_stl_phases --example runtime
cargo run -p x_stl_phases --example typestate
cargo test -p x_stl_phases --examples
```
