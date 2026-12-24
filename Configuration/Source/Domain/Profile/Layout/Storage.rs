//! # Profile::Layout::Storage: profile and memento storage path fragments

/// The app-data-relative user-data root.
pub mod UserDir;

/// The app-data-relative directory holding all user profiles.
pub mod ProfilesDir;

/// The app-data-relative global storage directory.
pub mod GlobalStorageDir;

/// The app-data-relative global memento storage file.
pub mod GlobalStorageFile;

/// The app-data-relative directory holding per-workspace memento storage.
pub mod WorkspaceStorageDir;

/// The memento storage file name inside a workspace storage directory.
pub mod WorkspaceStorageFile;

/// The default profile identifier.
pub mod DefaultProfileID;

/// The default profile display name.
pub mod DefaultProfileName;
