//! TASK 04 — Ignoring values: `_` and `..`                  [WRITE THE TESTS]
//! Book: "Pattern Syntax" → Ignoring Values in a Pattern
//! Run:  cargo run --example ch19_task04_ignoring
//!
//! `_` ignores ONE value in a pattern. `..` ignores MANY (the rest), as
//! long as it stays unambiguous:
//!
//!     let (first, .., last) = (1, 2, 3, 4, 5);   // first=1, last=5
//!     let (_, second, ..)   = (1, 2, 3, 4, 5);   // second=2
//!
//! You can't write `(.., x, ..)` — Rust must know which positions `..`
//! covers. One `..` per tuple/slice pattern.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `third_and_fifth` — the correct one and one with a single planted
//! bug. Your tests must PASS on the correct impl and FAIL on the buggy one.
//! A suite that passes on both tests nothing and is rejected; so is an
//! empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   third_and_fifth(t: (i32, i32, i32, i32, i32)) -> (i32, i32)
//!     Given a 5-tuple, return a 2-tuple of its 3rd and 5th elements (the
//!     ones at index 2 and index 4), ignoring positions 1, 2 and 4. Order
//!     is (3rd, 5th):
//!       third_and_fifth((10, 20, 30, 40, 50)) == (30, 50)
//!     Values pass through unchanged — negatives, zeros and duplicates all
//!     come back exactly as they went in.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a basic case with all-distinct values (e.g. (10,20,30,40,50))
//!   • NEGATIVE values, to confirm sign is preserved
//!   • a tuple where the 3rd and 5th DIFFER from neighbouring positions so
//!     a wrong-index pick is caught (this is the behaviour the bug breaks)
//!   • the result ORDER is (3rd, 5th), not (5th, 3rd)
//! Always go through the `f` parameter — never the hidden module — so the
//! same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type ThirdFifth = fn((i32, i32, i32, i32, i32)) -> (i32, i32);

/// YOUR TEST SUITE. Assert on `f`'s behaviour per the contract above.
fn check(f: ThirdFifth) {
    todo!(
        "write assertions using `f`, e.g.\n\
         assert_eq!(f((10, 20, 30, 40, 50)), (30, 50));\n\
         assert_eq!(f((-1, -2, -3, -4, -5)), (-3, -5));\n\
         // ...now pick a tuple where index 2 and 4 differ from their\n\
         // neighbours so a wrong-position pick is caught, and check order"
    );
}

fn main() {
    twin::verify(
        "ch19_task04",
        check,
        impls::good as ThirdFifth,
        impls::bug as ThirdFifth,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(t: (i32, i32, i32, i32, i32)) -> (i32, i32) {
        let (_, _, c, _, e) = t;
        (c, e)
    }
    pub fn bug(t: (i32, i32, i32, i32, i32)) -> (i32, i32) {
        // planted bug: off-by-one — grabs the 4th instead of the 5th.
        let (_, _, c, d, _) = t;
        (c, d)
    }
}
