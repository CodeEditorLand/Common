//! # Comments::DTO: comment data transfer objects
//!
//! ## Contract
//!
//! - `Thread::CommentMode::ThreadCommentMode`,
//!   `Thread::CommentThreadState::ThreadCommentThreadState`,
//!   `Thread::CommentThreadCollapsibleState::ThreadCommentThreadCollapsibleState`
//!   and `Thread::CommentThreadApplicability::ThreadCommentThreadApplicability`:
//!   fixed discriminant enums mirroring VS Code's comment enums.
//! - `Content::CommentAuthorInformation::ContentCommentAuthorInformation`,
//!   `Content::Comment::ContentComment`,
//!   `Thread::CommentThread::ThreadCommentThread` and
//!   `Thread::CommentThreadUpdate::ThreadCommentThreadUpdate`: serializable
//!   shapes for the `comments` namespace, fields serialised `camelCase`.
//! - `Thread::CommentThreadChangeEvent::ThreadCommentThreadChangeEvent`: the
//!   added, removed and changed threads of one
//!   `comments.onDidChangeCommentThreads` notification.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate comment body markdown or thread ranges: those stay
//!   opaque `Value`s or plain strings.
//! - Does not model events; they cross the Sky event channel.

/// comment thread, state and change-event DTOs
#[path = "DTO/Thread.rs"]
pub mod Thread;

/// comment content and author DTOs
#[path = "DTO/Content.rs"]
pub mod Content;
