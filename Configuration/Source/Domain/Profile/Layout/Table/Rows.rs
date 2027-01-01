//! # Profile::Layout::Table::Rows: the one typed path-layout table
//!
//! ## Contract
//!
//! - `All:&[Row]`: every storage, runtime, build, manifest and test-output path
//!   the product names, in entry order. `Entry::All` and `All` have the same
//!   length and every entry appears exactly once.
//! - `MUST` the relative path of every row be relative to its `Base`, use
//!   forward slashes, carry no leading slash, no trailing slash and no `.` or
//!   `..` segment (mechanism: `Validate::Fn` and tests).
//! - `MUST` be the only place a path literal is written; every named constant
//!   (`Storage::*`, `Build::*`, `Manifest::*`, `Runtime::*`, `TestOutput::*`)
//!   is derived from this table through `Resolve::Relative`.
//!
//! ## Limits
//!
//! - Owns no absolute root; consumers join the matching base (`<repository>`,
//!   `<app-data>`, `<app-data>/User`, `$HOME`).

/// Every path-layout row in entry order.
pub const All: &[Row] = &[
	Row {
		Entry: Entry::UserDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User",
	},
	Row {
		Entry: Entry::GlobalStorageDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/globalStorage",
	},
	Row {
		Entry: Entry::GlobalStorageFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/globalStorage.json",
	},
	Row {
		Entry: Entry::GlobalStateFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/globalStorage/global.json",
	},
	Row {
		Entry: Entry::InstallMarkerFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/globalStorage/storage.json",
	},
	Row {
		Entry: Entry::ProfilesDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/profiles",
	},
	Row {
		Entry: Entry::DefaultProfileDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/profiles/__default__profile__",
	},
	Row {
		Entry: Entry::DefaultProfileCacheDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/profiles/.cache/__default__profile__",
	},
	Row {
		Entry: Entry::WorkspaceStorageDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/workspaceStorage",
	},
	Row {
		Entry: Entry::WorkspaceStorageFile,

		Category: Category::Storage,

		Base: Base::WorkspaceStorage,

		Relative: "storage.json",
	},
	Row {
		Entry: Entry::ChatImagesDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/workspaceStorage/vscode-chat-images",
	},
	Row {
		Entry: Entry::KeybindingsLeaf,

		Category: Category::Storage,

		Base: Base::User,

		Relative: "keybindings.json",
	},
	Row {
		Entry: Entry::GlobalStorageLeaf,

		Category: Category::Storage,

		Base: Base::User,

		Relative: "globalStorage",
	},
	Row {
		Entry: Entry::WorkspaceStorageLeaf,

		Category: Category::Storage,

		Base: Base::User,

		Relative: "workspaceStorage",
	},
	Row {
		Entry: Entry::SettingsFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/settings.json",
	},
	Row {
		Entry: Entry::KeybindingsFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/keybindings.json",
	},
	Row {
		Entry: Entry::TasksFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/tasks.json",
	},
	Row {
		Entry: Entry::ExtensionsFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/extensions.json",
	},
	Row {
		Entry: Entry::MCPFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/mcp.json",
	},
	Row {
		Entry: Entry::LanguageModelsFile,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/chatLanguageModels.json",
	},
	Row {
		Entry: Entry::AgentPluginsDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/agent-plugins",
	},
	Row {
		Entry: Entry::ExtensionsDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/extensions",
	},
	Row {
		Entry: Entry::PromptsDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/prompts",
	},
	Row {
		Entry: Entry::SnippetsDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/snippets",
	},
	Row {
		Entry: Entry::CacheDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "User/caches",
	},
	Row {
		Entry: Entry::ConfigurationDefaultsOverridesDirectory,

		Category: Category::Storage,

		Base: Base::AppData,

		Relative: "CachedConfigurations/defaults/__default__profile__-configurationDefaultsOverrides",
	},
	Row {
		Entry: Entry::LogsDirectory,

		Category: Category::Runtime,

		Base: Base::AppData,

		Relative: "logs",
	},
	Row {
		Entry: Entry::HomeDataDirectory,

		Category: Category::Storage,

		Base: Base::Home,

		Relative: super::super::Product::DataFolderName::Const,
	},
	Row {
		Entry: Entry::TargetDirectory,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: "Target",
	},
	Row {
		Entry: Entry::StoreFile,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: "Target/Knowledge.redb",
	},
	Row {
		Entry: Entry::GeneratedDirectory,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated",
	},
	Row {
		Entry: Entry::GeneratedProfilesDirectory,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated/profiles",
	},
	Row {
		Entry: Entry::GeneratedProfileDescriptorsFile,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated/Profile_Descriptors.rs",
	},
	Row {
		Entry: Entry::GeneratedPairingsFile,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated/pairings.toml",
	},
	Row {
		Entry: Entry::GeneratedAliasesFile,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated/aliases.toml",
	},
	Row {
		Entry: Entry::GeneratedKnowledgeDCEDirectory,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated/knowledge-dce",
	},
	Row {
		Entry: Entry::GeneratedOwnershipFile,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated/ownership/Ownership.toml",
	},
	Row {
		Entry: Entry::GeneratedContributionGraphCertificate,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated/contribution-graph/Certificate.json",
	},
	Row {
		Entry: Entry::GeneratedPlatformFreezeCertificate,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: ".config/land/generated/platform-freeze/Certificate.json",
	},
	Row {
		Entry: Entry::BuiltinExtensionCacheDirectory,

		Category: Category::Build,

		Base: Base::Repository,

		Relative: "Target/Cache/BuiltinExtension",
	},
	Row {
		Entry: Entry::ProductManifest,

		Category: Category::Manifest,

		Base: Base::Repository,

		Relative: "Element/Sky/Public/product.json",
	},
	Row {
		Entry: Entry::TauriConfiguration,

		Category: Category::Manifest,

		Base: Base::Repository,

		Relative: "Element/Mountain/tauri.conf.json",
	},
	Row {
		Entry: Entry::CargoManifest,

		Category: Category::Manifest,

		Base: Base::Repository,

		Relative: "Cargo.toml",
	},
	Row {
		Entry: Entry::PackageManifest,

		Category: Category::Manifest,

		Base: Base::Repository,

		Relative: "package.json",
	},
	Row {
		Entry: Entry::TargetTempDirectory,

		Category: Category::TestOutput,

		Base: Base::Repository,

		Relative: "Target/tmp",
	},
	Row {
		Entry: Entry::TestBuildCertificateFile,

		Category: Category::TestOutput,

		Base: Base::Repository,

		Relative: "Target/land-test/TestBuildContract.certificate.json",
	},
	Row {
		Entry: Entry::VerifyManifestFile,

		Category: Category::TestOutput,

		Base: Base::Repository,

		Relative: "Target/Verify/Manifest.json",
	},
];

use super::super::Row::{Base, Category, Entry, Row};
