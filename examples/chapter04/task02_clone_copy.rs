//! TASK 02 — Clone vs Copy
//! Book: "Variables and Data Interacting with Clone" + "Stack-Only Data: Copy"
//! Run:  cargo run --example ch04_task02_clone_copy
//!
//! Move avoids copying heap data. When you genuinely want a second,
//! independent heap copy, ask for it explicitly with `.clone()`:
//!
//!     let s1 = String::from("hi");
//!     let s2 = s1.clone();   // deep copy; both valid afterward
//!
//! Simple stack-only types (i32, bool, char, f64, tuples of these) are
//! `Copy`: assigning them copies instead of moving, so the original stays
//! valid. That's why you never `.clone()` an integer.
//!
//!     let x = 5;
//!     let y = x;   // x is COPIED; x still usable
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `duplicate(s: &String) -> String`
//!         given a BORROW, return an independent owned copy. Use .clone().
//!         (Borrow in, owned out — caller keeps their original.)
//!   2. `double(n: i32) -> i32`
//!         return n + n. i32 is Copy, so the caller's value is untouched
//!         even though you received it by value.

fn duplicate(s: &String) -> String {
    todo!("clone the borrowed String into an owned one")
}

fn double(n: i32) -> i32 {
    todo!("n + n")
}

fn main() {
    let original = String::from("data");
    let copy = duplicate(&original);
    assert_eq!(copy, "data");
    assert_eq!(original, "data", "original still usable — we only borrowed it");

    let n = 21;
    assert_eq!(double(n), 42);
    assert_eq!(n, 21, "i32 is Copy — n untouched by the call");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch04_task03_borrow");
}
