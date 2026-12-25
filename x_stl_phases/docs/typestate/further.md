# Typestate — Troubleshooting and extensions

[Chapters](README.md) · [Complete program](complete.md)

## If the compiler stops you

- **Unused type parameter (E0392).** Give `Monitor<S>` a `PhantomData<S>` field so Rust sees which phase it represents.
- **Missing trait bound (E0277).** Check the edge list. Surface has no legal edge to Cruise. Send unexpected observations through the separate anomalous jump path.
- **Moved monitor (E0382).** The guard check consumes the monitor. On failure recover the source from `Break`. On success the proof owns it. Pass the proof to the transition function.
- **Different match arm types (E0308).** Wrap each typed monitor in the corresponding `FlightMonitor` variant before returning.

## Try one change at a time

1. Temporarily request a cruise proof from a surface monitor inside `typed`. Verify the compiler rejects it, then undo the change.
2. Add a test for every directed pair. Compare the generated legal edges with `classify_transition`.
3. Replace the ten-second retention floor with the maximum lookback computed from the formulas. Retain the sample at or immediately before the window boundary.
4. Compare the output with the [runtime approach](../runtime/README.md). Explain which mistakes the compiler catches and which still require checking telemetry.


## Exercise the coordinator

1. Deliver the second-5 altitude before the second-6 GPS observation. Confirm that reports are unchanged when both precede the same deadline.
2. Move that altitude update past the deadline. Assert `Late` and check the last committed phase.
3. Remove GPS during cruise. Altitude and rate still identify Cruise. Check the speed policy separately when GPS expires.
4. Give a second aircraft its own machine and interleave events. Verify that an observation from one cannot complete the other’s guard.
