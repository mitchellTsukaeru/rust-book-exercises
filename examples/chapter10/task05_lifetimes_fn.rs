//! TASK 05 — Lifetimes in functions
//! Book: "Validating References with Lifetimes — Generic Lifetimes in Functions"
//! Run:  cargo run --example ch10_task05_lifetimes_fn
//!
//! When a function returns a reference borrowed from its inputs, Rust needs
//! to know which input it came from, so it can guarantee the result never
//! outlives the data. You spell this with a lifetime parameter `'a`:
//!
//!     fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
//!         if a.len() > b.len() { a } else { b }
//!     }
//!
//! Read `'a` as: the returned reference lives at least as long as BOTH
//! inputs. Lifetimes are checked at compile time and produce no runtime
//! cost — they only describe relationships that already exist.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `longest<'a>(a: &'a str, b: &'a str) -> &'a str`
//!     return whichever string slice is longer (by byte length). On a tie,
//!     returning either is fine; the tests use unequal lengths.

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!("compare lengths, return the longer slice")
}

fn main() {
    assert_eq!(longest("hello", "hi"), "hello");
    assert_eq!(longest("a", "abcd"), "abcd");

    let first = String::from("long string is long");
    let result;
    {
        let second = String::from("xyz");
        result = longest(first.as_str(), second.as_str());
        assert_eq!(result, "long string is long", "longer of the two");
    }
    println!("✓ ALL CHECKS PASSED — task05 done. Next: cargo run --example ch10_task06_lifetime_struct");
}
