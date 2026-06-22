//! CHAPTER 11 — TASK 03: Tests that return Result<(), E>
//! Run:  cargo test --test chapter11_task03_result_tests
//!
//! A `#[test]` function can return `Result<(), E>` instead of returning
//! nothing. The test PASSES on `Ok(())` and FAILS on `Err(...)`. This lets
//! you use the `?` operator inside tests, so a failing step short-circuits
//! into a test failure instead of needing `.unwrap()` everywhere:
//!
//!     #[test]
//!     fn parses() -> Result<(), String> {
//!         let n = parse_pos("42")?;   // `?` bubbles Err out as test failure
//!         assert_eq!(n, 42);
//!         Ok(())
//!     }
//!
//! Note: to assert that something SHOULD fail, don't use `?` (that would
//! abort the test). Instead check the value, e.g. `assert!(x.is_err())`.
//!
//! YOUR JOB: implement `parse_pos` so it returns Ok(number) for a string
//! holding a positive (> 0) integer, and Err(message) otherwise (parse
//! failure OR a value of zero).

fn parse_pos(s: &str) -> Result<u32, String> {
    todo!("parse s as u32; return Err for invalid input or zero, Ok(n) for positive n")
}

#[test]
fn parses_a_positive_number() -> Result<(), String> {
    let n = parse_pos("42")?;
    assert_eq!(n, 42);
    let m = parse_pos("1")?;
    assert_eq!(m, 1);
    Ok(())
}

#[test]
fn rejects_zero_and_garbage() {
    assert!(parse_pos("0").is_err());
    assert!(parse_pos("abc").is_err());
    assert!(parse_pos("").is_err());
}
