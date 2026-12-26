# Signal-driven phases

[Start Foundations](foundations/00-channels.md) · [Original STL demo](../../x_stl_demo/src/main.rs)

Keep the demo’s data model. A Sample records a UTC instant and a value. A Signal holds ordered samples. A Trace maps channel names to signals. Formula computes a signed margin. The phase machine decides which formulas to ask about at each instant.

## Prepare your practice binary

From the workspace root run `cargo add chrono@0.4 -p x_stl_phases` once if chrono is missing. The demo is a separate binary crate, so its dependencies and types are local to it. Keep your existing practice work backed up before starting a fresh binary.

1. Pick a track below. Work in its own file under `x_stl_phases/src/bin/`.
2. Add each chapter’s functions and its test at file scope. Keep earlier tests. Cargo supplies the test harness until the last chapter adds main.
3. Run the chapter check before opening the solution. Each complete listing includes its starting code and tests.

## Choose a track

- [Foundations · Replay a trace](foundations/README.md) — Start with the same types and offline semantics as [x_stl_demo](../../x_stl_demo/src/main.rs).
- [Streaming · Compare two drivers](streaming/README.md) — Keep the offline evaluator intact.
- [Runtime · Fly a six-phase route](runtime/README.md) — Use the Streaming feed and the original Formula evaluator.
- [Typestate · Prove each edge](typestate/README.md) — Restrict legal transitions with marker types.
