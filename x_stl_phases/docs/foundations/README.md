# Foundations · Stop at a red light

[Visual guide](../visual-guide.md) · [Setup](../README.md) · [First chapter](00-channels.md)

An approach detector tells us where the car is. A separate light and speedometer tell us how it is doing. Start with the [original STL types](../../../x_stl_demo/src/main.rs) and replay the first stop.

## Object map

```text
Sample → Signal → Trace ──▶ at_light → Phase
                    └─────▶ speed + red → active Formula → margin
```

Write `x_stl_phases/src/bin/foundations.rs`. Each ★ marks the part to build. Use the fictional thresholds in the [route guide](../visual-guide.md#rules).

- [00 · Name the channels](00-channels.md)
- [01 · Stamp a reading](01-samples.md)
- [02 · Hold the last known speed](02-signals.md)
- [03 · Build the street trace](03-trace.md)
- [04 · Collect observation times](04-history.md)
- [05 · Express the red-light rule](05-lookup.md)
- [06 · Calculate the margin](06-rules.md)
- [07 · Enter the stop-light phase](07-phases.md)
- [08 · Switch the active checklist](08-policies.md)

[Folded complete example](complete.md)
