//! TASK 03 — A vector of mixed types, via an enum
//! Book: "Using an Enum to Store Multiple Types"
//! Run:  cargo run --example ch08_task03_vec_enum
//!
//! A `Vec<T>` holds ONE type. To store "different" things in one vector,
//! wrap them in an enum — the enum is the single type; its variants carry
//! the different payloads (the book's spreadsheet-cell example):
//!
//!     enum Cell { Int(i64), Float(f64), Text(String) }
//!     let row = vec![Cell::Int(3), Cell::Text(String::from("hi"))];
//!
//! Then `match` per element to handle each kind.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define enum `Cell` with Int(i64), Float(f64), Text(String).
//!   2. `render(cells: &[Cell]) -> Vec<String>`
//!         turn each cell into a String:
//!           Int(n)   -> the number          e.g. Int(3)     -> "3"
//!           Float(f) -> the number          e.g. Float(1.5) -> "1.5"
//!           Text(s)  -> the text itself     e.g. Text("hi") -> "hi"
//!         HINT: match inside a .iter().map(...), use format! or .clone().

// TODO 1: define enum Cell.

fn render(cells: &[Cell]) -> Vec<String> {
    todo!("map each cell to a String by matching its variant")
}

fn main() {
    let row = vec![
        Cell::Int(3),
        Cell::Float(1.5),
        Cell::Text(String::from("hi")),
    ];
    assert_eq!(render(&row), vec!["3", "1.5", "hi"]);
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch08_task04_string_basics");
}
