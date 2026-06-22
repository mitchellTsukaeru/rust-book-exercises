//! TASK 04 — Tuple structs
//! Book: "Using Tuple Structs without Named Fields"
//! Run:  cargo run --example task04_tuple_structs
//!
//! Tuple structs have a name but no field names — just types & order:
//!
//!     struct Color(i32, i32, i32);
//!     let black = Color(0, 0, 0);
//!     let r = black.0;          // access by index
//!
//! `Color(...)` and `Point(...)` are DIFFERENT types even with identical
//! fields — the name gives meaning.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define tuple struct `Rgb` holding three u8 (red, green, blue).
//!   2. Finish `luminance`: average = (r + g + b) / 3, returned as u8.
//!      HINT: sum as u16 to avoid u8 overflow, then divide, then `as u8`.

// TODO 1: define `Rgb` tuple struct here.
// struct Rgb(...);
struct Rgb(u8, u8, u8);

fn luminance(Rgb(r, g, b): Rgb) -> u8 {
    todo!("average r, g, b — sum as u16 to avoid overflow, divide by 3, then `as u8`")
}

fn main() {
    assert_eq!(luminance(Rgb(255, 255, 255)), 255, "white is max bright");
    assert_eq!(luminance(Rgb(0, 0, 0)), 0, "black is dark");
    assert_eq!(luminance(Rgb(30, 60, 90)), 60, "(30+60+90)/3 = 60");
    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch05_task05_unit_struct");
}
