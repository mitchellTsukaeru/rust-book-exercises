//! TASK 01 — Move semantics
//! Book: "What Is Ownership?" → "Variables and Data Interacting with Move"
//! Run:  cargo run --example ch04_task01_move
//!
//! Every value has ONE owner. When the owner goes out of scope, the value
//! is dropped (freed). Assigning or passing a heap value MOVES ownership —
//! the old binding becomes invalid:
//!
//!     let s1 = String::from("hi");
//!     let s2 = s1;          // ownership MOVES to s2
//!     // println!("{s1}");  // ERROR: s1 no longer valid
//!
//! Passing a value to a function moves it too — unless the function gives
//! it back by returning it.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `take_and_give_back(s: String) -> String`
//!         this function OWNS `s` (it was moved in). Return it unchanged so
//!         the caller can keep using the value. (Just return `s`.)
//!   2. `append_bang(s: String) -> String`
//!         take ownership, push '!', return the now-owned modified string.
//!         HINT: make the parameter `mut s: String`, then `s.push('!')`.

fn take_and_give_back(s: String) -> String {
    todo!("return ownership of s to the caller")
}

fn append_bang(s: String) -> String {
    todo!("push '!' onto s and return it (param must be `mut`)")
}

fn main() {
    let s = String::from("hello");
    let s = take_and_give_back(s); // moved in, moved back out
    assert_eq!(s, "hello", "value survives the round trip");

    let s = append_bang(String::from("hi"));
    assert_eq!(s, "hi!");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch04_task02_clone_copy");
}
