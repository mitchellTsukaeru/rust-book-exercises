//! TASK 01 — minigrep: case-sensitive line search
//! Book: "An I/O Project: Building a Command Line Program"
//! Run:  cargo run --example ch12_task01_search
//!
//! NOTE ON THIS CHAPTER: the book's minigrep also reads files, args, and
//! env vars (stdin/file/env side effects). Those don't fit auto-checked
//! single-file examples, so here we drill ONLY the pure, testable core:
//! the searching logic and config parsing. That's the part with the real
//! Rust meat (lifetimes, iterators, Result) anyway.
//!
//! THE SEARCH FUNCTION returns every line of `contents` that contains
//! `query`. The lifetime `'a` ties the returned slices to `contents` —
//! the results borrow FROM contents, so they can't outlive it:
//!
//!     fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
//!         let mut results = Vec::new();
//!         for line in contents.lines() {
//!             if line.contains(query) {
//!                 results.push(line);
//!             }
//!         }
//!         results
//!     }
//!
//! `contents.lines()` yields each line as a `&str` (no trailing newline).
//! `line.contains(query)` is a plain substring check (case-sensitive).
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `search<'a>(query: &str, contents: &'a str) -> Vec<&'a str>`
//!     return the lines of `contents` that contain `query`, in order.
//!     Case-sensitive: "Rust" must NOT match "rust".

fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    todo!("loop contents.lines(), keep the ones where line.contains(query)")
}

fn main() {
    let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

    assert_eq!(search("safe", contents), vec!["safe, fast, productive."]);
    assert_eq!(
        search("Rust", contents),
        vec!["Rust:"],
        "case-sensitive: only the capital-R line, not 'Trust'... wait — 'Trust' contains 'rust' not 'Rust'"
    );
    assert_eq!(search("rust", contents), vec!["Trust me."], "lowercase matches 'Trust'");
    assert_eq!(search("zzz", contents), Vec::<&str>::new(), "no match = empty");

    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch12_task02_search_ci");
}
