//! TASK 04 — Mutable references
//! Book: "Mutable References"
//! Run:  cargo run --example ch04_task04_mut_borrow
//!
//! `&mut T` lends a value you CAN change:
//!
//!     fn grow(s: &mut String) { s.push_str("!!"); }
//!     let mut s = String::from("hi");
//!     grow(&mut s);          // s is now "hi!!"
//!
//! THE BORROW RULES (the heart of the chapter):
//!   - any number of `&T` (shared, read-only) at once, OR
//!   - exactly one `&mut T` (exclusive) — and no `&T` while it lives.
//! This is enforced at COMPILE time and prevents data races.
//! Note the value itself must be `mut` for you to take a `&mut` to it.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `push_exclaim(s: &mut String)`  — append "!" in place (no return).
//!   2. `clear_and_set(s: &mut String, new: &str)`
//!         empty `s`, then set it to `new`. HINT: s.clear(); s.push_str(new);

fn push_exclaim(s: &mut String) {
    todo!("s.push('!')")
}

fn clear_and_set(s: &mut String, new: &str) {
    todo!("clear s, then push_str the new contents")
}

fn main() {
    let mut s = String::from("hi");
    push_exclaim(&mut s);
    assert_eq!(s, "hi!", "mutated through the &mut reference");

    clear_and_set(&mut s, "fresh");
    assert_eq!(s, "fresh");
    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch04_task05_slices");
}
