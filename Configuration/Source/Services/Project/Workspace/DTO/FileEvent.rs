//! # Workspace::DTO::FileEvent: workspace file-event payload DTOs

/// The files a create event applies to.
pub mod FileCreateEvent;

/// The files a delete event applies to.
pub mod FileDeleteEvent;

/// One old/new URI pair of a rename event.
pub mod FileRenamePair;

/// The files a rename event applies to.
pub mod FileRenameEvent;
