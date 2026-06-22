//! TASK 01 — Unsafe Rust & raw pointers
//! Book: "Unsafe Rust"
//! Run:  cargo run --example ch20_task01_unsafe_raw_pointers
//!
//! `unsafe` unlocks five superpowers the borrow checker won't verify:
//!   1. dereference a raw pointer
//!   2. call an unsafe fn/method
//!   3. access/modify a mutable static
//!   4. implement an unsafe trait
//!   5. access fields of a union
//! `unsafe` does NOT turn off the borrow checker — it just lets you do
//! these five things. YOU promise they're sound; the compiler trusts you.
//!
//! Raw pointers come in two flavors:
//!
//!     let x = 5;
//!     let p: *const i32 = &x;     // raw const pointer (creating is safe)
//!     let val = unsafe { *p };    // DEREFERENCING needs an unsafe block
//!
//! The `unsafe { ... }` block is the contract boundary: everything inside
//! is your responsibility. Keep blocks small so the audit surface is tiny.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `read_via_raw(x: i32) -> i32`
//!     - make a `*const i32` raw pointer to `x`
//!     - dereference it inside an `unsafe` block and return the value
//!     (the pointer is valid because `x` lives for the whole function)

fn read_via_raw(x: i32) -> i32 {
    todo!("create a const raw pointer to x, then deref it inside an unsafe block")
}

fn main() {
    assert_eq!(read_via_raw(42), 42, "reading through a valid raw pointer round-trips");
    assert_eq!(read_via_raw(-7), -7);
    assert_eq!(read_via_raw(0), 0);
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch20_task02_operator_overload");
}
