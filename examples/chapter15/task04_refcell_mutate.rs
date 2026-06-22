//! TASK 04 — RefCell<T>: interior mutability                  [WRITE THE TESTS]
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
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `mutate_through_shared` — the correct one and one with a single
//! planted bug. Your tests must PASS on the correct impl and FAIL on the
//! buggy one. A suite that passes on both tests nothing and is rejected;
//! so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   mutate_through_shared(cell: &RefCell<i32>)
//!     Through a SHARED `&RefCell<i32>`, ADDS exactly 10 to the value
//!     currently inside the cell (an in-place mutation; returns nothing).
//!       - starting at 5  → after one call the cell holds 15
//!       - calling it AGAIN adds another 10 → 25  (it adds, it doesn't set)
//!     The increment is +10 regardless of the starting value, and works
//!     for negatives and zero too:  -3 → 7,  0 → 10.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • one call on a fresh cell adds 10 (e.g. 5 → 15)
//!   • TWO calls accumulate, proving it ADDS rather than SETS (5 → 25)
//!   • a different / negative starting value (e.g. -3 → 7, or 0 → 10)
//!   • that the step is exactly +10, not +1 or +11
//! Always go through the `mutate` parameter — never the hidden module — so
//! the same tests run against both impls.

use rust_playground::twin;
use std::cell::RefCell;

/// Signature of the function under test.
type Mutate = fn(&RefCell<i32>);

/// YOUR TEST SUITE. Assert on `mutate`'s behaviour per the contract above.
fn check(mutate: Mutate) {
    todo!(
        "write assertions using `mutate`, e.g.\n\
         let cell = RefCell::new(5);\n\
         mutate(&cell);\n\
         assert_eq!(*cell.borrow(), 15);\n\
         mutate(&cell);\n\
         assert_eq!(*cell.borrow(), 25);\n\
         // ...now cover another start value to pin down +10 exactly"
    );
}

fn main() {
    twin::verify("ch15_task04", check, impls::good as Mutate, impls::bug as Mutate);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use std::cell::RefCell;
    pub fn good(cell: &RefCell<i32>) {
        *cell.borrow_mut() += 10;
    }
    pub fn bug(cell: &RefCell<i32>) {
        // planted bug: SETS the value to 10 instead of ADDING 10. Looks
        // right on a fresh cell that started at 0, but breaks on any other
        // start value and never accumulates across calls.
        *cell.borrow_mut() = 10;
    }
}
