//! TASK 03 — Rc<T>: multiple owners of the same data
//! Book: "Rc<T>, the Reference Counted Smart Pointer"
//! Run:  cargo run --example ch15_task03_rc_shared
//!
//! Ownership is normally exclusive — one owner per value. But sometimes a
//! value must be SHARED: many parts of a program reading the same data,
//! with no single clear owner (e.g. two lists sharing a tail). `Rc<T>`
//! (Reference Counted) enables this for single-threaded code:
//!
//!     use std::rc::Rc;
//!     let a = Rc::new(5);
//!     let b = Rc::clone(&a);   // NOT a deep copy — just bumps the count
//!     let c = Rc::clone(&a);
//!     Rc::strong_count(&a);    // -> 3
//!
//! `Rc::clone` only increments a counter and hands back another handle to
//! the SAME data. The value is dropped when the last handle goes away.
//! Note: Rc gives shared READ access only (no mutation — that's RefCell).
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `share_count() -> usize`
//!     1. Create an Rc holding any value.
//!     2. Clone it twice (Rc::clone), keeping all handles in scope.
//!     3. Return Rc::strong_count of the original.
//!     The three live handles mean the count is 3.

use std::rc::Rc;

fn share_count() -> usize {
    todo!("make an Rc, clone it twice keeping the handles, return the strong_count")
}

fn main() {
    assert_eq!(share_count(), 3, "1 original + 2 clones = 3 live owners");
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch15_task04_refcell_mutate");
}
