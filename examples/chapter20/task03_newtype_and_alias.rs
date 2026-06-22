//! TASK 03 — The newtype pattern & type aliases
//! Book: "Using the Newtype Pattern..." + "Creating Type Synonyms with Type Aliases"
//! Run:  cargo run --example ch20_task03_newtype_and_alias
//!
//! NEWTYPE = a tuple struct with one field, wrapping an existing type to
//! give it a distinct identity and its own methods:
//!
//!     struct Meters(f64);
//!     impl Meters {
//!         fn to_cm(&self) -> f64 { self.0 * 100.0 }
//!     }
//!
//! Why bother? Type safety (a `Meters` can't be mixed up with a bare f64
//! or a `Feet`), and you can add methods/traits to it. Zero runtime cost.
//!
//! TYPE ALIAS = a second NAME for an existing type (NOT a new type):
//!
//!     type Pair = (i32, i32);     // Pair and (i32,i32) are interchangeable
//!
//! Aliases just shorten long types (e.g. `Box<dyn Fn() ...>`); they give
//! no extra type safety. Newtype gives safety; alias gives brevity.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define newtype `struct Meters(f64)` and `impl` a method
//!      `to_cm(&self) -> f64` returning the value times 100.
//!   2. Define a type alias `Pair` for `(i32, i32)`.
//!   3. `sum_pair(p: Pair) -> i32` returning the two components added.

// TODO 1: define Meters newtype + impl to_cm.

// TODO 2: define the Pair type alias for (i32, i32).

fn sum_pair(p: Pair) -> i32 {
    todo!("add the two tuple components and return the result")
}

fn main() {
    assert_eq!(Meters(3.0).to_cm(), 300.0, "3 meters = 300 cm");
    assert_eq!(Meters(0.5).to_cm(), 50.0);

    assert_eq!(sum_pair((4, 6)), 10, "alias accepts a plain (i32, i32)");
    assert_eq!(sum_pair((-1, 1)), 0);
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch20_task04_function_pointers_and_returning_closures");
}
