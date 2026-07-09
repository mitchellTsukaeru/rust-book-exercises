# Rust Book — Exercises

Learn-by-doing exercises for [*The Rust Programming Language*](https://doc.rust-lang.org/book/)
(the official book), covering chapters 03–21. Every concept is a small,
self-checking program you complete yourself.

Each task is a standalone file with three parts:

1. A **lecture header** (`//!` doc comment) explaining the concept with examples.
2. `todo!()` **stubs** marking exactly what you implement.
3. A self-checking **`main()`** (or `#[test]`s) that asserts your work.

Fill the stubs until the program prints `✓ ALL CHECKS PASSED`. A broken task
never blocks another — do them in any order.

### After ch11, the tasks flip: *you* write the tests

ch11 is the Testing chapter. From **ch12 on**, most tasks invert the model: the
implementation is already written (and hidden), and **you write the test
suite**. A buggy-twin harness grades it — it runs your tests against a correct
implementation (they must **pass**) and against one with a single planted bug
(they must **fail**, i.e. catch it). A suite that passes on both tests nothing
and is rejected, as is an empty one. Read the `THE CONTRACT` block in each
file's header and fill `check(...)`. (A few ch12+ tasks — concurrency timing,
pure-syntax drills — stay author-checked, since a buggy twin isn't meaningful.)

## Quick start

```bash
git clone git@github.com:mitchellTsukaeru/rust-book-exercises.git
cd rust-book-exercises

cargo run --example ch05_task01_define   # run one exercise
cargo run --example                      # list every exercise name
```

Open the file named in the error (e.g. `examples/chapter05/task01_define.rs`),
read the header, replace each `todo!(...)` with real code, and re-run until it
passes. Then move to the next.

## Progress tracker (TUI)

A zero-dependency terminal UI to see everything at a glance, run tasks, and
remember what's done:

```bash
cargo run --bin tracker
```

It lists every chapter with a completion gauge. Run a task from inside it and it
**auto-checks** the result (`cargo run --example …` exiting 0 = done) and
**saves progress to `progress.txt`** — a plain, human-readable file that's
restored next launch. `progress.txt` is git-ignored, so your progress stays
local.

Statuses: `✓` DONE · `✗` FAILING (code written but checks fail) · `○` TODO
(still has `todo!()`) · `?` not run yet.

| Key | Action |
|-----|--------|
| `j`/`k`, `↑`/`↓` | move · `g`/`G` jump top/bottom |
| `Enter`/`Space` | expand a chapter, or run the selected task |
| `r` / `R` | run selected task / run **all** tasks |
| `e` | open the selected task in **nvim** (nvim required) |
| `s` / `q` | save / quit (also saves) |

Built with std only — same "no external crates" rule as the exercises. It
tracks the `[[example]]` tasks; the three ch11 tasks run via `cargo test` (see
below) and aren't in the tracker yet.

## Curriculum

Recommended order: do **ch04 (Ownership) early** — everything leans on it.

| Ch | Topic | Start with | Tasks |
|----|-------|-----------|-------|
| 03 | Common concepts | `ch03_task01_variables_mutability` | 5 |
| 04 | Ownership | `ch04_task01_move` | 6 |
| 05 | Structs | `ch05_task01_define` | 8 |
| 06 | Enums & matching | `ch06_task01_define_enum` | 7 |
| 08 | Collections | `ch08_task01_vec_basics` | 8 |
| 09 | Error handling | `ch09_task01_result_match` | 5 |
| 10 | Generics / traits / lifetimes | `ch10_task01_generic_fn` | 6 |
| 11 | Writing tests | `cargo test` — see below | 3 |
| 12 | minigrep (core) | `ch12_task01_search` | 3 |
| 13 | Closures & iterators | `ch13_task01_closures_basics` | 5 |
| 15 | Smart pointers | `ch15_task01_box_cons_list` | 5 |
| 16 | Concurrency | `ch16_task01_threads_join` | 3 |
| 18 | OOP features | `ch18_task01_encapsulation` | 3 |
| 19 | Patterns & matching | `ch19_task01_literals_ranges_or` | 4 |
| 20 | Advanced features | `ch20_task01_unsafe_raw_pointers` | 4 |
| 21 | Final project | `ch21_task01_thread_pool` + `GUIDE.md` | 1 |

**Chapter 11 is different.** It teaches the test framework itself, so it lives
in `tests/` and runs with `cargo test`, not `cargo run`:

```bash
cargo test --test chapter11_task01_assertions
cargo test --test chapter11_task02_should_panic
cargo test --test chapter11_task03_result_tests
```

**Not scaffolded** (don't fit auto-checked single-file exercises): ch01 setup ·
ch02 guessing game (stdin/rand) · ch07 modules (file layout) · ch14 cargo/crates.io
(tooling) · ch17 async (needs an executor crate). Chapter 21's full web server is
written out as a walkthrough in `examples/chapter21/GUIDE.md`.

## Branches

| Branch | Contents |
|--------|----------|
| `main` | Clean scaffold — every task reset to `todo!()`. **Start here.** |
| `solutions` | A worked-through reference (ch05 / ch10 / ch20 filled in). |

To **restart from scratch** at any time, just re-clone `main` (or
`git checkout main -- examples tests`). Stuck on a task? Peek at the same file on
the `solutions` branch:

```bash
git show solutions:examples/chapter05/task01_define.rs
```

## Layout

```
examples/chapterNN/taskMM_*.rs   one exercise per file (run via cargo run --example)
tests/chapter11_*.rs             chapter 11 — runs via cargo test
src/lib.rs                       curriculum overview + conventions
src/bin/tracker.rs               progress-tracker TUI (cargo run --bin tracker)
Cargo.toml                       one [[example]] entry per exercise
progress.txt                     tracker's saved progress (git-ignored, auto-created)
```

Examples in subdirectories aren't auto-discovered by Cargo, so each is declared
in `Cargo.toml`. Names are `chNN_taskMM_*` to stay unique across chapters.

### Adding a chapter

1. `mkdir examples/chapterNN`, drop in `taskMM_*.rs` files.
2. Add a `[[example]]` entry per file to `Cargo.toml` (name it `chNN_*`).
3. Follow the existing file shape: `//!` lecture header → `todo!()` stubs →
   self-checking `main()` ending in `println!("✓ ALL CHECKS PASSED …")`.

## Requirements

A recent stable Rust toolchain (edition 2024). Install via [rustup](https://rustup.rs/).
No external crates — everything uses `std`, including the tracker TUI.

The tracker's `e` (open in editor) key needs `nvim` on your `PATH`; every other
feature works without it.
