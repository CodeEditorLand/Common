//! # Comments::DTO::Thread: comment thread, state and change-event DTOs

/// Whether a comment is being edited or previewed.
pub mod CommentMode;

/// Whether a comment thread is resolved.
pub mod CommentThreadState;

/// Whether a comment thread is collapsed.
pub mod CommentThreadCollapsibleState;

/// Whether a comment thread applies to the current or an outdated document
/// state.
pub mod CommentThreadApplicability;

/// One comment thread.
pub mod CommentThread;

/// The fields an update may change on a comment thread.
pub mod CommentThreadUpdate;

/// The threads added, removed and changed by one comment-thread event.
pub mod CommentThreadChangeEvent;
