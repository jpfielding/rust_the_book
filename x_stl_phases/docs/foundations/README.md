# Foundations — From a channel to a phase

[All tracks](../README.md) · [Start with channels](00-channels.md)

A vehicle is close enough to inspect a site at second 3 and stopped at second 5. Why does the monitor wait until second 6? Build the answer one test at a time.

## How to work

Use one practice binary, `x_stl_phases/src/bin/foundations.rs`. Start with an empty `main` and keep it until chapter 07. Each chapter adds one test. Try the numbered steps first, then open the hint or folded solution. The solution supplies the implementation and the visible test stays in your file.

| Chapter | What you build | Rust practice |
|---|---|---|
| [00 · Name the channels](00-channels.md) | Two channel names that know their measurement units. | Enums and exhaustive matching |
| [01 · Record a sample](01-samples.md) | One timestamped observation and a way to represent a missing reading. | Structs and Option |
| [02 · Build a signal](02-signals.md) | A time-ordered sequence for one channel that rejects duplicate and reversed timestamps. | Vec, mutable borrowing and Result |
| [03 · Read a trace by row or column](03-trace.md) | Seven frames that you can also read as five speed samples. | BTreeMap and iteration |
| [04 · Retain a bounded history](04-history.md) | A rolling two-second window that preserves a reading from before its left edge. | VecDeque and ownership |
| [05 · Look up a value between readings](05-lookup.md) | A lookup that distinguishes a held value, a missing channel and a query outside retained time. | Iterators and the ? operator |
| [06 · Measure a rule over time](06-rules.md) | A signed speed margin for every frame, including an unknown first result. | Checked arithmetic and minimum |
| [07 · Switch phases and replay the trip](07-phases.md) | A two-state monitor that enters inspection at second 6 and leaves at second 8. | Match guards and state |

## Read the data two ways

A **channel** tells you what is measured. A **sample** gives one value at a time. Follow one channel down the [trip table](03-trace.md) to see a **signal**. Read across one row to see a **frame**. Read all the rows in order for the **trace**. A **history** keeps the portion needed to answer recent questions.

Compare your work with the [expected replay and folded solution](complete.md). After the replay, [streaming](../streaming/README.md) compares two ways of choosing the phase and changes which rules run.
