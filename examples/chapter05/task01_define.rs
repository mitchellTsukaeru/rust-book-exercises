//! TASK 01 — Defining & instantiating a struct
//! Book: "Defining and Instantiating Structs"
//! Run:  cargo run --example task01_define
//!
//! A `struct` groups named fields into one type:
//!
//!     struct User {
//!         active: bool,
//!         username: String,
//!         sign_in_count: u64,
//!     }
//!
//! Build one with `User { field: value, ... }`. Read a field with dot
//! syntax: `user.username`. To CHANGE a field the WHOLE instance must be
//! `mut` — Rust has no per-field mutability.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define `User` with fields: active: bool, username: String,
//!      email: String, sign_in_count: u64.
//!   2. Finish `build_user`: return a User, sign_in_count = 1, active = true.
//!   3. Finish `deactivate`: set active = false, return the user.

// TODO 1: define the struct here.
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}

fn deactivate(mut user: User) -> User {
    user.active = false;
    user
}

fn main() {
    let u = build_user(String::from("a@b.com"), String::from("ferris"));
    assert_eq!(u.username, "ferris", "username should round-trip");
    assert_eq!(u.email, "a@b.com", "email should round-trip");
    assert_eq!(u.sign_in_count, 1, "sign_in_count must start at 1");
    assert!(u.active, "new user should be active");

    let u = deactivate(u);
    assert!(!u.active, "deactivate must flip active to false");

    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch05_task02_shorthand");
}
