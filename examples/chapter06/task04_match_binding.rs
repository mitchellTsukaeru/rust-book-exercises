//! TASK 04 — Matches that bind inner values
//! Book: "Patterns That Bind to Values"
//! Run:  cargo run --example ch06_task04_match_binding
//!
//! When a variant carries data, a match arm can BIND a name to that data
//! and use it. The book's example: a quarter that also records its state.
//!
//!     enum Coin {
//!         Penny,
//!         Nickel,
//!         Dime,
//!         Quarter(UsState),     // carries which state
//!     }
//!
//!     match coin {
//!         Coin::Quarter(state) => /* `state` is the UsState inside */,
//!         ...
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `value_in_cents(coin: Coin) -> u8`
//!         Penny 1, Nickel 5, Dime 10, Quarter(_) 25.
//!         (use `Quarter(_)` — you don't need the state for the value.)
//!   2. `quarter_state(coin: Coin) -> Option<UsState>`
//!         Quarter(state) -> Some(state);  any other coin -> None.
//!         (this is WHY you bind: to pull the inner value back out.)

#[derive(Debug, PartialEq)]
enum UsState {
    Alabama,
    Alaska,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    todo!("match the four variants; Quarter(_) ignores the state")
}

fn quarter_state(coin: Coin) -> Option<UsState> {
    todo!("Quarter(state) -> Some(state); everything else -> None")
}

fn main() {
    assert_eq!(value_in_cents(Coin::Penny), 1);
    assert_eq!(value_in_cents(Coin::Nickel), 5);
    assert_eq!(value_in_cents(Coin::Dime), 10);
    assert_eq!(value_in_cents(Coin::Quarter(UsState::Alaska)), 25);

    assert_eq!(quarter_state(Coin::Quarter(UsState::Alabama)), Some(UsState::Alabama));
    assert_eq!(quarter_state(Coin::Dime), None, "non-quarter has no state");

    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch06_task05_catch_all");
}
