//! TASK 03 — The Option enum
//! Book: "The Option Enum and Its Advantages Over Null Values"
//! Run:  cargo run --example ch06_task03_option
//!
//! Rust has NO null. Instead, the standard library gives you:
//!
//!     enum Option<T> {
//!         None,
//!         Some(T),
//!     }
//!
//! `Option<T>` and `T` are DIFFERENT types — you can't add `Option<i32>`
//! to an `i32`. The compiler forces you to handle the `None` case before
//! you can touch the value. That's how Rust kills null-pointer bugs.
//!
//! `Some`, `None`, and `Option` are in the prelude — no `Option::` needed.
//! Get the value out by matching:
//!
//!     match maybe {
//!         Some(v) => /* use v */,
//!         None    => /* fallback */,
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `plus_one(x: Option<i32>) -> Option<i32>`
//!         Some(i) -> Some(i + 1);   None -> None.
//!   2. `unwrap_or_zero(x: Option<i32>) -> i32`
//!         Some(i) -> i;             None -> 0.

fn plus_one(x: Option<i32>) -> Option<i32> {
    todo!("match Some(i) and None")
}

fn unwrap_or_zero(x: Option<i32>) -> i32 {
    todo!("match Some(i) -> i, None -> 0")
}

fn main() {
    assert_eq!(plus_one(Some(5)), Some(6));
    assert_eq!(plus_one(None), None, "None stays None");
    assert_eq!(unwrap_or_zero(Some(42)), 42);
    assert_eq!(unwrap_or_zero(None), 0, "None falls back to 0");
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch06_task04_match_binding");
}
