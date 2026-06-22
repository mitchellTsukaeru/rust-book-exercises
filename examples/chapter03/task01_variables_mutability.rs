//! TASK 01 — Variables, mutability, shadowing, constants
//! Book: "Variables and Mutability" + "Shadowing"
//! Run:  cargo run --example ch03_task01_variables_mutability
//!
//! Bindings are IMMUTABLE by default. Opt into mutation with `mut`:
//!
//!     let x = 5;          // can't reassign x
//!     let mut y = 5;      // y can change
//!     y = 6;
//!
//! CONSTANTS are always immutable, need a type, and use SCREAMING_CASE.
//! They can be declared in any scope, including global:
//!
//!     const MAX_POINTS: u32 = 100_000;
//!
//! SHADOWING re-declares a name with `let`. Unlike `mut`, it can change
//! the TYPE — you're making a brand-new binding that reuses the name:
//!
//!     let spaces = "   ";        // &str
//!     let spaces = spaces.len(); // usize — same name, new type
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `shadow_to_len(s: &str) -> usize`
//!        Bind `s`'s character... no — bind the LENGTH of `s` to a new
//!        variable that shadows `s` (same name, type now usize), then
//!        return it. HINT: `let s = s.len();` then return `s`.

const _EXAMPLE_CONST: u32 = 42; // constants need an explicit type

fn shadow_to_len(s: &str) -> usize {
    todo!("shadow s with let s = s.len(); then return s")
}

fn main() {
    assert_eq!(shadow_to_len("hello"), 5, "len of hello");
    assert_eq!(shadow_to_len(""), 0, "empty string has length 0");
    assert_eq!(shadow_to_len("rust!"), 5, "len of rust!");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch03_task02_data_types");
}
