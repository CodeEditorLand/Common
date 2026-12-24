//! # Comments::DTO::Thread: comment thread, state and change-event DTOs

/// Whether a comment is being edited or previewed.
#[path = "Thread/CommentMode.rs"]
pub mod CommentMode;

/// Whether a comment thread is resolved.
#[path = "Thread/CommentThreadState.rs"]
pub mod CommentThreadState;

/// Whether a comment thread is collapsed.
#[path = "Thread/CommentThreadCollapsibleState.rs"]
pub mod CommentThreadCollapsibleState;

/// Whether a comment thread applies to the current or an outdated document
/// state.
#[path = "Thread/CommentThreadApplicability.rs"]
pub mod CommentThreadApplicability;

/// One comment thread.
#[path = "Thread/CommentThread.rs"]
pub mod CommentThread;

/// The fields an update may change on a comment thread.
#[path = "Thread/CommentThreadUpdate.rs"]
pub mod CommentThreadUpdate;

/// The threads added, removed and changed by one comment-thread event.
#[path = "Thread/CommentThreadChangeEvent.rs"]
pub mod CommentThreadChangeEvent;
