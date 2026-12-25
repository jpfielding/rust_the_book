# Foundations 01 — Record a sample

← [00 · Name the channels](00-channels.md) · [Chapters](README.md) · [02 · Build a signal](02-signals.md) →

**What you'll have at the end** — One timestamped observation and a way to represent a missing reading.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Keep all previous code. Add this chapter’s items at file scope. The two fields are the entire implementation for this step.

At second 5 the speed sensor reports zero. At second 6 it sends no update. Both can look like a blank cell if the program substitutes zero for missing data. A **sample** records a value at one time. We’ll put the channel name on the sequence that owns it.

## 1. Choose the fields

Declare `Sample` with `at: u64` for elapsed seconds and `value: u32` for the nonnegative measurement. Use the same integer representation for both channels. The channel determines the unit.

Use `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` above the struct so the tests can print and compare samples.

## 2. Model absence at the call site

Construct `Sample { at: 5, value: 0 }`. Wrap it in `Some`. Write `let missing: Option<Sample> = None;` in the test and compare the two. There is no placeholder sample for second 6.

## Check your work

Add this test at file scope. Run the whole binary’s test suite from the workspace root.

```rust
#[test]
fn zero_is_an_observation() {
    let stopped = Sample { at: 5, value: 0 };
    assert_ne!(Some(stopped), None);
    assert_eq!(stopped.at, 5);
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

A measured stop survives as `Some(Sample { at: 5, value: 0 })`.

<details><summary>Hint · Why does the sample have no unit?</summary>

The enclosing signal supplies the channel. Keeping the pair together matters when you print or compare readings.

</details>

<details><summary>Solution · Record a sample</summary>

Keep the test above. Replace only this chapter’s implementation with the following code.

```rust
// 01 — Samples
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sample {
    at: u64,
    value: u32,
}
```

</details>

---

← [00 · Name the channels](00-channels.md) · [Chapters](README.md) · [02 · Build a signal](02-signals.md) →
