# Typestate 00 — Set up the aircraft replay

[All approaches](../README.md) · [Chapters](README.md) · [01 · Read a signal between samples](01-signals.md) →

**What you'll have at the end** — A separate practice binary and a passing smoke test.

**Before you start** — Start here. You only need the Rust toolchain and this workspace.

**Where your code goes** — `x_stl_phases/src/bin/typestate.rs`. Create this file if needed. Keep your other binaries intact. Run commands from the workspace root.

## 1. Trace one departure

At second 0 the aircraft is taxiing at 15 knots. At second 5 it is 120 feet up, climbing at 900 feet per minute and moving at 135 knots. Which sample should start the departure rules?

Chapter 02 will switch immediately. Chapter 03 will make the same decision wait for three seconds of evidence. Chapter 05 will use the confirmed entry time to decide how much history the new rules may read.

## 2. Give this approach its own binary

Create `src/bin/typestate.rs` inside the crate. If it already contains an empty `main`, add only the test. Otherwise type both items.

```rust
fn main() {}

#[test]
fn replay_setup() {
    assert_eq!(std::time::Duration::from_secs(3).as_millis(), 3000);
}
```

## Check your work

```sh
cargo test -p x_stl_phases --bin typestate replay_setup
```

One test passes. If Cargo cannot find the target, check that the file is inside the crate’s `src/bin/` directory.


## 3. Know which program you’re running

Use `--bin typestate` for your work and `--example typestate` for the finished [reference implementation](../../examples/typestate.rs). Both use the standard library. Keep the [flight reference](reference.md) nearby. You’ll need the guard table in chapter 02 and the policy tables in chapter 04.

---

[All approaches](../README.md) · [Chapters](README.md) · [01 · Read a signal between samples](01-signals.md) →
