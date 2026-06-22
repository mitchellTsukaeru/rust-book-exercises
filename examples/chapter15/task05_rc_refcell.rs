//! TASK 05 — Rc<RefCell<T>>: shared AND mutable                 [WRITE THE TESTS]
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
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `shared_pair` — the correct one and one with a single planted bug.
//! Your tests must PASS on the correct impl and FAIL on the buggy one. A
//! suite that passes on both tests nothing and is rejected; so is an empty
//! one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   shared_pair() -> (Rc<RefCell<i32>>, Rc<RefCell<i32>>)
//!     Returns TWO handles that are clones of the SAME `Rc<RefCell<i32>>`,
//!     with the cell starting at 0. Because both handles point at one cell:
//!       - `Rc::ptr_eq(&a, &b)` is true (they are the same allocation).
//!       - mutating through one handle (`*a.borrow_mut() += n`) is visible
//!         through the other (`*b.borrow() == n`), and vice-versa.
//!       - the strong count of the Rc is 2 (two live owners of one cell).
//!       - the cell's initial value, read through either handle, is 0.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • initial value read through either handle is 0
//!   • SHARED IDENTITY: a write through handle `a` is seen through handle
//!     `b` (this is the behaviour the bug most likely breaks)
//!   • a write through `b` is seen through `a` (symmetry)
//!   • the two handles are the same allocation (`Rc::ptr_eq` / strong_count == 2)
//! Always go through the `shared_pair` parameter — never the hidden module —
//! so the same tests run against both impls.

use rust_playground::twin;
use std::cell::RefCell;
use std::rc::Rc;

/// Signature of the factory under test.
type SharedPair = fn() -> (Rc<RefCell<i32>>, Rc<RefCell<i32>>);

/// YOUR TEST SUITE. Assert on `shared_pair`'s behaviour per the contract above.
fn check(shared_pair: SharedPair) {
    todo!(
        "write assertions using `shared_pair`, e.g.\n\
         let (a, b) = shared_pair();\n\
         assert_eq!(*a.borrow(), 0);            // starts at 0\n\
         *a.borrow_mut() += 5;\n\
         assert_eq!(*b.borrow(), 5);            // change visible via other handle\n\
         // ...now cover symmetry and that they're the SAME allocation"
    );
}

fn main() {
    twin::verify(
        "ch15_task05",
        check,
        impls::good as SharedPair,
        impls::bug as SharedPair,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use super::*;

    pub fn good() -> (Rc<RefCell<i32>>, Rc<RefCell<i32>>) {
        let shared = Rc::new(RefCell::new(0));
        let handle = Rc::clone(&shared); // second owner of the SAME cell
        (shared, handle)
    }

    pub fn bug() -> (Rc<RefCell<i32>>, Rc<RefCell<i32>>) {
        // planted bug: makes a SECOND, separate cell instead of cloning the
        // Rc — so the two handles do NOT share state. Same starting value,
        // so a test that only checks the initial 0 won't notice.
        let shared = Rc::new(RefCell::new(0));
        let handle = Rc::new(RefCell::new(0));
        (shared, handle)
    }
}
