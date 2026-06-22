//! TASK 03 — Struct update syntax
//! Book: "Creating Instances from Other Instances with Struct Update Syntax"
//! Run:  cargo run --example task03_update
//!
//! Build a new instance from an old one, changing only some fields:
//!
//!     let user2 = User {
//!         email: String::from("new@x.com"),
//!         ..user1            // every OTHER field comes from user1
//!     };
//!
//! OWNERSHIP GOTCHA: `..user1` MOVES non-Copy fields (like String) out of
//! user1. After that you can't use user1 as a whole. Copy fields (i32,
//! bool, u32) are copied, not moved.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   Finish `promote`: return a Config like `base` but with the new
//!   `level`. Use `..base`.

#[derive(Debug, PartialEq)]
struct Config {
    name: String,
    level: u32,
    verbose: bool,
}

fn promote(base: Config, level: u32) -> Config {
    todo!("return a Config like `base` but with the new level — use `..base`")
}

fn main() {
    let base = Config { name: String::from("dev"), level: 1, verbose: true };
    let got = promote(base, 5);
    assert_eq!(
        got,
        Config { name: String::from("dev"), level: 5, verbose: true },
        "only level should change; name & verbose copied from base"
    );
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch05_task04_tuple_structs");
}
