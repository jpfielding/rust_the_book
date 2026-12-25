# Foundations 00 — Name the channels

[All tracks](../README.md) · [Chapters](README.md) · [01 · Record a sample](01-samples.md) →

**What you'll have at the end** — Two channel names that know their measurement units.

**Where your code goes** — `x_stl_phases/src/bin/foundations.rs`. Create the file in step 1.

At second 3 the rangefinder reports a distance of 2. Is that two meters, two seconds, or a speed? A **channel** names the quantity being observed. The number belongs in a later step. Start by making the channel names impossible to misspell in compiled code.

## 1. Set up the practice binary

Create `x_stl_phases/src/bin/foundations.rs` from the workspace root. Add `fn main() {}` and leave it empty until chapter 07. All code in this track uses the standard library.

Type this outline once. Fill in the method after reading step 2.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Channel {
    Distance,
    Speed,
}
use Channel::{Distance, Speed};

impl Channel {
    fn unit(self) -> &'static str { todo!() }
}
```

## 2. Give each channel a unit

Declare `Distance` and `Speed`. Use `match self` inside `unit` to return `"m"` or `"cm/s"`. Keep both arms explicit. As an experiment, add a third channel and see where the compiler asks for its unit. Remove it before continuing.

## Check your work

Add this test at file scope. Run the whole binary’s test suite from the workspace root.

```rust
#[test]
fn units_follow_the_channel() {
    assert_eq!(Distance.unit(), "m");
    assert_eq!(Speed.unit(), "cm/s");
}
```

```sh
cargo test -p x_stl_phases --bin foundations
```

Both units match. Changing either string should fail the test.

<details><summary>Hint · Why derive Ord now?</summary>

Chapter 03 uses channel names as ordered map keys. Derive `PartialOrd` and `Ord` together.

</details>

<details><summary>Solution · Name the channels</summary>

Keep the empty `main` and the test above. Replace only this chapter’s implementation with the following code.

```rust
// 00 — Channels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Channel {
    Distance,
    Speed,
}
use Channel::{Distance, Speed};

impl Channel {
    fn unit(self) -> &'static str {
        match self {
            Distance => "m",
            Speed => "cm/s",
        }
    }
}
```

</details>

---

[All tracks](../README.md) · [Chapters](README.md) · [01 · Record a sample](01-samples.md) →
