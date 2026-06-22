//! TASK 04 — Control flow with `if`
//! Book: "Control Flow" → "if Expressions"
//! Run:  cargo run --example ch03_task04_control_flow_if
//!
//! `if` takes a `bool` condition (no parentheses needed, no truthiness —
//! the condition MUST be a real bool):
//!
//!     if n < 0 {
//!         ...
//!     } else if n == 0 {
//!         ...
//!     } else {
//!         ...
//!     }
//!
//! Because `if` is an EXPRESSION, you can assign its result — both arms
//! must produce the same type:
//!
//!     let x = if cond { 1 } else { 2 };
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `classify(n: i32) -> &'static str`
//!        return "neg" if n < 0, "zero" if n == 0, else "pos".
//!   2. `pick(cond: bool) -> i32`
//!        use a `let x = if cond ... else ...;` to choose 10 when true,
//!        20 when false, then return x.

fn classify(n: i32) -> &'static str {
    todo!("if/else if/else returning neg, zero, or pos")
}

fn pick(cond: bool) -> i32 {
    todo!("let x = if cond then 10 else 20; return x")
}

fn main() {
    assert_eq!(classify(-5), "neg", "negative");
    assert_eq!(classify(0), "zero", "zero");
    assert_eq!(classify(42), "pos", "positive");

    assert_eq!(pick(true), 10, "true picks 10");
    assert_eq!(pick(false), 20, "false picks 20");
    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch03_task05_loops");
}
