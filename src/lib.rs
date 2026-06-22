//! Rust Book — learn-by-doing exercises (chapters 03–21).
//!
//! Each task is a standalone file with a lecture header, `todo!()` stubs,
//! and a self-checking `main()`. Fill the stubs until it prints
//! "✓ ALL CHECKS PASSED". Broken task never blocks another.
//!
//! RUN:   cargo run --example chNN_taskMM_name
//! LIST:  cargo run --example          (prints every exercise name)
//!
//! ── Curriculum ───────────────────────────────────────────────────────
//!   ch03  Common Concepts ....... ch03_task01_variables_mutability ... (5)
//!   ch04  Ownership ............. ch04_task01_move ................... (6)
//!   ch05  Structs .............. ch05_task01_define ................. (8)
//!   ch06  Enums & Matching ..... ch06_task01_define_enum ........... (7)
//!   ch08  Collections .......... ch08_task01_vec_basics ............ (8)
//!   ch09  Error Handling ....... ch09_task01_result_match .......... (5)
//!   ch10  Generics/Traits/Lifetimes  ch10_task01_generic_fn ........ (6)
//!   ch12  minigrep (core) ...... ch12_task01_search ................ (3)
//!   ch13  Closures & Iterators . ch13_task01_closures_basics ....... (5)
//!   ch15  Smart Pointers ....... ch15_task01_box_cons_list ......... (5)
//!   ch16  Concurrency .......... ch16_task01_threads_join .......... (3)
//!   ch18  OOP Features ......... ch18_task01_encapsulation ......... (3)
//!   ch19  Patterns & Matching .. ch19_task01_literals_ranges_or .... (4)
//!   ch20  Advanced Features .... ch20_task01_unsafe_raw_pointers ... (4)
//!   ch21  Final Project ........ ch21_task01_thread_pool + GUIDE.md . (1)
//!
//! ── ch11 Tests is DIFFERENT ──────────────────────────────────────────
//!   Teaches the test framework itself, so it lives in tests/ and runs
//!   with cargo test, not cargo run:
//!     cargo test --test chapter11_task01_assertions
//!     cargo test --test chapter11_task02_should_panic
//!     cargo test --test chapter11_task03_result_tests
//!
//! ── Recommended order ────────────────────────────────────────────────
//!   03 → 04 → 05 → 06 → 08 → 09 → 10 → 11 → 12 → 13 → 15 → 16 → 18 → 19
//!   → 20 → 21. (Do ch04 Ownership early — everything leans on it.)
//!
//! ── Not scaffolded (don't fit auto-checked single-file exercises) ─────
//!   ch01 setup · ch02 guessing game (stdin/rand) · ch07 modules (file
//!   layout) · ch14 cargo/crates.io (tooling) · ch17 async (needs an
//!   executor crate like tokio). ch21's full web server is in GUIDE.md.
//!
//! Adding a chapter: mkdir examples/chapterNN, drop taskMM_*.rs files in,
//! add a [[example]] entry per file to Cargo.toml (name them chNN_*).
//! Solutions: ask and they appear in examples/chapterNN/solutions/.
//!
//! ── ch12+ flip: YOU write the tests ───────────────────────────────────
//!   After ch11 (Testing) the tasks invert: the implementation is given
//!   and hidden, and you write the test suite. The `twin` harness grades
//!   it by running your tests against a correct impl (must pass) and a
//!   buggy one (must fail). See the `twin` module.

pub mod twin;
