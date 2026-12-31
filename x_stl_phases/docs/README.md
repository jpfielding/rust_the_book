# Which traffic rules apply now?

[See the drive](visual-guide.md) · [Compare the two route designs](visual-guide.md#model)

A car enters a junction against a red light. Which phase should the monitor report? **Intersection.** The detector tells us where the car went. The active policy tells us what went wrong.

## Build in stages

1. [Foundations](foundations/README.md) starts with the [STL demo](../../x_stl_demo/src/main.rs). Use Sample, Signal, Trace and Formula to reproduce a rolling stop.
2. [Streaming](streaming/README.md) keeps a ring per channel and takes snapshots at decision times. Compare a single zone signal with a detector for each edge.
3. [Runtime](runtime/README.md) turns the replay loop into a monitor accepting one message at a time. Start here if you already know the STL objects and want the smallest reusable design.
4. [Typestate](typestate/README.md) changes the route implementation. Compare the two reports and try removing an allowed edge.

## Work through a chapter

Use the workspace root. Check that `x_stl_phases/Cargo.toml` includes chrono. Keep your practice work when starting a new version. Use a separate file under `x_stl_phases/src/bin/` for each track.

- Follow the ★ in each diagram. Add the requested functions and the visible test at file scope.
- If you joined midway, chapter 00 has the prior track’s required code folded away. Use it once. Keep earlier chapter tests as you work.
- Run the chapter command. Compare your version with the folded solution. The final step adds main. Each complete listing includes all the tests.

The [arrival log and expected output](runtime/reference.md) let you check the whole drive without opening a solution.
