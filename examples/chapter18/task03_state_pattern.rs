//! TASK 03 — The State pattern with trait objects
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
//! new one back. That `take()` dance is provided for you below — your job
//! is to fill in the three states.
//!
//! Visibility rule: only a Published post shows its content.
//!   Draft.content() = false, PendingReview.content() = false,
//!   Published.content() = true.
//! Transition rules:
//!   Draft:         request_review -> PendingReview ; approve -> stays Draft
//!   PendingReview: request_review -> stays PendingReview ; approve -> Published
//!   Published:     request_review -> stays Published ; approve -> stays Published
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   Implement the three `impl State for ...` blocks per the rules above.
//!   For "stays X" transitions, just return `self` (it is already a
//!   `Box<Self>`, which coerces to `Box<dyn State>`).

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn content(&self) -> bool;
}

struct Draft;
struct PendingReview;
struct Published;

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        todo!("Draft moves forward: return a boxed PendingReview")
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        todo!("approving a Draft does nothing: return self")
    }
    fn content(&self) -> bool {
        todo!("a Draft is not visible: return false")
    }
}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        todo!("already under review: return self")
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        todo!("approval publishes it: return a boxed Published")
    }
    fn content(&self) -> bool {
        todo!("pending content is not visible yet: return false")
    }
}

impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        todo!("a published post stays published: return self")
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        todo!("a published post stays published: return self")
    }
    fn content(&self) -> bool {
        todo!("published content IS visible: return true")
    }
}

// ---- Provided for you: Post forwards to its current state. ----
pub struct Post {
    state: Option<Box<dyn State>>,
}

impl Post {
    pub fn new() -> Post {
        Post { state: Some(Box::new(Draft {})) }
    }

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

fn main() {
    let mut post = Post::new();
    assert!(!post.content_visible(), "new post is a Draft — hidden");

    // approving a draft directly does nothing
    post.approve();
    assert!(!post.content_visible(), "approve on Draft is a no-op — still hidden");

    post.request_review();
    assert!(!post.content_visible(), "PendingReview is still hidden");

    // a second review request while pending changes nothing
    post.request_review();
    assert!(!post.content_visible(), "still pending, still hidden");

    post.approve();
    assert!(post.content_visible(), "approved — now Published and visible");

    // published stays published through further calls
    post.request_review();
    post.approve();
    assert!(post.content_visible(), "Published is sticky — stays visible");

    println!("✓ ALL CHECKS PASSED — task03 done. Chapter 18 complete! 🦀");
}
