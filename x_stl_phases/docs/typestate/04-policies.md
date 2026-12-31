# 04 · Keep the feed alive through every switch

[Back](03-decision.md) · [Chapters](README.md) · [Next](05-drive.md)

A long-lived feed belongs beside the state machine. Changing location must never recreate the history.

**★ Build here** · [View in context](../visual-guide.md#model)

```text
★ Monitor { feed, route, driver }
  Observe  → push only              → None
  Evaluate → close, decide, report  → Some(Row)
```

## Build in `typestate.rs`

1. Define Row as (Time, Phase, Vec<Verdict>). Build Monitor from one Feed (two seconds, five slots), Route and Driver.
2. Write accept(mut self, message) returning Result<(Self, Option<Row>), Error>. Reassign only the route on decisions. Returning self lets both route implementations use a consuming transition without cloning the feed.
3. On Observe push and return no report. On Evaluate close once, decide and evaluate the committed phase on that same snapshot. Propagate input errors. This exercise stops the replay on error.

## Check your work

```rust
#[test]
fn continuous() {
    let (m, row) = Monitor::new(Driver::Zone)
        .accept(obs(SPEED, 0, 20.))
        .unwrap();
    assert!(row.is_none());
    let (_, row) = m.accept(tick(0)).unwrap();
    assert_eq!(row.unwrap().2[0], ("town-speed", Some(5.)));
}
```

Run `cargo test -p x_stl_phases --bin typestate`. The monitor scores the last confirmed location even when no new zone is available.

<details>
<summary>Solution · compare after trying</summary>

```rust
type Row = (Time, Phase, Vec<Verdict>);
struct Monitor {
    feed: Feed,
    route: Route,
    driver: Driver,
}
impl Monitor {
    fn new(driver: Driver) -> Self {
        Self {
            feed: Feed::new(Duration::seconds(2), 5),
            route: Route::new(),
            driver,
        }
    }
    fn accept(mut self, m: Message) -> Result<(Self, Option<Row>), Error> {
        let row = match m {
            Observe(k, s) => {
                self.feed.push(k, s)?;
                None
            }
            Evaluate(t) => {
                let tr = self.feed.close(t)?;
                self.route = decide(self.route, self.driver, &tr, t);
                let p = self.route.phase();
                Some((t, p, report(p, &tr, t)))
            }
        };
        Ok((self, row))
    }
}
```

</details>

[Continue →](05-drive.md)
