//! # Workspace::DTO::FileEvent: workspace file-event payload DTOs

/// The files a create event applies to.
#[path = "FileEvent/FileCreateEvent.rs"]
pub mod FileCreateEvent;

/// The files a delete event applies to.
#[path = "FileEvent/FileDeleteEvent.rs"]
pub mod FileDeleteEvent;

/// One old/new URI pair of a rename event.
#[path = "FileEvent/FileRenamePair.rs"]
pub mod FileRenamePair;

/// The files a rename event applies to.
#[path = "FileEvent/FileRenameEvent.rs"]
pub mod FileRenameEvent;
