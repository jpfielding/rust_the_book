# Streaming — Further exercises

[Chapters](README.md) · [Complete program](complete.md)

1. **Numeric selector.** Replace mode with workload. Choose separate rising and falling thresholds. Which previous phase determines the result near a boundary?
2. **Per-channel budgets.** Give speed five seconds of history and distance two. For flags and mode, keep the last observation at the deadline plus queued future readings. Compare reports against the same unpruned trace.
3. **Explicit overload.** Fill a queue with future readings. Test a retry after the next close and decide what to do if the first rejected observation has already become late.
4. **Freshness experiment.** Remove the 5 s speed reading. Which verdicts change when the timer reaches 6 s? Try a delayed camera update after the deadline as well.
5. **Aircraft handoff.** In the [runtime enum track](../runtime/README.md), identify rules that restart on entry and those that retain history. Compare what happens to the source phase when its guard is pending.
