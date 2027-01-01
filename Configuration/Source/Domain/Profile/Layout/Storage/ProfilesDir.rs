//! # Profile::Layout::Storage::ProfilesDir: The app-data-relative directory holding all user profiles

/// The app-data-relative directory holding all user profiles.
pub const Const: &str =
	super::super::Resolve::Relative(super::super::Entry::ProfilesDirectory);
