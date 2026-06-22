//! TASK 04 — Ignoring values: `_` and `..`
//! Book: "Pattern Syntax" → Ignoring Values in a Pattern
//! Run:  cargo run --example ch19_task04_ignoring
//!
//! `_` ignores ONE value in a pattern. `..` ignores MANY (the rest), as
//! long as it stays unambiguous:
//!
//!     let (first, .., last) = (1, 2, 3, 4, 5);   // first=1, last=5
//!     let (_, second, ..)   = (1, 2, 3, 4, 5);   // second=2
//!
//! You can't write `(.., x, ..)` — Rust must know which positions `..`
//! covers. One `..` per tuple/slice pattern.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `third_and_fifth(t: (i32, i32, i32, i32, i32)) -> (i32, i32)`
//!     return a tuple of the 3rd and 5th elements, ignoring the rest.
//!     HINT: destructure with `let (_, _, c, _, e) = t;`  (or use `..`
//!     where it stays unambiguous) and return (c, e).

fn third_and_fifth(t: (i32, i32, i32, i32, i32)) -> (i32, i32) {
    todo!("destructure t, ignore positions 1, 2, 4 with _, keep the 3rd and 5th")
}

fn main() {
    assert_eq!(third_and_fifth((10, 20, 30, 40, 50)), (30, 50));
    assert_eq!(third_and_fifth((1, 2, 3, 4, 5)), (3, 5));
    assert_eq!(third_and_fifth((-1, -2, -3, -4, -5)), (-3, -5));
    println!("✓ ALL CHECKS PASSED — task04 done. Chapter 19 complete! 🦀");
}
