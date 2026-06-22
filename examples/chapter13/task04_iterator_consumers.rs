//! TASK 04 — Consuming adapters: sum & fold                  [WRITE THE TESTS]
//! Book: "Methods that Consume the Iterator"
//! Run:  cargo run --example ch13_task04_iterator_consumers
//!
//! Consumers drive an iterator to completion and produce a single value.
//!
//!     let total: i32 = v.iter().sum();          // built-in reducer
//!     let total = v.iter().fold(0, |acc, &x| acc + x);  // general reducer
//!
//! `fold(init, |acc, item| ...)` threads an accumulator through every item:
//! start at `init`, apply the closure to each, return the final acc. `sum`,
//! `product`, `count`, `max` are all specializations of this idea.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `reduce` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   reduce(v: &[i32]) -> (i32, i32)
//!     Returns a pair `(sum_of_squares, product)`:
//!       • sum_of_squares: the sum of x*x over every element.
//!           sum_sq([1,2,3]) = 1 + 4 + 9 = 14;  sum_sq([]) = 0
//!       • product: every element multiplied together; the EMPTY slice
//!           yields the multiplicative identity 1 (not 0).
//!           product([1,2,3,4]) = 24;  product([]) = 1
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • sum_of_squares of a non-trivial slice (e.g. [1,2,3] -> 14)
//!   • product of a non-trivial slice (e.g. [1,2,3,4] -> 24)
//!   • the EMPTY slice -> (0, 1)  (this is the edge the bug most likely breaks)
//!   • a slice containing a negative, so squares stay positive (e.g. [-2,3])
//! Always go through the `reduce` parameter — never the hidden module — so
//! the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test: returns (sum_of_squares, product).
type Reduce = fn(&[i32]) -> (i32, i32);

/// YOUR TEST SUITE. Assert on `reduce`'s behaviour per the contract above.
fn check(reduce: Reduce) {
    todo!(
        "write assertions using `reduce`, e.g.\n\
         assert_eq!(reduce(&[1, 2, 3]), (14, 6));\n\
         assert_eq!(reduce(&[]), (0, 1));\n\
         // ...now cover product and the empty-slice identity"
    );
}

fn main() {
    twin::verify("ch13_task04", check, impls::good as Reduce, impls::bug as Reduce);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(v: &[i32]) -> (i32, i32) {
        let sum_sq = v.iter().map(|&x| x * x).sum();
        let product = v.iter().fold(1, |acc, &x| acc * x);
        (sum_sq, product)
    }
    pub fn bug(v: &[i32]) -> (i32, i32) {
        let sum_sq = v.iter().map(|&x| x * x).sum();
        // planted bug: folds from 0 instead of 1, so every product is 0
        // and the empty-slice identity is wrong (returns 0, not 1).
        let product = v.iter().fold(0, |acc, &x| acc * x);
        (sum_sq, product)
    }
}
