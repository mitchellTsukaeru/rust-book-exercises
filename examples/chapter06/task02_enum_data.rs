//! TASK 02 — Variants that hold data
//! Book: "Defining an Enum" (the Message example)
//! Run:  cargo run --example ch06_task02_enum_data
//!
//! Each variant can carry its OWN data, in different shapes:
//!
//!     enum Message {
//!         Quit,                        // no data (unit-like)
//!         Move { x: i32, y: i32 },     // named fields (struct-like)
//!         Write(String),               // one value  (tuple-like)
//!         ChangeColor(i32, i32, i32),  // three values
//!     }
//!
//! This replaces four separate structs with one type. You pull the data
//! back out by matching, binding names to the inner values:
//!
//!     match msg {
//!         Message::Move { x, y } => /* use x, y */,
//!         Message::Write(text)   => /* use text */,
//!         ...
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define the `Message` enum exactly as shown above.
//!   2. Finish `describe`: match each variant, return:
//!        Quit                  -> "quit"
//!        Move { x, y }         -> "move to {x},{y}"        e.g. "move to 1,2"
//!        Write(s)              -> "write: {s}"             e.g. "write: hi"
//!        ChangeColor(r, g, b)  -> "color {r},{g},{b}"      e.g. "color 0,0,0"

// TODO 1: define the Message enum.

fn describe(msg: Message) -> String {
    todo!("match every variant, build the right String (use format!)")
}

fn main() {
    assert_eq!(describe(Message::Quit), "quit");
    assert_eq!(describe(Message::Move { x: 1, y: 2 }), "move to 1,2");
    assert_eq!(describe(Message::Write(String::from("hi"))), "write: hi");
    assert_eq!(describe(Message::ChangeColor(0, 0, 0)), "color 0,0,0");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch06_task03_option");
}
