//! TASK 03 — References & borrowing (read-only)
//! Book: "References and Borrowing"
//! Run:  cargo run --example ch04_task03_borrow
//!
//! Instead of moving a value into a function, lend it a REFERENCE with `&`.
//! The function BORROWS — it can read but doesn't own, so nothing is
//! dropped when the reference goes out of scope and the caller keeps the
//! value:
//!
//!     fn len(s: &String) -> usize { s.len() }
//!     let s = String::from("hi");
//!     let n = len(&s);     // lend it
//!     // s still valid here
//!
//! A `&T` is read-only — you can't mutate through it (that's next task).
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `char_len(s: &String) -> usize`   — return the number of chars
//!         WITHOUT taking ownership. HINT: s.chars().count()
//!   2. `first_char(s: &str) -> Option<char>`
//!         return the first character, or None if empty. Borrow only.
//!         HINT: s.chars().next()

fn char_len(s: &String) -> usize {
    todo!("count chars through the borrow")
}

fn first_char(s: &str) -> Option<char> {
    todo!("s.chars().next()")
}

fn main() {
    let s = String::from("hello");
    assert_eq!(char_len(&s), 5);
    assert_eq!(s, "hello", "borrow didn't consume s");

    assert_eq!(first_char("rust"), Some('r'));
    assert_eq!(first_char(""), None, "empty has no first char");
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch04_task04_mut_borrow");
}
