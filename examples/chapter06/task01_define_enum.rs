//! TASK 01 — Defining an enum + first `match`
//! Book: "Defining an Enum" + "The match Control Flow Construct"
//! Run:  cargo run --example ch06_task01_define_enum
//!
//! An `enum` is a type that is ONE OF several variants:
//!
//!     enum Direction { North, East, South, West }
//!     let d = Direction::North;        // :: to pick a variant
//!
//! To act on an enum you `match` it. `match` is exhaustive — you MUST
//! cover every variant or it won't compile (this is a feature: add a
//! variant later and the compiler shows you every place to update):
//!
//!     match d {
//!         Direction::North => 0,
//!         Direction::East  => 90,
//!         Direction::South => 180,
//!         Direction::West  => 270,
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define enum `Direction` with North, East, South, West.
//!      Derive Debug + PartialEq so the tests can compare it.
//!   2. Finish `turn_right`: rotate one step clockwise
//!      (North->East->South->West->North) using `match`.

// TODO 1: derive Debug + PartialEq, define Direction.
// #[derive(Debug, PartialEq)]
// enum Direction { ... }

fn turn_right(d: Direction) -> Direction {
    todo!("match each variant, return the next one clockwise")
}

fn main() {
    assert_eq!(turn_right(Direction::North), Direction::East);
    assert_eq!(turn_right(Direction::East), Direction::South);
    assert_eq!(turn_right(Direction::South), Direction::West);
    assert_eq!(turn_right(Direction::West), Direction::North, "wraps around");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch06_task02_enum_data");
}
