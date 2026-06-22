//! TASK 06 — Lifetimes in structs
//! Book: "Lifetime Annotations in Struct Definitions"
//! Run:  cargo run --example ch10_task06_lifetime_struct
//!
//! A struct that HOLDS a reference must declare a lifetime, promising it
//! won't outlive the data it borrows:
//!
//!     struct Excerpt<'a> {
//!         part: &'a str,
//!     }
//!
//! Methods on it carry the lifetime after `impl`. Thanks to lifetime
//! elision you usually don't repeat `'a` in the method's return type:
//!
//!     impl<'a> Excerpt<'a> {
//!         fn part(&self) -> &str { self.part }
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define `struct Excerpt<'a>` with one field `part: &'a str`.
//!   2. In `impl<'a> Excerpt<'a>`, finish `part(&self) -> &str` returning
//!      the stored slice.

// TODO 1: define struct Excerpt<'a> with field part: &'a str.

// TODO 2: complete this impl block.
// impl<'a> Excerpt<'a> {
//     fn part(&self) -> &str {
//         todo!("return the stored part slice")
//     }
// }

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("no '.' found");
    let excerpt = Excerpt { part: first_sentence };
    assert_eq!(excerpt.part(), "Call me Ishmael", "borrowed slice round-trips");
    println!("✓ ALL CHECKS PASSED — task06 done. Chapter 10 complete! 🦀");
}
