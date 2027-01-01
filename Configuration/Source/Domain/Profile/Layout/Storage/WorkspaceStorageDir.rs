//! # Profile::Layout::Storage::WorkspaceStorageDir: The app-data-relative directory holding per-workspace memento storage

/// The app-data-relative directory holding per-workspace memento storage.
pub const Const: &str = super::super::Resolve::Relative(
	super::super::Entry::WorkspaceStorageDirectory,
);
