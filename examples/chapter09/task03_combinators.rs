//! TASK 03 — Result/Option combinators
//! Book: "Recoverable Errors with Result" (methods that replace match)
//! Run:  cargo run --example ch09_task03_combinators
//!
//! Often you don't need a full `match` — handy methods collapse common
//! patterns into one call:
//!
//!     x.unwrap_or(default)   // Ok(v) -> v ;  Err(_) -> default
//!     x.map(|v| v + 1)       // transform the Ok value, leave Err as-is
//!     x.unwrap_or_else(|e| ..)  // like unwrap_or but computes the default
//!
//! `map` on a Result<T, E> gives Result<U, E>: the closure runs only on
//! success; an Err passes straight through untouched.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `parse_or(s: &str, default: i32) -> i32`
//!         parse s to i32; on failure return `default`. Use .unwrap_or.
//!         HINT: s.parse::<i32>().unwrap_or(default)
//!   2. `double_parsed(s: &str) -> Result<i32, std::num::ParseIntError>`
//!         parse s, and if it succeeds multiply by 2. Use .map (no `?`).

fn parse_or(s: &str, default: i32) -> i32 {
    todo!("parse s and fall back to default with unwrap_or")
}

fn double_parsed(s: &str) -> Result<i32, std::num::ParseIntError> {
    todo!("parse s, then use map to double the Ok value")
}

fn main() {
    assert_eq!(parse_or("42", -1), 42);
    assert_eq!(parse_or("oops", -1), -1, "bad parse falls back to default");

    assert_eq!(double_parsed("21"), Ok(42));
    assert!(double_parsed("nope").is_err(), "Err passes through map untouched");
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch09_task04_option_to_result");
}
