//! TASK 02 — The three closure traits: Fn, FnMut, FnOnce          [WRITE THE TESTS]
//! Book: "Moving Captured Values Out of Closures and the Fn Traits"
//! Run:  cargo run --example ch13_task02_fn_traits
//!
//! How a closure uses its captures decides which trait(s) it implements:
//!
//!   FnOnce  — consumes captures; callable at least once. ALL closures.
//!   FnMut   — mutably borrows captures; can be called many times, mutating.
//!   Fn      — only reads captures (or none); call repeatedly, no mutation.
//!
//! A function that calls its closure MORE THAN ONCE while letting it mutate
//! state needs `F: FnMut`, and must hold it in a `mut` binding:
//!
//!     fn run_twice<F: FnMut()>(mut f: F) { f(); f(); }
//!
//! The function under test here, `call_twice`, takes a `&mut dyn FnMut()` and
//! must invoke it EXACTLY twice. Because the closure mutably borrows state,
//! you can pass one that bumps a counter and observe how many times it ran.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `call_twice` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   call_twice(f: &mut dyn FnMut())
//!     Invokes `f` EXACTLY twice — no more, no fewer. Each invocation is a
//!     plain call to `f()`. It must work with a closure that mutates state
//!     through its captures (it takes `FnMut`), and the two calls happen in
//!     sequence so a counter starting at 0 ends at 2.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a counter closure bumped from 0 — after call_twice it must equal 2
//!     (this is the behaviour the bug most likely breaks: wrong call count)
//!   • starting from a non-zero value (e.g. 10 → 12) so you test the COUNT
//!     of calls, not just "non-zero"
//!   • that the closure really is invoked (count changed, not left at start)
//!   • a closure pushing a marker each call → the result has length 2
//! Always go through the `call_twice` parameter — never the hidden module —
//! so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type CallTwice = fn(&mut dyn FnMut());

/// YOUR TEST SUITE. Assert on `call_twice`'s behaviour per the contract above.
fn check(call_twice: CallTwice) {
    todo!(
        "write assertions using `call_twice`, e.g.\n\
         let mut n = 0;\n\
         call_twice(&mut || n += 1);\n\
         assert_eq!(n, 2);\n\
         // ...now test from a non-zero start and the count of calls"
    );
}

fn main() {
    twin::verify(
        "ch13_task02",
        check,
        impls::good as CallTwice,
        impls::bug as CallTwice,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(f: &mut dyn FnMut()) {
        f();
        f();
    }
    pub fn bug(f: &mut dyn FnMut()) {
        // planted bug: calls the closure only once, not twice.
        f();
    }
}
