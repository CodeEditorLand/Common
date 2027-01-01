//! # Profile::Layout::Storage::UserDir: The app-data-relative user-data root

/// The app-data-relative user-data root.
pub const Const: &str =
	super::super::Resolve::Relative(super::super::Entry::UserDirectory);
