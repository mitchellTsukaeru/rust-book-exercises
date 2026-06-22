//! TASK 02 — minigrep: case-INsensitive line search          [WRITE THE TESTS]
//! Book: "Writing a Failing Test ... Case-Insensitive search"
//! Run:  cargo run --example ch12_task02_search_ci
//!
//! Same idea as task01, but the match ignores case. The trick: lowercase
//! BOTH sides before comparing. `query` is a `&str`, so `to_lowercase()`
//! gives you an owned `String`; compare with `line.to_lowercase()`:
//!
//!     fn search_ci<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
//!         let query = query.to_lowercase();        // shadow with a String
//!         let mut results = Vec::new();
//!         for line in contents.lines() {
//!             if line.to_lowercase().contains(&query) {   // &String -> &str
//!                 results.push(line);              // push the ORIGINAL line
//!             }
//!         }
//!         results
//!     }
//!
//! Note: you compare lowercased copies, but PUSH the original `line` so the
//! caller sees the real text with its original casing.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `search_ci` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   search_ci(query: &str, contents: &str) -> Vec<&str>
//!     Returns every line of `contents` that contains `query`, in original
//!     order, with matching done CASE-INSENSITIVELY: both `query` and each
//!     line are lowercased before the substring check.
//!       - "rust" matches "Rust:", "Trust me.", and "RUSTACEAN"
//!       - "PROGRAM" matches "Programming."
//!     Lines come from `contents.lines()` and are PUSHED IN THEIR ORIGINAL
//!     CASING (not lowercased). A query that matches nothing → empty Vec.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a query whose case DIFFERS from the matched lines (e.g. lowercase
//!     query matching mixed/upper-case lines) — this is the behaviour the
//!     bug most likely breaks
//!   • verify the returned lines keep their ORIGINAL casing (not lowercased)
//!   • a query that matches nothing (empty Vec)
//!   • order preserved when several lines match
//! Always go through the `search_ci` parameter — never the hidden module —
//! so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type Search = for<'a> fn(&str, &'a str) -> Vec<&'a str>;

/// YOUR TEST SUITE. Assert on `search_ci`'s behaviour per the contract above.
fn check(search_ci: Search) {
    todo!(
        "write assertions using `search_ci`, e.g.\n\
         let c = \"Rust:\\nTrust me.\\nProgramming.\\nRUSTACEAN\";\n\
         assert_eq!(search_ci(\"rust\", c), vec![\"Rust:\", \"Trust me.\", \"RUSTACEAN\"]);\n\
         assert_eq!(search_ci(\"zzz\", c), Vec::<&str>::new());\n\
         // ...confirm original casing is preserved and order is kept"
    );
}

fn main() {
    twin::verify("ch12_task02", check, impls::good as Search, impls::bug as Search);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
        let query = query.to_lowercase();
        contents
            .lines()
            .filter(|l| l.to_lowercase().contains(&query))
            .collect()
    }
    pub fn bug<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
        // planted bug: lowercases only the QUERY, not the line — so it
        // behaves case-SENSITIVELY against the line's real casing.
        let query = query.to_lowercase();
        contents.lines().filter(|l| l.contains(&query)).collect()
    }
}
