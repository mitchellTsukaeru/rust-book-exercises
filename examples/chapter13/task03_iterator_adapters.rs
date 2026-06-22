//! TASK 03 — Iterator adapters: filter & map                [WRITE THE TESTS]
//! Book: "Processing a Series of Items with Iterators" +
//!       "Methods that Produce Other Iterators"
//! Run:  cargo run --example ch13_task03_iterator_adapters
//!
//! Iterators are LAZY: adapters like `map` and `filter` build a new iterator
//! but do no work until a consumer (like `collect`) drives them.
//!
//!     v.iter()                  // borrowing iterator of &i32
//!      .filter(|&&x| x % 2 == 0) // keep evens (note the double-&: &&i32)
//!      .map(|&x| x * 2)          // transform each
//!      .collect()                // run it, gather into a Vec
//!
//! `filter` hands the closure a REFERENCE to each item; `iter()` items are
//! already `&i32`, so the closure sees `&&i32` — pattern `|&&x|` peels both.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `evens_doubled` — the correct one and one with a single planted bug.
//! Your tests must PASS on the correct impl and FAIL on the buggy one. A
//! suite that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   evens_doubled(v: &[i32]) -> Vec<i32>
//!     Walks `v` in order. Keeps ONLY the even numbers, doubles each kept
//!     value, and collects the results into a Vec, preserving order.
//!       - evenness is `x % 2 == 0`, so 0 is even and NEGATIVE evens count
//!         too (-4 is even → kept → -8).
//!       - odd numbers are dropped entirely (not doubled, not kept).
//!       - an input with no evens → empty Vec; an empty input → empty Vec.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a mix of evens and odds (e.g. [1,2,3,4,5,6] → [4,8,12]) so you see
//!     BOTH filtering AND doubling, with order preserved
//!   • an input with NO evens → empty Vec
//!   • an empty slice → empty Vec
//!   • zero and/or NEGATIVE evens (this is the behaviour the bug most
//!     likely breaks — make sure 0 and -2 are treated as even)
//! Always go through the `evens_doubled` parameter — never the hidden
//! module — so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type EvensDoubled = fn(&[i32]) -> Vec<i32>;

/// YOUR TEST SUITE. Assert on `evens_doubled`'s behaviour per the contract.
fn check(evens_doubled: EvensDoubled) {
    todo!(
        "write assertions using `evens_doubled`, e.g.\n\
         assert_eq!(evens_doubled(&[1, 2, 3, 4]), vec![4, 8]);\n\
         assert_eq!(evens_doubled(&[]), Vec::<i32>::new());\n\
         // ...now cover no-evens, and zero / negative evens"
    );
}

fn main() {
    twin::verify(
        "ch13_task03",
        check,
        impls::good as EvensDoubled,
        impls::bug as EvensDoubled,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(v: &[i32]) -> Vec<i32> {
        v.iter().filter(|&&x| x % 2 == 0).map(|&x| x * 2).collect()
    }
    pub fn bug(v: &[i32]) -> Vec<i32> {
        // planted bug: uses `x % 2 == 1` to detect evens, which is wrong for
        // 0 and for negative numbers (in Rust, -3 % 2 == -1, not 1), so it
        // keeps the WRONG values.
        v.iter().filter(|&&x| x % 2 == 1).map(|&x| x * 2).collect()
    }
}
