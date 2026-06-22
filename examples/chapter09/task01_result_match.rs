//! TASK 01 — Result and matching on it
//! Book: "Recoverable Errors with Result"
//! Run:  cargo run --example ch09_task01_result_match
//!
//! Operations that can fail return `Result<T, E>` instead of crashing:
//!
//!     enum Result<T, E> {
//!         Ok(T),     // success, carries the value
//!         Err(E),    // failure, carries the error
//!     }
//!
//! You handle both arms with `match`, just like Option:
//!
//!     match safe_div(10, 2) {
//!         Ok(v)  => println!("got {v}"),
//!         Err(e) => println!("failed: {e}"),
//!     }
//!
//! Returning Err is NOT a crash — the caller decides what to do. Reserve
//! panic!/unwrap for truly unrecoverable bugs.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `safe_div(a: i32, b: i32) -> Result<i32, String>`
//!     - if b == 0, return Err with the message "divide by zero"
//!     - otherwise return Ok(a / b)

fn safe_div(a: i32, b: i32) -> Result<i32, String> {
    todo!("return Err for b == 0, else Ok of the quotient")
}

fn main() {
    assert_eq!(safe_div(10, 2), Ok(5));
    assert_eq!(safe_div(7, 0), Err(String::from("divide by zero")));
    assert_eq!(safe_div(-9, 3), Ok(-3));
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch09_task02_question_mark");
}
