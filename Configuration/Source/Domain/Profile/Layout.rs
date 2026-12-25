//! # Common::Profile::Layout: the user-data directories and default files
//!
//! ## Contract
//!
//! - `Table::Dirs::Const:&[&str]`: app-data-relative directories created at
//!   startup, in order (the user profile, storage, extensions, snippets,
//!   prompts, caches and the configuration cache).
//! - `Table::Files::Const:&[(&str, &str)]`: app-data-relative files seeded with
//!   their default content when absent.
//! - `Table::Resources::Const:&[(&str, &str)]`: default-profile JSON resource
//!   key paired with its app-data-relative path.
//! - `Storage::UserDir::Const`, `Storage::ProfilesDir::Const`,
//!   `Storage::GlobalStorageDir::Const`, `Storage::GlobalStorageFile::Const`,
//!   `Storage::WorkspaceStorageDir::Const` and
//!   `Storage::WorkspaceStorageFile::Const`: the named app-data-relative path
//!   fragments used by the default profile, extension host and memento storage
//!   resolution.
//! - `Storage::DefaultProfileID::Const` and
//!   `Storage::DefaultProfileName::Const`: the default profile's identity
//!   fields.
//! - `File::TrustSettingKey::Const`: the user-settings key that gates workspace
//!   trust.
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

/// startup directory, seed-file and resource tables
pub mod Table;

/// profile and memento storage path fragments
pub mod Storage;

/// settings, keybindings, global-state and trust file names
pub mod File;
