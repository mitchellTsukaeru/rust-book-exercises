//! TASK 02 — Generic structs
//! Book: "Generic Data Types — In Struct Definitions / In Method Definitions"
//! Run:  cargo run --example ch10_task02_generic_struct
//!
//! Structs can be generic too. One type parameter shared by both fields:
//!
//!     struct Point<T> { x: T, y: T }
//!     let int_point = Point { x: 1, y: 2 };       // T = i32
//!     let flo_point = Point { x: 1.0, y: 4.0 };   // T = f64
//!
//! Methods on a generic struct declare the parameter after `impl`:
//!
//!     impl<T: Copy> Point<T> {
//!         fn x(&self) -> T { self.x }   // Copy lets us return by value
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define `struct Point<T>` with fields `x: T` and `y: T`.
//!   2. In `impl<T: Copy> Point<T>`, finish `x(&self) -> T` returning the
//!      x field by value.

// TODO 1: define the generic struct Point<T> here.

// TODO 2: complete this impl block.
// impl<T: Copy> Point<T> {
//     fn x(&self) -> T {
//         todo!("return the x field")
//     }
// }

fn main() {
    let int_point = Point { x: 5, y: 10 };
    assert_eq!(int_point.x(), 5, "T = i32");

    let float_point = Point { x: 1.5, y: 2.5 };
    assert_eq!(float_point.x(), 1.5, "same struct, T = f64");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch10_task03_trait_define");
}
