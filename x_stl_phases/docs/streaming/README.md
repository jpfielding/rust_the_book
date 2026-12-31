# Streaming · One feed through four phases

[Visual guide](../visual-guide.md) · [Setup](../README.md) · [First chapter](00-events.md)

Replay the same drive with a zone selector and then with independent detectors. Only the local policy set switches.

## Object map

```text
Observe → Feed::push → per-channel rings
Evaluate → Feed::close → Trace → select OR guarded
                           └────▶ report(committed phase)
```

Write `x_stl_phases/src/bin/streaming.rs`. Each ★ marks the part to build. Use the fictional thresholds in the [route guide](../visual-guide.md#rules).

- [00 · Separate messages from decisions](00-events.md)
- [01 · Keep one ring per channel](01-history.md)
- [02 · Let one zone signal request a phase](02-selector.md)
- [03 · Use a different detector on each edge](03-guards.md)
- [04 · Read across an entry boundary](04-windows.md)
- [04b · Select the local set and append the standing check](04b-policies.md)
- [05 · Drive the loop twice](05-replay.md)

[Folded complete example](complete.md) · [Further exercises](further.md)
