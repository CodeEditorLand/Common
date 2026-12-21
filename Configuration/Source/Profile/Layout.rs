//! # Common::Profile::Layout: the user-data directories and default files
//!
//! ## Contract
//!
//! - `Dirs:&[&str]`: app-data-relative directories created at startup, in order
//!   (the user profile, storage, extensions, snippets, prompts, caches and the
//!   configuration cache).
//! - `Files:&[(&str, &str)]`: app-data-relative files seeded with their default
//!   content when absent.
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
