//! TASK 03 — Match guards and `@` bindings
//! Book: "Pattern Syntax" → Extra Conditionals with Match Guards / @ Bindings
//! Run:  cargo run --example ch19_task03_guards_and_at
//!
//! A MATCH GUARD is an extra `if` condition on an arm. The arm fires only
//! when the pattern matches AND the guard is true:
//!
//!     match n {
//!         x if x < 0 => "negative",   // pattern binds x, guard tests it
//!         0          => "zero",
//!         _          => "positive",
//!     }
//!
//! An `@` BINDING captures a value WHILE also testing it against a pattern
//! — you get to keep the matched value and constrain it at once:
//!
//!     match id {
//!         n @ 1..=5 => format!("low id {n}"),  // matches 1..=5, binds it as n
//!         _         => String::from("other"),
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `classify(n: i32) -> String`:
//!     - guard arm:  n if n < 0       -> "negative"
//!     - @ binding:  id @ 1..=5       -> "low id N"   (e.g. 3 -> "low id 3")
//!     - literal:    0                -> "zero"
//!     - catch-all:  _                -> "big"
//!   Use format! for the "low id N" arm.

fn classify(n: i32) -> String {
    todo!("match: guard for negatives, @ binding for 1..=5, literal 0, then _")
}

fn main() {
    assert_eq!(classify(-3), "negative");
    assert_eq!(classify(0), "zero");
    assert_eq!(classify(3), "low id 3", "@ binding keeps the value");
    assert_eq!(classify(5), "low id 5");
    assert_eq!(classify(99), "big");
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch19_task04_ignoring");
}
