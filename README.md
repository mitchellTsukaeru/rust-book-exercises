# Rust Book — Exercises (Solutions)

This is the **`solutions`** branch: a fully worked reference for the
[*The Rust Programming Language*](https://doc.rust-lang.org/book/) exercises,
covering chapters 03–21. Every `todo!()` stub is filled in and every task
prints `✓ ALL CHECKS PASSED` (or passes its `#[test]`s).

> **Want to do the exercises yourself?** Use the default
> [`main`](../../tree/main) branch instead — same files, but with the
> implementations replaced by `todo!()` stubs for you to complete.

## Quick start

```bash
git clone -b solutions git@github.com:mitchellTsukaeru/rust-book-exercises.git
cd rust-book-exercises

cargo run --example ch05_task01_define   # run one solved exercise
cargo run --example                      # list every exercise name
cargo test                               # run all test-based tasks
```

## Layout

| Path | What |
|------|------|
| `examples/chapterNN/` | One file per task (the solved exercises) |
| `src/` | Library + binary scaffolding shared across tasks |
| `tests/` | Integration tests for test-based tasks |
| `Cargo.toml` | Declares each `[[example]]` (subdir examples aren't auto-discovered) |

Compare against [`main`](../../tree/main) to see exactly what each task asked
you to implement.
