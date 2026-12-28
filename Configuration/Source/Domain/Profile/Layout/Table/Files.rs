//! # Profile::Layout::Table::Files: The app-data-relative files seeded with their default content when absent

/// The app-data-relative files seeded with their default content when absent.
pub const Const:&[(&str, &str)] = &[
	(super::super::Resolve::Relative(super::super::Entry::SettingsFile), "{}"),

	(
		super::super::Resolve::Relative(super::super::Entry::KeybindingsFile),

		"[]",
	),

	(super::super::Resolve::Relative(super::super::Entry::TasksFile), "{}"),

	(
		super::super::Resolve::Relative(super::super::Entry::ExtensionsFile),

		"[]",
	),

	(super::super::Resolve::Relative(super::super::Entry::MCPFile), "{}"),
];
