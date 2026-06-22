//! TASK 05 — Strings are UTF-8 (bytes ≠ chars)
//! Book: "Indexing into Strings" + "Methods for Iterating over Strings"
//! Run:  cargo run --example ch08_task05_string_utf8
//!
//! You CANNOT index a string by integer: `s[0]` does not compile. Why?
//! A `String` is UTF-8 bytes, and one character may be several bytes. So
//! "the byte at index 0" is not "the first character".
//!
//!     "café".len()           // 5  — BYTES ('é' is 2 bytes)
//!     "café".chars().count() // 4  — CHARACTERS
//!
//! Walk a string deliberately, by the unit you mean:
//!     for c in s.chars() { ... }   // Unicode scalar values
//!     for b in s.bytes() { ... }   // raw u8 bytes
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `char_count(s: &str) -> usize`  — number of CHARS (s.chars().count()).
//!   2. `byte_count(s: &str) -> usize`  — number of BYTES (s.len()).
//!   3. `reverse(s: &str) -> String`    — reverse by chars.
//!         HINT: s.chars().rev().collect()

fn char_count(s: &str) -> usize {
    todo!("count chars()")
}

fn byte_count(s: &str) -> usize {
    todo!("len() is the byte count")
}

fn reverse(s: &str) -> String {
    todo!("chars().rev().collect()")
}

fn main() {
    assert_eq!(char_count("café"), 4, "4 visible characters");
    assert_eq!(byte_count("café"), 5, "5 bytes — é takes 2");
    assert_eq!(char_count("abc"), byte_count("abc"), "ASCII: chars == bytes");
    assert_eq!(reverse("café"), "éfac");
    assert_eq!(reverse("abc"), "cba");
    println!("✓ ALL CHECKS PASSED — task05 done. Next: cargo run --example ch08_task06_hashmap_basics");
}
