//! TASK 03 — Iterator adapters: filter & map
//! Book: "Processing a Series of Items with Iterators" +
//!       "Methods that Produce Other Iterators"
//! Run:  cargo run --example ch13_task03_iterator_adapters
//!
//! Iterators are LAZY: adapters like `map` and `filter` build a new iterator
//! but do no work until a consumer (like `collect`) drives them.
//!
//!     v.iter()                  // borrowing iterator of &i32
//!      .filter(|&&x| x % 2 == 0) // keep evens (note the double-&: &&i32)
//!      .map(|&x| x * 2)          // transform each
//!      .collect()                // run it, gather into a Vec
//!
//! `filter` hands the closure a REFERENCE to each item; `iter()` items are
//! already `&i32`, so the closure sees `&&i32` — pattern `|&&x|` peels both.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `evens_doubled(v: &[i32]) -> Vec<i32>`
//!     keep only even numbers, double each, collect into a Vec.
//!     HINT: v.iter().filter(...).map(...).collect()

fn evens_doubled(v: &[i32]) -> Vec<i32> {
    todo!("filter to evens, map to double, then collect")
}

fn main() {
    assert_eq!(evens_doubled(&[1, 2, 3, 4, 5, 6]), vec![4, 8, 12]);
    assert_eq!(evens_doubled(&[1, 3, 5]), Vec::<i32>::new(), "no evens = empty");
    assert_eq!(evens_doubled(&[]), Vec::<i32>::new(), "empty stays empty");
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch13_task04_iterator_consumers");
}
