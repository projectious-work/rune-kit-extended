//! A mailbox (`mailbox@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "mailbox", feature = "stories"))]

#[path = "mailbox/draft.rs"]
mod draft;
#[path = "mailbox/host.rs"]
mod host;
#[path = "mailbox/letter.rs"]
mod letter;
#[path = "mailbox/list.rs"]
mod list;
#[path = "support/window.rs"]
mod window;
