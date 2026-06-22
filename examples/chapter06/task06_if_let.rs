//! TASK 06 — Concise control flow with `if let`
//! Book: "Concise Control Flow with if let and let else"
//! Run:  cargo run --example ch06_task06_if_let
//!
//! When you care about ONE pattern and want to ignore the rest, a full
//! `match` is noisy:
//!
//!     match config {
//!         Some(m) => println!("max {m}"),
//!         None => {}                 // boilerplate you don't care about
//!     }
//!
//! `if let` is the shorthand — pattern on the left, value on the right,
//! optional `else` for everything that didn't match:
//!
//!     if let Some(m) = config {
//!         println!("max {m}");
//!     } else {
//!         println!("no max");
//!     }
//!
//! Trade-off: `if let` drops match's exhaustiveness check. Use it when you
//! genuinely handle only one case.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `describe_max(max: Option<u8>) -> String` using `if let / else`:
//!        Some(m) -> "max is {m}"     e.g. Some(9) -> "max is 9"
//!        None    -> "no max"

fn describe_max(max: Option<u8>) -> String {
    todo!("use if let Some(m) = max with an else branch for None")
}

fn main() {
    assert_eq!(describe_max(Some(9)), "max is 9");
    assert_eq!(describe_max(None), "no max");
    println!("✓ ALL CHECKS PASSED — task06 done. Next: cargo run --example ch06_task07_let_else");
}
