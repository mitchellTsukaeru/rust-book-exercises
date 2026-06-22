//! TASK 02 — Iterating over a vector
//! Book: "Iterating over the Values in a Vector"
//! Run:  cargo run --example ch08_task02_vec_iterate
//!
//! Read-only walk — borrow each element with `&`:
//!
//!     for x in &v { println!("{x}"); }
//!
//! Mutating walk — borrow mutably, then DEREFERENCE with `*` to change it:
//!
//!     for x in &mut v { *x += 10; }   // `x` is &mut i32; `*x` is the i32
//!
//! Transform into a NEW vector with iterator adapters:
//!
//!     let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `double_all(v: &mut Vec<i32>)`
//!         multiply every element in place. Loop `&mut v`, use `*x`.
//!   2. `squares(v: &[i32]) -> Vec<i32>`
//!         return a NEW vec of each value squared. Use .iter().map().collect().

fn double_all(v: &mut Vec<i32>) {
    todo!("loop over &mut v and multiply each element in place via *x")
}

fn squares(v: &[i32]) -> Vec<i32> {
    todo!("v.iter().map(...).collect()")
}

fn main() {
    let mut v = vec![1, 2, 3];
    double_all(&mut v);
    assert_eq!(v, vec![2, 4, 6], "every element doubled in place");

    assert_eq!(squares(&[1, 2, 3, 4]), vec![1, 4, 9, 16]);
    assert_eq!(squares(&[]), Vec::<i32>::new(), "empty stays empty");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch08_task03_vec_enum");
}
