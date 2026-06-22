//! CHAPTER 11 — TASK 02: Testing for panics with #[should_panic]
//! Run:  cargo test --test chapter11_task02_should_panic
//!
//! Sometimes the correct behavior IS to panic on bad input. To assert
//! that a function panics, add `#[should_panic]` to the test: it now
//! PASSES only if the body panics, and FAILS if it returns normally.
//!
//! Bare `#[should_panic]` accepts any panic, which is loose. Tighten it
//! with `expected`: the test passes only if the panic message CONTAINS
//! that substring:
//!
//!     #[test]
//!     #[should_panic(expected = "must be between 0 and 100")]
//!     fn rejects_big_values() { new_percent(200); }
//!
//! YOUR JOB: implement `new_percent` so it panics with a message
//! containing the substring "must be between 0 and 100" when `v` exceeds
//! 100, and otherwise returns `v` unchanged.

fn new_percent(v: u8) -> u8 {
    todo!("panic with a message containing the expected text when v > 100, else return v")
}

#[test]
fn accepts_values_in_range() {
    assert_eq!(new_percent(0), 0);
    assert_eq!(new_percent(50), 50);
    assert_eq!(new_percent(100), 100);
}

#[test]
#[should_panic(expected = "must be between 0 and 100")]
fn rejects_values_above_100() {
    new_percent(200);
}
