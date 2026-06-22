//! TASK 04 — RefCell<T>: interior mutability
//! Book: "RefCell<T> and the Interior Mutability Pattern"
//! Run:  cargo run --example ch15_task04_refcell_mutate
//!
//! Normally Rust enforces the borrow rules at COMPILE time: you can't get
//! a `&mut` through a `&`. `RefCell<T>` moves that check to RUNTIME — it
//! lets you mutate the value behind a shared reference, and PANICS if you
//! ever violate the rules (e.g. two mutable borrows at once):
//!
//!     use std::cell::RefCell;
//!     let cell = RefCell::new(5);
//!     *cell.borrow_mut() += 1;     // mutate through a &RefCell
//!     let v = *cell.borrow();      // read   through a &RefCell
//!
//! `borrow_mut()` hands you a `RefMut` (a smart pointer); deref it with
//! `*` to reach the inner value. This "interior mutability" is the escape
//! hatch when you KNOW your access is safe but the compiler can't prove it.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `mutate_through_shared(cell: &RefCell<i32>)`
//!     add 10 to the value INSIDE the cell, even though you only have a
//!     SHARED reference to it. HINT: deref borrow_mut and use += 10.

use std::cell::RefCell;

fn mutate_through_shared(cell: &RefCell<i32>) {
    todo!("get a mutable borrow of the inner i32 and add 10 to it")
}

fn main() {
    let cell = RefCell::new(5);
    mutate_through_shared(&cell);
    assert_eq!(*cell.borrow(), 15, "mutated to 15 through a shared &RefCell");

    mutate_through_shared(&cell);
    assert_eq!(*cell.borrow(), 25, "second call adds another 10");
    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch15_task05_rc_refcell");
}
