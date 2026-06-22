//! TASK 04 — Function pointers & returning closures        [WRITE THE TESTS]
//! Book: "Advanced Functions and Closures"
//! Run:  cargo run --example ch20_task04_function_pointers_and_returning_closures
//!
//! You can pass a plain function as a value using the `fn` TYPE (a
//! "function pointer" — note lowercase `fn`, a type, not the keyword):
//!
//!     fn do_twice(f: fn(i32) -> i32, x: i32) -> i32 {
//!         f(x) + f(x)
//!     }
//!     do_twice(|n| n + 1, 5);   // a non-capturing closure coerces to fn too
//!
//! `fn` implements all three closure traits (Fn, FnMut, FnOnce), so APIs
//! usually take a generic closure. But `fn` is handy at FFI boundaries
//! where closures don't exist.
//!
//! RETURNING a closure: a closure has an unnameable, per-closure type, so
//! you can't write it as a bare return type. Return a trait object on the
//! heap instead:
//!
//!     fn adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
//!         Box::new(move |x| x + n)   // `move` captures n by value
//!     }
//!
//! `Box<dyn Fn(...) -> ...>` = "some heap value implementing Fn". The
//! `move` keyword moves `n` into the closure so it outlives `adder`.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `adder` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   adder(n: i32) -> Box<dyn Fn(i32) -> i32>
//!     Returns a boxed closure. The returned closure, given `x`, computes
//!     EXACTLY `x + n` — nothing more, nothing less. The captured `n` is
//!     moved into the closure, so the closure stays usable for repeated
//!     calls and outlives the `adder` call that built it. `n` may be zero,
//!     positive, or negative; the offset is identical on every call.
//!       adder(5)(10) == 15      adder(5)(0)  == 5
//!       adder(-3)(10) == 7      adder(0)(42) == 42
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a positive `n`, checking the EXACT sum (e.g. adder(5)(10) == 15)
//!   • calling the SAME returned closure twice with different args, to show
//!     the captured `n` persists and is applied consistently
//!   • a negative `n` (e.g. adder(-3)(10) == 7)
//!   • the identity edge case adder(0)(x) == x  (this is the behaviour the
//!     bug most likely breaks — a wrong constant offset slips past coarse
//!     "result is bigger than x" checks but not this one)
//! Always go through the `adder` parameter — never the hidden module — so
//! the same tests run against both impls.

use rust_playground::twin;

/// Signature of the factory under test: takes `n`, returns a boxed closure.
type Adder = fn(i32) -> Box<dyn Fn(i32) -> i32>;

/// YOUR TEST SUITE. Assert on `adder`'s behaviour per the contract above.
fn check(adder: Adder) {
    todo!(
        "write assertions using `adder`, e.g.\n\
         let add5 = adder(5);\n\
         assert_eq!(add5(10), 15);\n\
         assert_eq!(add5(0), 5);    // same closure, captured n persists\n\
         // ...now cover a negative n and the adder(0)(x) == x identity"
    );
}

fn main() {
    twin::verify(
        "ch20_task04_function_pointers_and_returning_closures",
        check,
        impls::good as Adder,
        impls::bug as Adder,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(n: i32) -> Box<dyn Fn(i32) -> i32> {
        Box::new(move |x| x + n)
    }
    pub fn bug(n: i32) -> Box<dyn Fn(i32) -> i32> {
        // planted bug: off-by-one constant baked into the returned closure.
        Box::new(move |x| x + n + 1)
    }
}
