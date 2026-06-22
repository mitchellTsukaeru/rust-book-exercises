//! TASK 05 — Rc<RefCell<T>>: shared AND mutable
//! Book: "Having Multiple Owners of Mutable Data by Combining Rc<T> and RefCell<T>"
//! Run:  cargo run --example ch15_task05_rc_refcell
//!
//! Each piece solves half the problem:
//!   - `Rc<T>`      = many owners, but read-only.
//!   - `RefCell<T>` = mutable through a shared ref, but single owner.
//! Stack them — `Rc<RefCell<T>>` — and you get data with MANY owners that
//! any owner can MUTATE, with every owner seeing the change:
//!
//!     use std::rc::Rc;
//!     use std::cell::RefCell;
//!     let shared = Rc::new(RefCell::new(0));
//!     let handle = Rc::clone(&shared);   // second owner of the SAME cell
//!     *handle.borrow_mut() += 5;         // mutate via one handle...
//!     // ...the other handle sees it too: *shared.borrow() == 5
//!
//! The Rc is cloned (shared ownership); the RefCell inside is what allows
//! the mutation. This is the foundational pattern for graphs, shared
//! state, and the book's mutable cons list.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `bump_shared() -> i32`
//!     1. Create an `Rc<RefCell<i32>>` starting at 0.
//!     2. Clone the Rc to get a second handle to the SAME cell.
//!     3. Mutate through ONE handle (add some amount via borrow_mut).
//!     4. Return the value read through the OTHER handle — it reflects the
//!        change because both point at one shared cell.

use std::cell::RefCell;
use std::rc::Rc;

fn bump_shared() -> i32 {
    todo!("make an Rc<RefCell<i32>> at 0, clone it, mutate via one handle, return value read via the other")
}

fn main() {
    let v = bump_shared();
    assert!(v > 0, "mutation through one handle must be visible via the other");
    // Run it twice to prove it's deterministic, not leftover state.
    assert_eq!(bump_shared(), v, "same logic, same result each call");
    println!("✓ ALL CHECKS PASSED — task05 done. Chapter 15 complete! 🦀");
}
