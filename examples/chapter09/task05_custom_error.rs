//! TASK 05 — Custom error types
//! Book: "To panic! or Not to panic!" + error-type design
//! Run:  cargo run --example ch09_task05_custom_error
//!
//! A `String` error loses structure — callers can't tell WHICH failure
//! happened without parsing text. An enum makes each failure a distinct,
//! matchable case:
//!
//!     #[derive(Debug, PartialEq)]
//!     enum MathError {
//!         DivByZero,
//!         Negative,
//!     }
//!     fn f(..) -> Result<i32, MathError> { ... }
//!
//! Now a caller can `match err { MathError::DivByZero => .., .. }` and the
//! compiler checks they handled every variant. Deriving Debug + PartialEq
//! lets tests print and compare the error.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define enum `MathError` with variants DivByZero and Negative.
//!      Derive Debug + PartialEq.
//!   2. `checked_sqrt_div(a: i32, b: i32) -> Result<i32, MathError>`
//!        - if b == 0  -> Err(MathError::DivByZero)
//!        - else if a < 0 -> Err(MathError::Negative)
//!        - otherwise  -> Ok(a / b)

// TODO 1: derive Debug + PartialEq, define MathError.

fn checked_sqrt_div(a: i32, b: i32) -> Result<i32, MathError> {
    todo!("check b == 0, then a < 0, else return Ok of a / b")
}

fn main() {
    assert_eq!(checked_sqrt_div(10, 2), Ok(5));
    assert_eq!(checked_sqrt_div(5, 0), Err(MathError::DivByZero));
    assert_eq!(checked_sqrt_div(-4, 2), Err(MathError::Negative));
    assert_eq!(checked_sqrt_div(9, 0), Err(MathError::DivByZero), "zero check wins first");
    println!("✓ ALL CHECKS PASSED — task05 done. Chapter 09 complete! 🦀");
}
