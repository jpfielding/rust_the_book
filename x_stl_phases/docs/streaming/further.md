# Streaming — Further exercises

[Chapters](README.md) · [Complete program](complete.md)

1. **One numeric governor.** Replace mode with a scalar workload. Pick separate rising and falling thresholds on each edge. Replay values that jitter around a boundary. Does the current phase now affect how you interpret the same value?
2. **Selective ingestion.** Keep a short history per channel. For each channel, derive which guards and continuous rules might need it before you can collect enough new samples. If the source was disconnected, report missing history explicitly. Never fill the gap with zeros.
3. **Irregular arrivals.** Replace frame counts with elapsed time. Under zero-order hold, retain the last sample at or before the window boundary as well as newer samples. Without an event-rate bound, a time horizon alone cannot guarantee a fixed sample capacity. Decide how to report lost coverage before adding a hard cap.
4. **Aircraft handoff.** Return to [the runtime enum guide](../runtime/README.md). Identify which flight rules require continuous history, which restart at entry, and where that guide pauses evaluation while a guard is pending. Contrast that with this lab's choice to keep evaluating the source phase.
