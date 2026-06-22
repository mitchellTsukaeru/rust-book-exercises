//! TASK 01 — Literals, OR patterns, and ranges          [WRITE THE TESTS]
//! Book: "Pattern Syntax" → Matching Literals / Multiple Patterns / Ranges
//! Run:  cargo run --example ch19_task01_literals_ranges_or
//!
//! A `match` arm can be more than a single value:
//!
//!     match n {
//!         0           => "zero",       // a literal
//!         1 | 2 | 3   => "small",      // OR pattern: any of these
//!         4..=9       => "mid",        // inclusive range 4 through 9
//!         _           => "other",      // catch-all
//!     }
//!
//! Arms are tried top to bottom — the FIRST match wins. So order matters:
//! put the specific arms before the general ones.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `categorize` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   categorize(n: i32) -> &'static str
//!     Classifies an integer with ORDERED match arms (first match wins):
//!       - literal:       0              -> "zero"
//!       - OR pattern:    2 | 3 | 5 | 7  -> "small prime"
//!       - inclusive rng: 1..=9          -> "digit"
//!       - catch-all:     _              -> "other"
//!     ORDER MATTERS: the prime arm comes BEFORE the 1..=9 range arm, so
//!     3 is "small prime" (not "digit"), while 4 (in range, not prime) is
//!     "digit". Negatives and values ≥ 10 fall through to "other".
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • the literal arm:               categorize(0)  == "zero"
//!   • a prime inside the range:      categorize(3)  == "small prime"
//!     (this is the ORDER-sensitive case the bug most likely breaks)
//!   • a non-prime digit in 1..=9:    categorize(4)  == "digit"
//!   • a value that falls through:    categorize(42) == "other"  (and a negative)
//! Always go through the `categorize` parameter — never the hidden module —
//! so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type Categorize = fn(i32) -> &'static str;

/// YOUR TEST SUITE. Assert on `categorize`'s behaviour per the contract above.
fn check(categorize: Categorize) {
    todo!(
        "write assertions using `categorize`, e.g.\n\
         assert_eq!(categorize(0), \"zero\");\n\
         assert_eq!(categorize(3), \"small prime\");\n\
         // ...now cover a non-prime digit, and values that fall through to \"other\""
    );
}

fn main() {
    twin::verify(
        "ch19_task01",
        check,
        impls::good as Categorize,
        impls::bug as Categorize,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(n: i32) -> &'static str {
        match n {
            0 => "zero",
            2 | 3 | 5 | 7 => "small prime",
            1..=9 => "digit",
            _ => "other",
        }
    }
    pub fn bug(n: i32) -> &'static str {
        // planted bug: range arm precedes the prime arm, so primes in 1..=9
        // (3, 5, 7) are wrongly classified as "digit".
        match n {
            0 => "zero",
            1..=9 => "digit",
            2 | 3 | 5 | 7 => "small prime",
            _ => "other",
        }
    }
}
