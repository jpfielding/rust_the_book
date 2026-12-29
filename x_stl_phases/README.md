# Signal-driven policy sets

**[Start Foundations](docs/foundations/README.md) · [Browse all four tracks](docs/README.md)**

Which policies apply right now? Use a mode signal or a transition guard to select a phase. Run its named checks against the same trace and keep a separate verdict for each. Write your monitor under `src/bin/`.

## Examples

Each guide ends with a folded, complete program. Use the matching binary name with Cargo after you write it.

| Guide | Completed code | What to look for |
|---|---|---|
| [Foundations](docs/foundations/README.md) | [Coordinator](docs/foundations/complete.md) | Travel checks give way to camera checks |
| [Streaming](docs/streaming/README.md) | [Two drivers](docs/streaming/complete.md) | Two drivers select different sets at second 3 |
| [Runtime enum](docs/runtime/README.md) | [Flight replay](docs/runtime/complete.md) | Six sets share a continuous speed check |
| [Typestate](docs/typestate/README.md) | [Typed flight replay](docs/typestate/complete.md) | Typed transitions reproduce the same policy reports |

For example, after completing Streaming, run these commands from the workspace root.

```sh
cargo test -p x_stl_phases --bin streaming
cargo run -p x_stl_phases --bin streaming
```

The older files in `examples/` use synchronized inputs. The chapter tests and expected reports apply to the independent-signal programs in the guides.
