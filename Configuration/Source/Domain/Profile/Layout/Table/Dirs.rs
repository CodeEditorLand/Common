//! # Profile::Layout::Table::Dirs: The app-data-relative directories created at startup

/// The app-data-relative directories created at startup, in order.
pub const Const:&[&str] = &[
	super::super::Resolve::Relative(super::super::Entry::UserDirectory),

	super::super::Resolve::Relative(
		super::super::Entry::GlobalStorageDirectory,
	),

	super::super::Resolve::Relative(
		super::super::Entry::WorkspaceStorageDirectory,
	),

	super::super::Resolve::Relative(super::super::Entry::ChatImagesDirectory),

	super::super::Resolve::Relative(super::super::Entry::ExtensionsDirectory),

	super::super::Resolve::Relative(
		super::super::Entry::DefaultProfileDirectory,
	),

	super::super::Resolve::Relative(super::super::Entry::SnippetsDirectory),

	super::super::Resolve::Relative(super::super::Entry::PromptsDirectory),

	super::super::Resolve::Relative(super::super::Entry::CacheDirectory),

	super::super::Resolve::Relative(
		super::super::Entry::ConfigurationDefaultsOverridesDirectory,
	),
];
