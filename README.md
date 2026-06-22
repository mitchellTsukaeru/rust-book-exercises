# Rust Book — Exercises

Learn-by-doing exercises for *The Rust Programming Language* (chapters 03–21).
Each task is a standalone file with a lecture header, `todo!()` stubs, and a
self-checking `main()`. Fill the stubs until it prints `✓ ALL CHECKS PASSED`.

## Run

```bash
cargo run --example ch05_task01_define   # run one exercise
cargo run --example                      # list every exercise name
```

Chapter 11 teaches the test framework, so it runs with `cargo test`:

```bash
cargo test --test chapter11_task01_assertions
```

See `src/lib.rs` for the full curriculum and recommended order.

## Branches

| Branch      | Contents                                                    |
|-------------|-------------------------------------------------------------|
| `main`      | Clean scaffold — all tasks reset to `todo!()`. Start here.  |
| `solutions` | A worked-through attempt (ch05 / ch10 / ch20 filled in).    |

To restart fresh at any time, just re-clone `main`. Peek at `solutions` if you
get stuck.
