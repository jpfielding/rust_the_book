# Runtime · Keep the route in an enum

[Visual guide](../visual-guide.md) · [Setup](../README.md) · [First chapter](00-setup.md)

Package the streaming loop into one monitor that accepts a single message per call. Keep the feed independent of the route.

## Object map

```text
Monitor owns Feed + Route
  Observe  → Feed::push
  Evaluate → close → request → Route::advance → phase → report
  Route = one Phase
```

Write `x_stl_phases/src/bin/runtime.rs`. Each ★ marks the part to build. Use the fictional thresholds in the [route guide](../visual-guide.md#rules).

- [00 · Load a reproducible drive](00-setup.md)
- [01 · Separate the driver from the route](01-signals.md)
- [02 · Allow one legal move](02-transitions.md)
- [03 · Decide before checking](03-decision.md)
- [04 · Keep the feed alive through every switch](04-policies.md)
- [05 · Cross on red and inspect the report](05-drive.md)

[Folded complete example](complete.md) · [Further exercises](further.md) · [Route reference](reference.md)
