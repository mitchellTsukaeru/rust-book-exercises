//! TASK 03 — minigrep: parsing args into a Config            [WRITE THE TESTS]
//! Book: "Refactoring to Improve Modularity and Error Handling"
//! Run:  cargo run --example ch12_task03_config
//!
//! Real programs validate their inputs and report errors instead of
//! crashing. The book groups the parsed args into a `Config` struct and
//! has the builder return `Result<Config, String>`: `Ok(config)` on
//! success, `Err(message)` when something is wrong.
//!
//!     #[derive(Debug, PartialEq)]   // <- needed so the tests can compare it
//!     struct Config { query: String, path: String, ignore_case: bool }
//!
//!     fn build_config(args: &[String]) -> Result<Config, String> {
//!         if args.len() < 3 {
//!             return Err(String::from("not enough arguments"));
//!         }
//!         let query = args[1].clone();   // args[0] is the program name
//!         let path = args[2].clone();
//!         Ok(Config { query, path, ignore_case: false })
//!     }
//!
//! Why `.clone()`? `Config` OWNS its `String`s, but we only borrow `args`.
//! Cloning gives the struct its own owned copies. (The book later shows an
//! iterator-based version that avoids the clones — that's chapter 13.)
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `build_config` — the correct one and one with a single planted bug.
//! Your tests must PASS on the correct impl and FAIL on the buggy one. A
//! suite that passes on both tests nothing and is rejected; so is an empty
//! one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   build_config(args: &[String]) -> Result<Config, String>
//!     where Config { query: String, path: String, ignore_case: bool }.
//!     args[0] is the program name (ignored).
//!       - fewer than 3 args  → Err(String::from("not enough arguments"))
//!       - otherwise          → Ok(Config { query: args[1].clone(),
//!                                           path:  args[2].clone(),
//!                                           ignore_case: false })
//!     `query` comes from args[1], `path` from args[2] — order matters.
//!     Extra args beyond the third are ignored. `ignore_case` defaults to
//!     `false`.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • 3 valid args → Ok with the right query, path, and ignore_case=false
//!   • DISTINCT query vs path so a swap is caught (the bug most likely here)
//!   • fewer than 3 args → Err("not enough arguments")
//!   • the boundary: exactly 2 args is still an Err; exactly 3 is Ok
//! Always go through the `build_config` parameter — never the hidden module
//! — so the same tests run against both impls.

use rust_playground::twin;

/// Shared struct both impls produce. Derives let the tests compare it.
#[derive(Debug, PartialEq)]
pub struct Config {
    pub query: String,
    pub path: String,
    pub ignore_case: bool,
}

/// Signature of the function under test.
type Build = fn(&[String]) -> Result<Config, String>;

/// YOUR TEST SUITE. Assert on `build_config`'s behaviour per the contract.
fn check(build_config: Build) {
    todo!(
        "write assertions using `build_config`, e.g.\n\
         let args = vec![\"minigrep\".to_string(), \"needle\".into(), \"hay.txt\".into()];\n\
         let cfg = build_config(&args).expect(\"3 args should build a Config\");\n\
         assert_eq!(cfg.query, \"needle\");\n\
         assert_eq!(cfg.path, \"hay.txt\");\n\
         // ...now cover the too-few-args Err and the query/path order"
    );
}

fn main() {
    twin::verify(
        "ch12_task03_config",
        check,
        impls::good as Build,
        impls::bug as Build,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use super::Config;

    pub fn good(args: &[String]) -> Result<Config, String> {
        if args.len() < 3 {
            return Err(String::from("not enough arguments"));
        }
        let query = args[1].clone();
        let path = args[2].clone();
        Ok(Config {
            query,
            path,
            ignore_case: false,
        })
    }

    pub fn bug(args: &[String]) -> Result<Config, String> {
        if args.len() < 3 {
            return Err(String::from("not enough arguments"));
        }
        // planted bug: query and path are swapped (args[2]/args[1]).
        let query = args[2].clone();
        let path = args[1].clone();
        Ok(Config {
            query,
            path,
            ignore_case: false,
        })
    }
}
