//! TASK 06 — Slices of other things (arrays)
//! Book: "Other Slices"
//! Run:  cargo run --example ch04_task06_array_slice
//!
//! Slices aren't just for strings. `&[T]` borrows part of an array or
//! vector the same way `&str` borrows part of a string:
//!
//!     let a = [1, 2, 3, 4, 5];
//!     let mid = &a[1..4];      // &[i32] == [2, 3, 4]
//!
//! Functions that read a sequence should take `&[T]` — it accepts arrays,
//! vecs, and sub-slices alike.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `middle(a: &[i32]) -> &[i32]`
//!         return everything EXCEPT the first and last element.
//!         Assume len >= 2. HINT: &a[1..a.len()-1]
//!   2. `max(a: &[i32]) -> Option<i32>`
//!         largest element, or None if the slice is empty.
//!         HINT: a.iter().max().copied()

fn middle(a: &[i32]) -> &[i32] {
    todo!("slice off the first and last elements")
}

fn max(a: &[i32]) -> Option<i32> {
    todo!("a.iter().max().copied()")
}

fn main() {
    assert_eq!(middle(&[1, 2, 3, 4, 5]), &[2, 3, 4]);
    assert_eq!(middle(&[10, 20]), &[] as &[i32], "len 2 leaves nothing in the middle");

    assert_eq!(max(&[3, 7, 2, 9, 4]), Some(9));
    assert_eq!(max(&[]), None, "empty has no max");
    println!("✓ ALL CHECKS PASSED — task06 done. Chapter 04 complete! 🦀");
}
