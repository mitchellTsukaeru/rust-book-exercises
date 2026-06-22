//! TASK 03 — Rc<T>: multiple owners of the same data          [WRITE THE TESTS]
//! Book: "Rc<T>, the Reference Counted Smart Pointer" (+ ch11 Testing)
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
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `clone_counts` — the correct one and one with a single planted bug.
//! Your tests must PASS on the correct impl and FAIL on the buggy one. A
//! suite that passes on both tests nothing and is rejected; so is an empty
//! one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   clone_counts(n: usize) -> Vec<usize>
//!     Create ONE `Rc` holding any value, then `Rc::clone` it `n` more
//!     times, KEEPING every handle alive. Records the `Rc::strong_count`
//!     after the initial creation and after EACH clone, in order. So the
//!     result has length `n + 1` and reads `[1, 2, 3, ..., n + 1]`:
//!       - clone_counts(0) -> [1]            (just the original handle)
//!       - clone_counts(2) -> [1, 2, 3]      (1 original + 2 live clones)
//!       - clone_counts(4) -> [1, 2, 3, 4, 5]
//!     The point: each live `Rc::clone` bumps the shared count by exactly
//!     one, and the handles must stay in scope to hold the count up.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • the base case clone_counts(0) -> [1]
//!   • a small case like clone_counts(2) -> [1, 2, 3]
//!   • that the count actually GROWS by one per clone — i.e. the last
//!     element equals n + 1 for a larger n (this is what the bug breaks)
//!   • that the result length is exactly n + 1
//! Always go through the `clone_counts` parameter — never the hidden
//! module — so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type CloneCounts = fn(usize) -> Vec<usize>;

/// YOUR TEST SUITE. Assert on `clone_counts`'s behaviour per the contract.
fn check(clone_counts: CloneCounts) {
    todo!(
        "write assertions using `clone_counts`, e.g.\n\
         assert_eq!(clone_counts(0), vec![1]);\n\
         assert_eq!(clone_counts(2), vec![1, 2, 3]);\n\
         // ...now check the count keeps growing for a larger n, and the length"
    );
}

fn main() {
    twin::verify(
        "ch15_task03",
        check,
        impls::good as CloneCounts,
        impls::bug as CloneCounts,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use std::rc::Rc;

    pub fn good(n: usize) -> Vec<usize> {
        let original = Rc::new(42);
        let mut counts = vec![Rc::strong_count(&original)];
        let mut handles: Vec<Rc<i32>> = Vec::new();
        for _ in 0..n {
            handles.push(Rc::clone(&original));
            counts.push(Rc::strong_count(&original));
        }
        counts
    }

    pub fn bug(n: usize) -> Vec<usize> {
        // planted bug: each clone is dropped immediately instead of being
        // kept alive, so the count never grows past 1.
        let original = Rc::new(42);
        let mut counts = vec![Rc::strong_count(&original)];
        for _ in 0..n {
            let _ = Rc::clone(&original); // handle dropped at end of statement
            counts.push(Rc::strong_count(&original));
        }
        counts
    }
}
