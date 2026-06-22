//! TASK 05 — Loops: loop, while, for
//! Book: "Control Flow" → "Repetition with Loops"
//! Run:  cargo run --example ch03_task05_loops
//!
//! `loop` runs forever until you `break`. A `break` can RETURN a value —
//! the loop expression evaluates to it:
//!
//!     let result = loop {
//!         counter += 1;
//!         if counter == 10 {
//!             break counter * 2;   // loop evaluates to 20
//!         }
//!     };
//!
//! `for` walks any iterator, including a range. Ranges are `start..end`
//! (end exclusive) or `start..=end` (end inclusive):
//!
//!     let mut total = 0;
//!     for i in 1..=5 {     // 1, 2, 3, 4, 5
//!         total += i;
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `first_square_over(limit: u32) -> u32`
//!        using a `loop`, find the first perfect square (1, 4, 9, 16, ...)
//!        strictly greater than `limit`, and break WITH that value.
//!        HINT: keep an n starting at 1; each pass test n*n; when n*n >
//!        limit, `break n * n;`. Otherwise n += 1.
//!   2. `sum_to(n: u32) -> u32`
//!        sum 1 + 2 + ... + n using a `for` over an inclusive range.
//!        (sum_to(0) should be 0.)

fn first_square_over(limit: u32) -> u32 {
    todo!("loop incrementing n, break n*n when it exceeds limit")
}

fn sum_to(n: u32) -> u32 {
    todo!("for i in 1..=n accumulate a total, then return it")
}

fn main() {
    assert_eq!(first_square_over(10), 16, "first square > 10 is 16");
    assert_eq!(first_square_over(0), 1, "first square > 0 is 1");
    assert_eq!(first_square_over(16), 25, "strictly greater: > 16 is 25");

    assert_eq!(sum_to(5), 15, "1+2+3+4+5");
    assert_eq!(sum_to(1), 1, "just 1");
    assert_eq!(sum_to(0), 0, "empty range sums to 0");
    assert_eq!(sum_to(100), 5050, "classic Gauss sum");
    println!("✓ ALL CHECKS PASSED — task05 done. Chapter 03 complete! 🦀");
}
