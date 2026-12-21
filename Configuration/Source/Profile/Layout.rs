//! # Common::Profile::Layout: the user-data directories and default files
//!
//! ## Contract
//!
//! - `Dirs:&[&str]`: app-data-relative directories created at startup, in order
//!   (the user profile, storage, extensions, snippets, prompts, caches and the
//!   configuration cache).
//! - `Files:&[(&str, &str)]`: app-data-relative files seeded with their default
//!   content when absent.
//! - `Resources:&[(&str, &str)]`: default-profile JSON resource key paired with
//!   its app-data-relative path.
//! - `UserDir`, `ProfilesDir`, `GlobalStorageDir`, `GlobalStorageFile`,
//!   `WorkspaceStorageDir` and `WorkspaceStorageFile`: the named
//!   app-data-relative path fragments used by the default profile, extension
//!   host and memento storage resolution.
//! - `DefaultProfileID` and `DefaultProfileName`: the default profile's
//!   identity fields.
//! - `TrustSettingKey`: the user-settings key that gates workspace trust.
//! - `MUST` every path be relative to the app-data root (no leading slash), so
//!   a consumer joins it once (mechanism: `AppDataDir.join`).
//!
//! ## Limits
//!
//! - Does not include route-specific directories (logs, extensions root, agent
//!   directories); the consumer adds those under its route gate.
//! - Does not create anything; `Binary::Main::AppLifecycle` owns the writes.
//!
//! Because: the startup layout is one decision; every Element that names a
//! user-data path reads this table.

/// The app-data-relative directories created at startup.
pub const Dirs:&[&str] = &[
	"User",
	"User/globalStorage",
	"User/workspaceStorage",
	"User/workspaceStorage/vscode-chat-images",
	"User/extensions",
	"User/profiles/__default__profile__",
	"User/snippets",
	"User/prompts",
	"User/caches",
	"CachedConfigurations/defaults/__default__profile__-configurationDefaultsOverrides",
];

/// The app-data-relative files seeded with their default content when absent.
pub const Files:&[(&str, &str)] = &[
	("User/settings.json", "{}"),
	("User/keybindings.json", "[]"),
	("User/tasks.json", "{}"),
	("User/extensions.json", "[]"),
	("User/mcp.json", "{}"),
];

/// The default-profile JSON resource keys paired with their app-data-relative
/// paths.
pub const Resources:&[(&str, &str)] = &[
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

/// The app-data-relative user-data root.
pub const UserDir:&str = "User";

/// The app-data-relative directory holding all user profiles.
pub const ProfilesDir:&str = "User/profiles";

/// The app-data-relative global storage directory.
pub const GlobalStorageDir:&str = "User/globalStorage";

/// The app-data-relative global memento storage file.
pub const GlobalStorageFile:&str = "User/globalStorage.json";

/// The app-data-relative directory holding per-workspace memento storage.
pub const WorkspaceStorageDir:&str = "User/workspaceStorage";

/// The memento storage file name inside a workspace storage directory.
pub const WorkspaceStorageFile:&str = "storage.json";

/// The default profile identifier.
pub const DefaultProfileID:&str = "__default__profile__";

/// The default profile display name.
pub const DefaultProfileName:&str = "Default";

/// The user settings file, app-data-relative.
pub const SettingsFile:&str = "User/settings.json";

/// The user keybindings file name.
pub const KeybindingsFile:&str = "keybindings.json";

/// The global memento file, app-data-relative.
pub const GlobalStateFile:&str = "User/globalStorage/global.json";

/// The user-settings key controlling VS Code's workspace-trust gate.
pub const TrustSettingKey:&str = "security.workspace.trust.enabled";
