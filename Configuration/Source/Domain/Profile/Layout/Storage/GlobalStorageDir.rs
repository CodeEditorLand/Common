//! # Profile::Layout::Storage::GlobalStorageDir: The app-data-relative global storage directory

/// The app-data-relative global storage directory.
pub const Const: &str = super::super::Resolve::Relative(
	super::super::Entry::GlobalStorageDirectory,
);
