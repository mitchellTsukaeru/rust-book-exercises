//! TASK 01 — Box<T>: a recursive type on the heap        [WRITE THE TESTS]
//! Book: "Using Box<T> to Point to Data on the Heap"
//! Run:  cargo run --example ch15_task01_box_cons_list
//!
//! A `Box<T>` is the simplest smart pointer: it stores its value on the
//! heap and holds just a pointer on the stack. The classic need is a
//! RECURSIVE type. Try to write a cons list directly:
//!
//!     enum List { Cons(i32, List), Nil }   // ERROR: recursive without indirection
//!
//! The compiler can't size it: a `List` would contain a `List` would
//! contain a `List`... forever. `Box<List>` breaks the cycle — a box is
//! always one pointer wide, a known size:
//!
//!     enum List { Cons(i32, Box<List>), Nil }
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `sum` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   sum(list: &List) -> i32
//!     Adds every `i32` value in the cons list and returns the total.
//!       - Cons(value, rest) contributes `value` plus the sum of `rest`.
//!       - Nil contributes nothing: the empty list sums to 0.
//!     So 1 -> 2 -> 3 -> Nil sums to 6, and Nil alone sums to 0.
//!     The `List` enum is provided below; build values with
//!     `List::Cons(v, Box::new(...))` and `List::Nil`.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • the empty list `Nil` sums to 0  (this is what the bug breaks)
//!   • a single-element list `Cons(v, Nil)` sums to `v`
//!   • a multi-element list (e.g. 1,2,3) sums to the right total
//!   • a list whose values include 0 and/or negatives still totals correctly
//! Always go through the `sum` parameter — never the hidden module — so the
//! same tests run against both impls.

use rust_playground::twin;

/// The recursive cons list. You build values of this to feed to `sum`.
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

/// Signature of the function under test.
type Sum = fn(&List) -> i32;

/// YOUR TEST SUITE. Assert on `sum`'s behaviour per the contract above.
fn check(sum: Sum) {
    todo!(
        "write assertions using `sum`, e.g.\n\
         use List::{{Cons, Nil}};\n\
         let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));\n\
         assert_eq!(sum(&list), 6);\n\
         assert_eq!(sum(&Nil), 0);\n\
         // ...now cover a single element and negative values"
    );
}

fn main() {
    twin::verify("ch15_task01", check, impls::good as Sum, impls::bug as Sum);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use super::List;

    pub fn good(list: &List) -> i32 {
        match list {
            List::Cons(value, rest) => value + good(rest),
            List::Nil => 0,
        }
    }

    pub fn bug(list: &List) -> i32 {
        // planted bug: the base case returns 1 instead of 0, so every list
        // (including the empty one) comes out one too high.
        match list {
            List::Cons(value, rest) => value + bug(rest),
            List::Nil => 1,
        }
    }
}
