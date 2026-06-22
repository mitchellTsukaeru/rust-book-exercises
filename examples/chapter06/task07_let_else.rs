//! TASK 07 — `let ... else` (the "happy path" extractor)
//! Book: "Concise Control Flow with if let and let else"
//! Run:  cargo run --example ch06_task07_let_else
//!
//! `if let` keeps the matched value INSIDE its block. Sometimes you want
//! the opposite: pull the value out into the rest of the function, and
//! BAIL if the pattern doesn't match. That's `let ... else`:
//!
//!     let Some(m) = config else {
//!         return 0;            // else block MUST diverge: return / break / panic
//!     };
//!     // `m` is now in scope for the rest of the function
//!     m * 2
//!
//! This flattens code: no rightward drift, the success value lives at the
//! top level. The `else` arm handles failure and must leave the function
//! (return/break/continue/panic).
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `parse_or_zero(s: &str) -> u32`
//!     - Parse with `s.parse::<u32>()`, which returns `Result<u32, _>`.
//!     - Use `let Ok(n) = ... else { return 0; };` to grab the number
//!       or bail to 0 on parse failure.
//!     - Return `n` on success.
//!   HINT: `let Ok(n) = s.parse::<u32>() else { return 0; };`

fn parse_or_zero(s: &str) -> u32 {
    todo!("use a let-else on s.parse::<u32>() that returns 0 on failure, then return n")
}

fn main() {
    assert_eq!(parse_or_zero("42"), 42, "valid number parses");
    assert_eq!(parse_or_zero("abc"), 0, "garbage bails to 0");
    assert_eq!(parse_or_zero(""), 0, "empty bails to 0");
    assert_eq!(parse_or_zero("-1"), 0, "negative isn't a valid u32");
    println!("✓ ALL CHECKS PASSED — task07 done. Chapter 06 complete! 🦀");
}
