//! TASK 03 — Match guards and `@` bindings                  [WRITE THE TESTS]
//! Book: "Pattern Syntax" → Extra Conditionals with Match Guards / @ Bindings
//! Run:  cargo run --example ch19_task03_guards_and_at
//!
//! A MATCH GUARD is an extra `if` condition on an arm. The arm fires only
//! when the pattern matches AND the guard is true:
//!
//!     match n {
//!         x if x < 0 => "negative",   // pattern binds x, guard tests it
//!         0          => "zero",
//!         _          => "positive",
//!     }
//!
//! An `@` BINDING captures a value WHILE also testing it against a pattern
//! — you get to keep the matched value and constrain it at once:
//!
//!     match id {
//!         n @ 1..=5 => format!("low id {n}"),  // matches 1..=5, binds it as n
//!         _         => String::from("other"),
//!     }
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `classify` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   classify(n: i32) -> String
//!     - guard arm:  n if n < 0    -> "negative"
//!     - @ binding:  id @ 1..=5    -> "low id N"   (e.g. 3 -> "low id 3")
//!     - literal:    0             -> "zero"
//!     - catch-all:  _             -> "big"        (any n >= 6)
//!     The range 1..=5 is INCLUSIVE on both ends: 1 and 5 are "low id",
//!     6 is "big". The "low id N" string embeds the actual value N.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a negative number       -> "negative"
//!   • 0                        -> "zero"
//!   • a value inside 1..=5     -> "low id N" with the right N
//!   • the upper boundary 5     -> "low id 5"  (the bug most likely breaks
//!                                 this inclusive edge)
//!   • a value past the range   -> "big"
//! Always go through the `classify` parameter — never the hidden module —
//! so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type Classify = fn(i32) -> String;

/// YOUR TEST SUITE. Assert on `classify`'s behaviour per the contract above.
fn check(classify: Classify) {
    todo!(
        "write assertions using `classify`, e.g.\n\
         assert_eq!(classify(-3), \"negative\");\n\
         assert_eq!(classify(0), \"zero\");\n\
         assert_eq!(classify(3), \"low id 3\");\n\
         // ...now cover the inclusive boundary (5) and a value past it"
    );
}

fn main() {
    twin::verify("ch19_task03", check, impls::good as Classify, impls::bug as Classify);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(n: i32) -> String {
        match n {
            x if x < 0 => String::from("negative"),
            0 => String::from("zero"),
            id @ 1..=5 => format!("low id {id}"),
            _ => String::from("big"),
        }
    }
    pub fn bug(n: i32) -> String {
        match n {
            x if x < 0 => String::from("negative"),
            0 => String::from("zero"),
            // planted bug: half-open range, so 5 is "big" not "low id 5"
            id @ 1..5 => format!("low id {id}"),
            _ => String::from("big"),
        }
    }
}
