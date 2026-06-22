//! TASK 02 — Scalar & compound types: arrays and tuples
//! Book: "Data Types"
//! Run:  cargo run --example ch03_task02_data_types
//!
//! SCALARS: integers (i32, u64, ...), floats (f64), bool, char.
//!
//! ARRAYS are fixed-length, single-type, on the stack:
//!
//!     let a = [1, 2, 3, 4, 5];   // type [i32; 5]
//!     let first = a[0];
//!
//! TUPLES group a fixed number of (possibly different) types. Pull values
//! out by destructuring or by index:
//!
//!     let t = (500, 6.4, 'x');
//!     let (a, b, c) = t;   // destructure
//!     let first = t.0;     // index
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `sum_array(a: [i32; 5]) -> i32`
//!        add all five elements. HINT: a.iter().sum() or index a[0]+a[1]+...
//!   2. `swap(t: (i32, i32)) -> (i32, i32)`
//!        return the pair with its two elements swapped.
//!        HINT: destructure `let (x, y) = t;` then return the flipped tuple.

fn sum_array(a: [i32; 5]) -> i32 {
    todo!("sum all five elements of the array")
}

fn swap(t: (i32, i32)) -> (i32, i32) {
    todo!("destructure the tuple and return it with elements swapped")
}

fn main() {
    assert_eq!(sum_array([1, 2, 3, 4, 5]), 15, "1+2+3+4+5");
    assert_eq!(sum_array([0, 0, 0, 0, 0]), 0, "all zeros");
    assert_eq!(sum_array([10, -2, 0, 5, -3]), 10, "mixed signs");

    assert_eq!(swap((1, 2)), (2, 1), "swap flips the pair");
    assert_eq!(swap((7, 7)), (7, 7), "equal elements unchanged");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch03_task03_functions");
}
