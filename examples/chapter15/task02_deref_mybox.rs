//! TASK 02 — Deref: make your own type behave like a pointer
//! Book: "Treating Smart Pointers Like Regular References with Deref"
//! Run:  cargo run --example ch15_task02_deref_mybox
//!
//! The `*` operator is powered by the `Deref` trait. Implement it and your
//! own wrapper type can be dereferenced like a real reference. The book
//! builds a stripped-down Box called `MyBox`:
//!
//!     use std::ops::Deref;
//!     struct MyBox<T>(T);
//!     impl<T> Deref for MyBox<T> {
//!         type Target = T;
//!         fn deref(&self) -> &T { &self.0 }   // return a ref to the inner value
//!     }
//!
//! Now `*MyBox::new(5)` evaluates to `5`. Bonus: DEREF COERCION means a
//! `&MyBox<String>` is automatically usable where `&str` is expected —
//! the compiler chains deref calls for you, so functions taking `&T`
//! accept `&MyBox<T>` with no fuss.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define `struct MyBox<T>(T)` and an associated `new` constructor.
//!   2. Implement `Deref for MyBox<T>` so `*mybox` yields the inner value.
//!   3. `greet(name: &str) -> String` returning a greeting (already half
//!      done below). It must accept `&MyBox<String>` via deref coercion.

use std::ops::Deref;

// TODO 1: define MyBox<T> and its `new` constructor.

// TODO 2: impl Deref for MyBox<T> (Target = T, deref returns &self.0).

fn greet(name: &str) -> String {
    todo!("return a greeting string that includes name, e.g. Hello plus name")
}

fn main() {
    let boxed = MyBox::new(5);
    assert_eq!(*boxed, 5, "deref the MyBox to read the inner value");

    let name = MyBox::new(String::from("Ferris"));
    // deref coercion: &MyBox<String> -> &String -> &str, all automatic
    assert_eq!(greet(&name), "Hello, Ferris!", "deref coercion feeds &MyBox<String> to a &str param");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch15_task03_rc_shared");
}
