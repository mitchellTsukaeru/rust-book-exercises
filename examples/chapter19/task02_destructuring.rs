//! TASK 02 — Destructuring tuples and structs                [WRITE THE TESTS]
//! Book: "Pattern Syntax" → Destructuring to Break Apart Values
//! Run:  cargo run --example ch19_task02_destructuring
//!
//! Patterns can pull a value APART and match its pieces at the same time.
//!
//! Tuples — match specific positions, bind the rest:
//!
//!     match point {
//!         (0, 0) => "origin",
//!         (x, 0) => "on x-axis",   // y is exactly 0, x is bound
//!         (0, y) => "on y-axis",
//!         (x, y) => "elsewhere",
//!     }
//!
//! Structs — match named fields, with literals or bindings:
//!
//!     match p {
//!         P { x: 0, y: 0 } => ...,
//!         P { x, y: 0 }    => ...,   // y must be 0, x bound to its value
//!         P { x, y }       => ...,
//!     }
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `describe_point` — the correct one and one with a single planted bug.
//! Your tests must PASS on the correct impl and FAIL on the buggy one. A
//! suite that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   describe_point(p: (i32, i32)) -> &'static str
//!     Classifies a 2-D point by destructuring the tuple:
//!       (0, 0)        -> "origin"
//!       (any x, y==0) -> "on x-axis"      // a nonzero x sitting on the x-axis
//!       (x==0, any y) -> "on y-axis"      // a nonzero y sitting on the y-axis
//!       otherwise     -> "elsewhere"
//!     The arms are tried in this order, so (0, 0) is "origin" — NOT an axis.
//!     Negative coordinates count too: (-3, 0) is "on x-axis".
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • the origin (0, 0) -> "origin"
//!   • a point ON THE X-AXIS, e.g. (5, 0) -> "on x-axis"   (and try a
//!     negative x like (-3, 0) — this is the case the bug most likely breaks)
//!   • a point ON THE Y-AXIS, e.g. (0, 9) -> "on y-axis"
//!   • a generic point off both axes, e.g. (3, 4) -> "elsewhere"
//! Always go through the `describe_point` parameter — never the hidden
//! module — so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type Describe = fn((i32, i32)) -> &'static str;

/// YOUR TEST SUITE. Assert on `describe_point`'s behaviour per the contract.
fn check(describe_point: Describe) {
    todo!(
        "write assertions using `describe_point`, e.g.\n\
         assert_eq!(describe_point((0, 0)), \"origin\");\n\
         assert_eq!(describe_point((5, 0)), \"on x-axis\");\n\
         // ...now cover the y-axis, elsewhere, and a negative axis coordinate"
    );
}

fn main() {
    twin::verify(
        "ch19_task02",
        check,
        impls::good as Describe,
        impls::bug as Describe,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(p: (i32, i32)) -> &'static str {
        match p {
            (0, 0) => "origin",
            (_, 0) => "on x-axis",
            (0, _) => "on y-axis",
            _ => "elsewhere",
        }
    }
    pub fn bug(p: (i32, i32)) -> &'static str {
        match p {
            (0, 0) => "origin",
            // planted bug: only treats POSITIVE x as on the x-axis, so a
            // negative x on the axis (e.g. (-3, 0)) falls through to "elsewhere".
            (x, 0) if x > 0 => "on x-axis",
            (0, _) => "on y-axis",
            _ => "elsewhere",
        }
    }
}
