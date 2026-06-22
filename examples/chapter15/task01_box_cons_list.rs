//! TASK 01 — Box<T>: a recursive type on the heap
//! Book: "Using Box<T> to Point to Data on the Heap"
//! Run:  cargo run --example ch15_task01_box_cons_list
//!
//! A `Box<T>` is the simplest smart pointer: it stores its value on the
//! heap and holds just a pointer on the stack. The classic need is a
//! RECURSIVE type. Try to write a cons list directly:
//!
//!     enum List { Cons(i32, List), Nil }   // ERROR: recursive without indirection
//!
//! The compiler can't size it: a `List` would contain a `List` would
//! contain a `List`... forever. `Box<List>` breaks the cycle — a box is
//! always one pointer wide, a known size:
//!
//!     enum List { Cons(i32, Box<List>), Nil }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define enum `List` with `Cons(i32, Box<List>)` and `Nil`.
//!   2. `sum(list: &List) -> i32`
//!         add every value in the list. Match the two variants:
//!           Cons(value, rest) -> value + sum of the rest
//!           Nil               -> 0
//!         HINT: recurse, passing the boxed tail. Deref the Box with & to
//!         get a &List back out, e.g. sum(rest).

// TODO 1: define enum List with a boxed tail.

fn sum(list: &List) -> i32 {
    todo!("match Cons and Nil; recurse on the boxed rest, Nil is zero")
}

fn main() {
    // the list 1 -> 2 -> 3 -> Nil
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))));
    assert_eq!(sum(&list), 6, "1 + 2 + 3 = 6");
    assert_eq!(sum(&List::Nil), 0, "empty list sums to 0");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch15_task02_deref_mybox");
}
