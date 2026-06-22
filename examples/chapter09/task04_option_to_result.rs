//! TASK 04 — Turning an Option into a Result
//! Book: "Recoverable Errors with Result" (Option <-> Result bridges)
//! Run:  cargo run --example ch09_task04_option_to_result
//!
//! Sometimes you have an `Option` (maybe-absent) but the caller wants a
//! `Result` (with a reason for absence). `ok_or` bridges them:
//!
//!     let opt: Option<char> = s.chars().next();
//!     let res: Result<char, String> = opt.ok_or(String::from("empty"));
//!     // Some(c) -> Ok(c) ;  None -> Err("empty")
//!
//! Use `ok_or` when you want to attach an error value, or `ok_or_else`
//! when building that error is expensive (it runs only on None).
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `first_char(s: &str) -> Result<char, String>`
//!     return the first character as Ok; if the string is empty, return
//!     Err with the message "empty string".
//!     HINT: s.chars().next().ok_or(...)

fn first_char(s: &str) -> Result<char, String> {
    todo!("get the first char as an Option, then ok_or an error message")
}

fn main() {
    assert_eq!(first_char("rust"), Ok('r'));
    assert_eq!(first_char(""), Err(String::from("empty string")));
    assert_eq!(first_char("é"), Ok('é'), "works on multibyte chars too");
    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch09_task05_custom_error");
}
