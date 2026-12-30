//! # Profile::Layout::Table::Resources: The default-profile JSON resource keys paired with their app-data-relative

/// The default-profile JSON resource keys paired with their app-data-relative
/// paths.
pub const Const:&[(&str, &str)] = &[
	(
		"agentPluginsHome",

		super::super::Resolve::Relative(
			super::super::Entry::AgentPluginsDirectory,
		),
	),

	(
		"cacheHome",

		super::super::Resolve::Relative(
			super::super::Entry::DefaultProfileCacheDirectory,
		),
	),

	(
		"extensionsResource",

		super::super::Resolve::Relative(super::super::Entry::ExtensionsFile),
	),

	(
		"globalStorageHome",

		super::super::Resolve::Relative(
			super::super::Entry::GlobalStorageDirectory,
		),
	),

	(
		"keybindingsResource",

		super::super::Resolve::Relative(super::super::Entry::KeybindingsFile),
	),

	(
		"languageModelsResource",

		super::super::Resolve::Relative(
			super::super::Entry::LanguageModelsFile,
		),
	),

	(
		"mcpResource",

		super::super::Resolve::Relative(super::super::Entry::MCPFile),
	),

	(
		"promptsHome",

		super::super::Resolve::Relative(super::super::Entry::PromptsDirectory),
	),

	(
		"settingsResource",

		super::super::Resolve::Relative(super::super::Entry::SettingsFile),
	),

	(
		"snippetsHome",

		super::super::Resolve::Relative(super::super::Entry::SnippetsDirectory),
	),

	(
		"tasksResource",

		super::super::Resolve::Relative(super::super::Entry::TasksFile),
	),
];
