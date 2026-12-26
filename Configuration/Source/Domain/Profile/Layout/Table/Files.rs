//! # Profile::Layout::Table::Files: The app-data-relative files seeded with their default content when absent

/// The app-data-relative files seeded with their default content when absent.
pub const Const:&[(&str, &str)] = &[
	("User/settings.json", "{}"),

	("User/keybindings.json", "[]"),

	("User/tasks.json", "{}"),

	("User/extensions.json", "[]"),

	("User/mcp.json", "{}"),
];
