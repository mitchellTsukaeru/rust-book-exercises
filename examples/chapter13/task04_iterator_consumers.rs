//! TASK 04 — Consuming adapters: sum & fold
//! Book: "Methods that Consume the Iterator"
//! Run:  cargo run --example ch13_task04_iterator_consumers
//!
//! Consumers drive an iterator to completion and produce a single value.
//!
//!     let total: i32 = v.iter().sum();          // built-in reducer
//!     let total = v.iter().fold(0, |acc, &x| acc + x);  // general reducer
//!
//! `fold(init, |acc, item| ...)` threads an accumulator through every item:
//! start at `init`, apply the closure to each, return the final acc. `sum`,
//! `product`, `count`, `max` are all specializations of this idea.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `sum_sq(v: &[i32]) -> i32`
//!         sum of squares. HINT: v.iter().map(|&x| x * x).sum()
//!   2. `product(v: &[i32]) -> i32`
//!         multiply all elements (empty slice -> 1). HINT: fold starting at 1,
//!         multiplying acc by each element.

fn sum_sq(v: &[i32]) -> i32 {
    todo!("map each element to its square, then sum")
}

fn product(v: &[i32]) -> i32 {
    todo!("fold from 1, multiplying the accumulator by each element")
}

fn main() {
    assert_eq!(sum_sq(&[1, 2, 3]), 14, "1 + 4 + 9");
    assert_eq!(sum_sq(&[]), 0, "empty sums to 0");

    assert_eq!(product(&[1, 2, 3, 4]), 24);
    assert_eq!(product(&[]), 1, "empty product is the identity, 1");
    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch13_task05_custom_iterator");
}
