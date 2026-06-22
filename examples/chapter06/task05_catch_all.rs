//! TASK 05 — Catch-all patterns: `other` and `_`
//! Book: "Catch-all Patterns and the _ Placeholder"
//! Run:  cargo run --example ch06_task05_catch_all
//!
//! match is exhaustive, but you don't have to list every value. Two ways
//! to mop up the rest:
//!
//!     match dice {
//!         3 => ...,
//!         7 => ...,
//!         other => move_player(other),   // BIND the leftover value
//!     }
//!
//!     match dice {
//!         3 => ...,
//!         7 => ...,
//!         _ => reroll(),                 // IGNORE the leftover value
//!     }
//!
//! Rule: a named arm like `other` captures and lets you use the value;
//! `_` matches but throws it away. Catch-all MUST come last (arms are
//! tried top to bottom).
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `describe_roll(n: u8) -> String`  (uses a BOUND catch-all)
//!        3     -> "fancy hat"
//!        7     -> "lose"
//!        other -> "move {other}"     e.g. 5 -> "move 5"
//!   2. `is_special(n: u8) -> bool`    (uses `_` to ignore the rest)
//!        3 or 7 -> true
//!        _      -> false

fn describe_roll(n: u8) -> String {
    todo!("match 3, 7, and a bound `other`")
}

fn is_special(n: u8) -> bool {
    todo!("match 3 => true, 7 => true, _ => false")
}

fn main() {
    assert_eq!(describe_roll(3), "fancy hat");
    assert_eq!(describe_roll(7), "lose");
    assert_eq!(describe_roll(5), "move 5", "catch-all binds the value");

    assert!(is_special(3));
    assert!(is_special(7));
    assert!(!is_special(5), "_ arm returns false");

    println!("✓ ALL CHECKS PASSED — task05 done. Next: cargo run --example ch06_task06_if_let");
}
