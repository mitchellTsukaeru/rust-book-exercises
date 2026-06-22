//! TASK 01 — Vectors: create, push, access
//! Book: "Storing Lists of Values with Vectors"
//! Run:  cargo run --example ch08_task01_vec_basics
//!
//! A `Vec<T>` is a growable list of one type, stored on the heap:
//!
//!     let mut v = Vec::new();   // type inferred from first push
//!     v.push(1);
//!     v.push(2);
//!     let v2 = vec![1, 2, 3];   // vec! macro shortcut
//!
//! Two ways to read an element:
//!     v[2]        // panics if out of bounds
//!     v.get(2)    // returns Option<&T>: Some(&x) or None  (no panic)
//!
//! TIP: take a read-only list as `&[T]` (a slice) — it accepts both a
//! `&Vec<T>` and an array. More flexible than `&Vec<T>`.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `make_evens(count: usize) -> Vec<i32>`
//!         build [0, 2, 4, ...] with `count` items. Use Vec::new + push.
//!   2. `sum(v: &[i32]) -> i32`        — add them all up (for loop or .sum()).
//!   3. `get_at(v: &[i32], i: usize) -> Option<i32>`
//!         safe access via `v.get(i)`; return a copied value, not a ref.
//!         HINT: `v.get(i).copied()`

fn make_evens(count: usize) -> Vec<i32> {
    todo!("Vec::new(), then push 0, 2, 4, ... count times")
}

fn sum(v: &[i32]) -> i32 {
    todo!("sum every element")
}

fn get_at(v: &[i32], i: usize) -> Option<i32> {
    todo!("use v.get(i).copied()")
}

fn main() {
    assert_eq!(make_evens(4), vec![0, 2, 4, 6]);
    assert_eq!(make_evens(0), vec![], "zero items = empty vec");
    assert_eq!(sum(&[1, 2, 3, 4]), 10);
    assert_eq!(get_at(&[10, 20, 30], 1), Some(20));
    assert_eq!(get_at(&[10, 20, 30], 99), None, "out of bounds = None, no panic");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch08_task02_vec_iterate");
}
