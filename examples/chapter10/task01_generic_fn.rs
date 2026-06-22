//! TASK 01 — Generic functions
//! Book: "Generic Data Types — In Function Definitions"
//! Run:  cargo run --example ch10_task01_generic_fn
//!
//! A generic function works for many types using a type parameter `<T>`:
//!
//!     fn first<T>(list: &[T]) -> &T { &list[0] }
//!
//! To DO things with a `T` (compare, copy), you must constrain it with
//! trait bounds. To use `>` you need `PartialOrd`; to read a value out by
//! value (not reference) you need `Copy`:
//!
//!     fn biggest<T: PartialOrd + Copy>(list: &[T]) -> T { ... }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `largest<T: PartialOrd + Copy>(list: &[T]) -> T`
//!     return the biggest element. Assume the slice is non-empty.
//!     HINT: start with the first element, loop the rest, swap when bigger.

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    todo!("track the biggest seen so far while scanning the slice")
}

fn main() {
    assert_eq!(largest(&[3, 7, 2, 9, 4]), 9, "works on i32");
    assert_eq!(largest(&[100]), 100, "single element is the largest");
    assert_eq!(largest(&['a', 'z', 'm']), 'z', "same code works on char");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch10_task02_generic_struct");
}
