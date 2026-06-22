//! TASK 04 — Building strings
//! Book: "Storing UTF-8 Encoded Text with Strings"
//! Run:  cargo run --example ch08_task04_string_basics
//!
//! `String` is a growable, owned, heap UTF-8 string. `&str` is a borrowed
//! view into one (a string slice). Ways to build:
//!
//!     let mut s = String::new();
//!     s.push_str("foo");      // append a &str
//!     s.push('!');            // append a single char
//!     let s2 = format!("{a}-{b}");   // build without consuming a/b
//!
//! NOTE: `+` for strings is awkward (`a + &b`, and it MOVES `a`). Prefer
//! `format!` — it borrows, takes any number of pieces, and reads clearly.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `greet(name: &str) -> String`
//!         return "Hello, NAME!"   e.g. greet("Ana") -> "Hello, Ana!"
//!         Use format!.
//!   2. `repeat_word(word: &str, n: usize) -> String`
//!         glue `word` to itself `n` times. e.g. ("ab", 3) -> "ababab"
//!         Use String::new + push_str in a loop (don't use str::repeat —
//!         practice the manual build).

fn greet(name: &str) -> String {
    todo!("format! a greeting")
}

fn repeat_word(word: &str, n: usize) -> String {
    todo!("String::new(), push_str n times")
}

fn main() {
    assert_eq!(greet("Ana"), "Hello, Ana!");
    assert_eq!(repeat_word("ab", 3), "ababab");
    assert_eq!(repeat_word("x", 0), "", "zero reps = empty string");
    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch08_task05_string_utf8");
}
