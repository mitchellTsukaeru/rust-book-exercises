//! TASK 02 — The `?` operator
//! Book: "A Shortcut for Propagating Errors: the ? Operator"
//! Run:  cargo run --example ch09_task02_question_mark
//!
//! Chaining `match` on every fallible call is noisy. The `?` operator does
//! it for you: on Ok it unwraps the value; on Err it RETURNS that error
//! from the current function immediately.
//!
//!     fn parse(s: &str) -> Result<i32, std::num::ParseIntError> {
//!         let n = s.parse::<i32>()?;   // bail out here if it fails
//!         Ok(n * 10)
//!     }
//!
//! `?` only works in a function whose return type is Result (or Option).
//! The error type must match (or be convertible to) the function's E.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `add_parsed(a: &str, b: &str) -> Result<i32, std::num::ParseIntError>`
//!     parse both strings to i32 with `?`, return Ok of their sum.
//!     If either fails to parse, `?` propagates the ParseIntError for you.

fn add_parsed(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    todo!("parse a and b with ?, then return Ok of the sum")
}

fn main() {
    assert_eq!(add_parsed("3", "4"), Ok(7));
    assert_eq!(add_parsed("-10", "10"), Ok(0));
    assert!(add_parsed("x", "4").is_err(), "bad first arg propagates Err");
    assert!(add_parsed("3", "y").is_err(), "bad second arg propagates Err");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch09_task03_combinators");
}
