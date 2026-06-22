//! TASK 03 — Functions: statements vs expressions
//! Book: "Functions"
//! Run:  cargo run --example ch03_task03_functions
//!
//! Rust is expression-based. Key distinction:
//!   - a STATEMENT performs an action, returns no value (ends with `;`)
//!   - an EXPRESSION evaluates to a value (NO trailing `;`)
//!
//! A function returns the value of its final EXPRESSION — no `return`
//! keyword needed (and crucially, no semicolon on that last line):
//!
//!     fn five() -> i32 {
//!         5            // expression — this is the return value
//!     }
//!
//!     fn plus_one(x: i32) -> i32 {
//!         x + 1        // no semicolon! adding `;` makes it a statement
//!     }                // and the function would fail to compile
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `five() -> i32`        return 5 as a bare expression (no semicolon).
//!   2. `plus_one(x: i32) -> i32`   return x + 1 as an expression.

fn five() -> i32 {
    todo!("return 5 as the final expression — no semicolon")
}

fn plus_one(x: i32) -> i32 {
    todo!("return x + 1 as an expression")
}

fn main() {
    assert_eq!(five(), 5, "five returns 5");
    assert_eq!(plus_one(5), 6, "5 + 1");
    assert_eq!(plus_one(-1), 0, "-1 + 1");
    assert_eq!(plus_one(five()), 6, "compose: plus_one(five())");
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch03_task04_control_flow_if");
}
