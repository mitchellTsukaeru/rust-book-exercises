//! TASK 01 — Closures: anonymous functions that capture their environment  [WRITE THE TESTS]
//! Book: "Closures: Anonymous Functions that Capture Their Environment"
//! Run:  cargo run --example ch13_task01_closures_basics
//!
//! A closure is an inline function you can store in a variable and pass
//! around. Syntax: params between pipes, body after:
//!
//!     let add_one = |x| x + 1;          // types usually inferred
//!     let add_one = |x: i32| -> i32 { x + 1 };   // fully annotated
//!     add_one(5);                       // call like a function
//!
//! The superpower vs a plain `fn`: a closure can CAPTURE variables from
//! the surrounding scope — it "closes over" them:
//!
//!     let factor = 3;
//!     let scale = |x| x * factor;       // `factor` captured from outside
//!     scale(10);                        // 30
//!
//! A function can accept any closure via a generic bound `F: Fn(i32)->i32`.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `apply` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   apply(f: fn(i32) -> i32, x: i32) -> i32
//!     Calls the function/closure `f` exactly once on `x` and returns the
//!     result. It is a thin wrapper: `apply(f, x)` must equal `f(x)` for
//!     every `f` and `x`. It must NOT ignore `x`, must NOT double-apply
//!     (`f(f(x))`), and must NOT swap in some other argument.
//!       - apply(|n| n + 1, 10)  == 11
//!       - apply(|n| n * 3, 7)   == 21
//!       - apply(|n| n,    -4)   == -4   (identity passes x through)
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a simple add-one closure on a positive value
//!   • a multiply closure (e.g. * 3) — the result depends on `x`
//!   • the IDENTITY closure `|n| n` on a value that differs from a typical
//!     fixed constant (this is the behaviour the bug most likely breaks)
//!   • a non-identity case where `f(f(x)) != f(x)` so a double-apply bug shows
//! Always go through the `apply` parameter — never the hidden module — so
//! the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test: takes a closure (as a fn pointer)
/// and an argument, returns the closure applied to the argument.
type Apply = fn(fn(i32) -> i32, i32) -> i32;

/// YOUR TEST SUITE. Assert on `apply`'s behaviour per the contract above.
fn check(apply: Apply) {
    todo!(
        "write assertions using `apply`, e.g.\n\
         assert_eq!(apply(|n| n + 1, 10), 11);\n\
         assert_eq!(apply(|n| n * 3, 7), 21);\n\
         // ...now cover the identity closure and a double-apply trap"
    );
}

fn main() {
    twin::verify("ch13_task01", check, impls::good as Apply, impls::bug as Apply);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(f: fn(i32) -> i32, x: i32) -> i32 {
        f(x)
    }
    pub fn bug(f: fn(i32) -> i32, x: i32) -> i32 {
        // planted bug: applies `f` twice instead of once — f(f(x)).
        f(f(x))
    }
}
