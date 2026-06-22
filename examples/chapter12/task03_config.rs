//! TASK 03 — minigrep: parsing args into a Config (returning Result)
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
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define `struct Config { query: String, path: String, ignore_case: bool }`.
//!      Derive `Debug` and `PartialEq` so the tests can compare it.
//!   2. `build_config(args: &[String]) -> Result<Config, String>`
//!        - args[0] is the program name; you need args[1] and args[2].
//!        - if fewer than 3 args: Err with the text "not enough arguments".
//!        - otherwise Ok with query=args[1], path=args[2], ignore_case=false.

// TODO 1: define the Config struct.

fn build_config(args: &[String]) -> Result<Config, String> {
    todo!("guard len < 3 with an Err, else clone args[1]/args[2] into an Ok Config")
}

fn main() {
    let args = vec![
        String::from("minigrep"),
        String::from("needle"),
        String::from("haystack.txt"),
    ];
    let config = build_config(&args).expect("3 args should build a Config");
    assert_eq!(config.query, "needle");
    assert_eq!(config.path, "haystack.txt");
    assert_eq!(config.ignore_case, false, "defaults to case-sensitive");

    let too_few = vec![String::from("minigrep"), String::from("only-query")];
    assert_eq!(
        build_config(&too_few),
        Err(String::from("not enough arguments")),
        "missing path -> Err"
    );

    println!("✓ ALL CHECKS PASSED — task03 done. Chapter 12 complete! 🦀");
}
