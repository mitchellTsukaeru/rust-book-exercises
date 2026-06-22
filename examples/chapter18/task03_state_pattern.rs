//! TASK 03 — The State pattern with trait objects        [WRITE THE TESTS]
//! Book: "Implementing an Object-Oriented Design Pattern"
//! Run:  cargo run --example ch18_task03_state_pattern
//!
//! The State pattern puts each "mode" of an object into its own type. The
//! object holds a `Box<dyn State>` and forwards behavior to it; switching
//! state means swapping the box for a different one. The states encode the
//! rules — `Post` itself stays dumb.
//!
//! A blog post moves: Draft -> PendingReview -> Published.
//! Transitions CONSUME the current state and return the next one. That is
//! why the methods take `self: Box<Self>` (by value, boxed) and return
//! `Box<dyn State>`:
//!
//!     fn request_review(self: Box<Self>) -> Box<dyn State> {
//!         Box::new(PendingReview {})   // Draft becomes PendingReview
//!     }
//!
//! `Post` keeps its state in an `Option<Box<dyn State>>` so it can `.take()`
//! the old state out (leaving `None` briefly), transform it, and put the
//! new one back.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of the post factory — the correct one and one with a single planted bug.
//! Your tests must PASS on the correct impl and FAIL on the buggy one. A
//! suite that passes on both tests nothing and is rejected; so is an empty
//! one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   make_post() -> Post
//!     Returns a fresh blog post in the Draft state. A `Post` exposes:
//!       post.request_review()  — advance the review workflow
//!       post.approve()         — approve the current state
//!       post.content_visible() -> bool — is the content shown?
//!
//!   Visibility rule: ONLY a Published post shows its content.
//!       Draft.content_visible() = false
//!       PendingReview.content_visible() = false
//!       Published.content_visible() = true
//!   Transition rules:
//!       Draft:         request_review -> PendingReview ; approve -> stays Draft
//!       PendingReview: request_review -> stays PendingReview ; approve -> Published
//!       Published:     request_review -> stays Published ; approve -> stays Published
//!
//!   The key invariant: a post can ONLY become visible after request_review
//!   THEN approve. Approving a Draft directly is a no-op — it must NOT skip
//!   review and publish.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a brand-new post is hidden (Draft)
//!   • approve on a Draft is a NO-OP — still hidden (this is the behaviour
//!     the bug most likely breaks: review must not be skippable)
//!   • after request_review the post is still hidden (PendingReview)
//!   • after request_review then approve the post IS visible (Published),
//!     and stays visible through further request_review/approve calls
//! Always build the post via the `make_post` parameter — never the hidden
//! module — so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the factory under test: builds a fresh Draft post.
type Make = fn() -> Post;

/// YOUR TEST SUITE. Assert on the post's behaviour per the contract above.
fn check(make_post: Make) {
    todo!(
        "write assertions using `make_post`, e.g.\n\
         let mut p = make_post();\n\
         assert!(!p.content_visible());           // fresh Draft is hidden\n\
         p.approve();\n\
         assert!(!p.content_visible());           // approve on Draft is a no-op\n\
         // ...now drive request_review + approve and check it becomes visible"
    );
}

fn main() {
    twin::verify("ch18_task03", check, impls::good as Make, impls::bug as Make);
}

// ---- Provided for you: Post forwards to its current state. ----
pub struct Post {
    state: Option<Box<dyn State>>,
}

impl Post {
    pub fn request_review(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review());
        }
    }

    pub fn approve(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve());
        }
    }

    pub fn content_visible(&self) -> bool {
        self.state.as_ref().unwrap().content()
    }
}

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn content(&self) -> bool;
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use super::{Post, State};

    struct Draft;
    struct PendingReview;
    struct Published;

    impl State for Draft {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            Box::new(PendingReview {})
        }
        fn approve(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn content(&self) -> bool {
            false
        }
    }

    impl State for PendingReview {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn approve(self: Box<Self>) -> Box<dyn State> {
            Box::new(Published {})
        }
        fn content(&self) -> bool {
            false
        }
    }

    impl State for Published {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn approve(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn content(&self) -> bool {
            true
        }
    }

    pub fn good() -> Post {
        Post { state: Some(Box::new(Draft {})) }
    }

    // planted bug: approving a Draft skips review and publishes it directly,
    // so a post can become visible without ever going through PendingReview.
    struct BuggyDraft;

    impl State for BuggyDraft {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            Box::new(PendingReview {})
        }
        fn approve(self: Box<Self>) -> Box<dyn State> {
            Box::new(Published {})
        }
        fn content(&self) -> bool {
            false
        }
    }

    pub fn bug() -> Post {
        Post { state: Some(Box::new(BuggyDraft {})) }
    }
}
