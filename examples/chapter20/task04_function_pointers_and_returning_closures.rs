//! TASK 04 — Function pointers & returning closures
//! Book: "Advanced Functions and Closures"
//! Run:  cargo run --example ch20_task04_function_pointers_and_returning_closures
//!
//! You can pass a plain function as a value using the `fn` TYPE (a
//! "function pointer" — note lowercase `fn`, a type, not the keyword):
//!
//!     fn do_twice(f: fn(i32) -> i32, x: i32) -> i32 {
//!         f(x) + f(x)
//!     }
//!     do_twice(|n| n + 1, 5);   // a non-capturing closure coerces to fn too
//!
//! `fn` implements all three closure traits (Fn, FnMut, FnOnce), so APIs
//! usually take a generic closure. But `fn` is handy at FFI boundaries
//! where closures don't exist.
//!
//! RETURNING a closure: a closure has an unnameable, per-closure type, so
//! you can't write it as a bare return type. Return a trait object on the
//! heap instead:
//!
//!     fn adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
//!         Box::new(move |x| x + n)   // `move` captures n by value
//!     }
//!
//! `Box<dyn Fn(...) -> ...>` = "some heap value implementing Fn". The
//! `move` keyword moves `n` into the closure so it outlives `adder`.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `do_twice(f: fn(i32) -> i32, x: i32) -> i32`
//!         call `f` on `x` twice and return the sum of the two results.
//!   2. `adder(n: i32) -> Box<dyn Fn(i32) -> i32>`
//!         return a boxed closure that adds `n` to its argument.
//!         HINT: Box::new with a `move` closure that captures n.

fn add_one(n: i32) -> i32 {
    n + 1
}

fn do_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    todo!("call f on x twice and add the two results")
}

fn adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
    todo!("Box::new a move closure that adds n to its argument")
}

fn main() {
    // pass a named function as a fn pointer
    assert_eq!(do_twice(add_one, 5), 12, "(5+1) + (5+1) = 12");
    // a non-capturing closure coerces to the same fn type
    assert_eq!(do_twice(|n| n * 2, 3), 12, "(3*2) + (3*2) = 12");

    let add5 = adder(5);
    assert_eq!(add5(10), 15, "returned closure adds 5");
    assert_eq!(add5(0), 5, "still usable, captured n persists");

    let add_neg = adder(-3);
    assert_eq!(add_neg(10), 7);
    println!("✓ ALL CHECKS PASSED — task04 done. Chapter 20 complete! 🦀");
}
