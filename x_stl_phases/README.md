# Signal-driven phases

**[Start the first chapter](docs/foundations/00-channels.md) · [Browse all four tracks](docs/README.md)**

Write your monitor under `src/bin/`. Each sender updates its own signal. A separate timer decides when to evaluate the current phase and its rules.

## Examples

Each guide ends with a folded, complete program. Use the matching binary name with Cargo after you write it.

| Guide | Completed code | What to look for |
|---|---|---|
| [Foundations](docs/foundations/README.md) | [Coordinator](docs/foundations/complete.md) | Two independent sensors and a timer-only transition |
| [Streaming](docs/streaming/README.md) | [Two drivers](docs/streaming/complete.md) | One mode signal versus state-specific guards |
| [Runtime enum](docs/runtime/README.md) | [Flight replay](docs/runtime/complete.md) | A timer confirms takeoff at second 13 |
| [Typestate](docs/typestate/README.md) | [Typed flight replay](docs/typestate/complete.md) | An owned guard proof authorizes a legal transition |

For example, after completing Streaming, run these commands from the workspace root.

```sh
cargo test -p x_stl_phases --bin streaming
cargo run -p x_stl_phases --bin streaming
```

The older files in `examples/` use synchronized inputs. The chapter tests and expected reports apply to the independent-signal programs in the guides.
