//! TASK 05 — String slices
//! Book: "The Slice Type"
//! Run:  cargo run --example ch04_task05_slices
//!
//! A slice borrows a CONTIGUOUS PART of a collection — no ownership, no
//! copy. A string slice is `&str`:
//!
//!     let s = String::from("hello world");
//!     let hello = &s[0..5];    // "hello"   (start..end, end exclusive)
//!     let world = &s[6..11];   // "world"
//!     let all   = &s[..];      // whole thing
//!
//! Take `&str` as a parameter (not `&String`): it accepts both a String
//! (auto-coerced) and a string literal. More general, zero cost.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `first_word(s: &str) -> &str`  (the book's signature example)
//!     return the first word — everything up to the first space, or the
//!     whole string if there's no space.
//!     HINT: walk s.as_bytes() with .iter().enumerate(); when you hit a
//!     b' ' at index i, return &s[..i]. If no space found, return &s[..].

fn first_word(s: &str) -> &str {
    todo!("return the slice up to the first space, else the whole string")
}

fn main() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word("solo"), "solo", "no space = whole string");
    assert_eq!(first_word(""), "", "empty stays empty");
    assert_eq!(first_word("lead trail more"), "lead", "stops at first space");
    println!("✓ ALL CHECKS PASSED — task05 done. Next: cargo run --example ch04_task06_array_slice");
}
