//! TASK 01 — minigrep: case-sensitive line search          [WRITE THE TESTS]
//! Book: "An I/O Project: Building a Command Line Program" (+ ch11 Testing)
//! Run:  cargo run --example ch12_task01_search
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `search` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   search(query: &str, contents: &str) -> Vec<&str>
//!     Returns every line of `contents` that CONTAINS `query`, in original
//!     order. Matching is a plain substring check and CASE-SENSITIVE:
//!       - "Rust" matches "Rust:" but NOT "trust"
//!       - "rust" matches "trust" but NOT "Rust:"
//!     Lines come from `contents.lines()` (no trailing newline). A query
//!     that matches nothing → empty Vec.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a query that matches exactly one line
//!   • a query that matches nothing (empty Vec)
//!   • CASE SENSITIVITY  (this is the behaviour the bug most likely breaks)
//!   • order preserved when several lines match
//! Always go through the `search` parameter — never the hidden module — so
//! the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type Search = for<'a> fn(&str, &'a str) -> Vec<&'a str>;

/// YOUR TEST SUITE. Assert on `search`'s behaviour per the contract above.
fn check(search: Search) {
    todo!(
        "write assertions using `search`, e.g.\n\
         let c = \"Rust:\\nsafe code\\ntrust issues\";\n\
         assert_eq!(search(\"safe\", c), vec![\"safe code\"]);\n\
         assert_eq!(search(\"zzz\", c), Vec::<&str>::new());\n\
         // ...now cover case sensitivity and ordering"
    );
}

fn main() {
    twin::verify("ch12_task01", check, impls::good as Search, impls::bug as Search);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
        contents.lines().filter(|l| l.contains(query)).collect()
    }
    pub fn bug<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
        // planted bug: matches case-INSENSITIVELY
        let q = query.to_lowercase();
        contents
            .lines()
            .filter(|l| l.to_lowercase().contains(&q))
            .collect()
    }
}
