//! CHAPTER 11 — TASK 01: Assertion macros
//! Run:  cargo test --test chapter11_task01_assertions
//!
//! Rust's built-in test framework runs any function marked `#[test]`.
//! A test PASSES if it returns without panicking, and FAILS if it panics.
//! The assertion macros panic with a helpful message when a check fails:
//!
//!   - assert!(cond)            panics if `cond` is false
//!   - assert!(!cond)           panics if `cond` is true
//!   - assert_eq!(left, right)  panics unless left == right (prints both)
//!   - assert_ne!(left, right)  panics unless left != right (prints both)
//!
//! Prefer assert_eq! / assert_ne! over assert! for comparisons: when they
//! fail they print the two values, so you see WHAT went wrong.
//!
//! YOUR JOB: implement `add` and `is_even` so every test below passes.

fn add(a: i32, b: i32) -> i32 {
    todo!("return the sum of a and b")
}

fn is_even(n: i32) -> bool {
    todo!("return true when n is divisible by 2")
}

#[test]
fn add_combines_numbers() {
    assert_eq!(add(2, 3), 5);
    assert_eq!(add(-4, 4), 0);
    assert_ne!(add(2, 2), 5);
}

#[test]
fn is_even_detects_even_numbers() {
    assert!(is_even(0));
    assert!(is_even(10));
    assert!(!is_even(7));
    assert!(!is_even(-3));
}
