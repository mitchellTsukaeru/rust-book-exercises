//! TASK 02 — minigrep: case-INsensitive line search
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
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `search_ci<'a>(query: &str, contents: &'a str) -> Vec<&'a str>`
//!     return lines containing `query` ignoring case. Push original lines.

fn search_ci<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    todo!("lowercase query and each line, compare with contains, push the original line")
}

fn main() {
    let contents = "\
Rust:
Trust me.
Programming.
RUSTACEAN";

    assert_eq!(
        search_ci("rust", contents),
        vec!["Rust:", "Trust me.", "RUSTACEAN"],
        "case-insensitive: matches Rust, Trust, RUST regardless of case"
    );
    assert_eq!(search_ci("PROGRAM", contents), vec!["Programming."]);
    assert_eq!(search_ci("zzz", contents), Vec::<&str>::new(), "no match = empty");

    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch12_task03_config");
}
