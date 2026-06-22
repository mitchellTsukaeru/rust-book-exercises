//! TASK 01 — Literals, OR patterns, and ranges
//! Book: "Pattern Syntax" → Matching Literals / Multiple Patterns / Ranges
//! Run:  cargo run --example ch19_task01_literals_ranges_or
//!
//! A `match` arm can be more than a single value:
//!
//!     match n {
//!         0           => "zero",       // a literal
//!         1 | 2 | 3   => "small",      // OR pattern: any of these
//!         4..=9       => "mid",        // inclusive range 4 through 9
//!         _           => "other",      // catch-all
//!     }
//!
//! Arms are tried top to bottom — the FIRST match wins. So order matters:
//! put the specific arms before the general ones.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `categorize(n: i32) -> &'static str` with a match that has:
//!     - a literal arm:           0           -> "zero"
//!     - an OR pattern:           2 | 3 | 5 | 7 -> "small prime"
//!     - an inclusive range arm:  1..=9        -> "digit"
//!     - a catch-all:             _            -> "other"
//!   ORDER MATTERS: the prime arm must come BEFORE the 1..=9 range arm,
//!   or 3 would match "digit" first.

fn categorize(n: i32) -> &'static str {
    todo!("match with literal 0, OR pattern for primes, range 1..=9, then _")
}

fn main() {
    assert_eq!(categorize(0), "zero");
    assert_eq!(categorize(3), "small prime", "primes win over the digit range");
    assert_eq!(categorize(7), "small prime");
    assert_eq!(categorize(4), "digit", "in 1..=9 but not prime");
    assert_eq!(categorize(1), "digit");
    assert_eq!(categorize(42), "other");
    assert_eq!(categorize(-5), "other", "negatives fall through to _");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch19_task02_destructuring");
}
