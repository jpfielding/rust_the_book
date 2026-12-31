# One drive, four policy sets

[Visual walkthrough](docs/visual-guide.md) · [Start writing Rust](docs/README.md)

A car slows at a red light, crosses an intersection, joins the interstate and returns to town. The speedometer keeps reporting. Each location activates a different checklist over the same telemetry.

| Track | Build | Folded example |
|---|---|---|
| [Foundations](docs/foundations/README.md) | Tell the approach detector apart from the red-light rule | [First stop](docs/foundations/complete.md) |
| [Streaming](docs/streaming/README.md) | Drive one policy catalog with a zone signal or separate detectors | [Two replays](docs/streaming/complete.md) |
| [Runtime](docs/runtime/README.md) | Keep a persistent feed beside a small enum machine | [Monitor](docs/runtime/complete.md) |
| [Typestate](docs/typestate/README.md) | Require a legal edge when consuming a state | [Typed monitor](docs/typestate/complete.md) |

The numbers are invented for learning Rust. The older Cargo examples use a different scenario. The four practice binaries are yours to write.
