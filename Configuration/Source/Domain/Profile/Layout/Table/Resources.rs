//! # Profile::Layout::Table::Resources: The default-profile JSON resource keys paired with their app-data-relative

/// The default-profile JSON resource keys paired with their app-data-relative
/// paths.
pub const Const:&[(&str, &str)] = &[
	("agentPluginsHome", "User/agent-plugins"),

	("cacheHome", "User/profiles/.cache/__default__profile__"),

	("extensionsResource", "User/extensions.json"),

	("globalStorageHome", "User/globalStorage"),

	("keybindingsResource", "User/keybindings.json"),

	("languageModelsResource", "User/chatLanguageModels.json"),

	("mcpResource", "User/mcp.json"),

	("promptsHome", "User/prompts"),

	("settingsResource", "User/settings.json"),

	("snippetsHome", "User/snippets"),

	("tasksResource", "User/tasks.json"),
];
