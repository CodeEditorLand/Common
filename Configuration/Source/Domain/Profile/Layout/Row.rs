//! # Profile::Layout::Row: the typed path-layout row, base, category and entry
//!
//! ## Contract
//!
//! - `Base`: the root a relative path is joined to (`AppData`, `User`,
//!   `WorkspaceStorage`, `Home`, `Repository`).
//! - `Category`: the path family (`Storage`, `Runtime`, `Build`, `Manifest`,
//!   `TestOutput`).
//! - `Entry`: the closed set of path entries; `Entry::All` lists every entry
//!   and `Entry::Key` is its generated TypeScript constant name.
//! - `Row`: one entry paired with its category, base and relative path.
//! - `MUST` every `Entry` have exactly one row in `Table::Rows::All`; the
//!   validator and tests refuse a missing, duplicate or unclean row.
//!
//! ## Limits
//!
//! - Rows are relative fragments; absolute roots are resolved by the consumer
//!   (mechanism: `Resolve::Join`).

/// The root a path-layout row is joined to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Base {

	/// The application data root (`<app-data>`).
	AppData,

	/// The user data root (`<app-data>/User`).
	User,

	/// A per-workspace memento storage directory.
	WorkspaceStorage,

	/// The user home directory (`$HOME`).
	Home,

	/// The Land repository root.
	Repository,
}

impl Base {

	/// The generated TypeScript spelling of the base.
	pub const fn Key(self) -> &'static str {
		match self {
			Base::AppData => "AppData",

			Base::User => "User",

			Base::WorkspaceStorage => "WorkspaceStorage",

			Base::Home => "Home",

			Base::Repository => "Repository",
		}
	}
}

/// The path family a row belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {

	/// Profile, user-data and memento storage paths.
	Storage,

	/// App-data runtime paths such as logs.
	Runtime,

	/// Repository-relative build and generated-artifact paths.
	Build,

	/// Repository-relative authored manifests.
	Manifest,

	/// Repository-relative test and verification outputs.
	TestOutput,
}

impl Category {

	/// The generated TypeScript spelling of the category.
	pub const fn Key(self) -> &'static str {
		match self {
			Category::Storage => "Storage",

			Category::Runtime => "Runtime",

			Category::Build => "Build",

			Category::Manifest => "Manifest",

			Category::TestOutput => "TestOutput",
		}
	}
}

/// The closed set of path-layout entries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {

	/// The app-data-relative user-data root.
	UserDirectory,

	/// The app-data-relative global storage directory.
	GlobalStorageDirectory,

	/// The app-data-relative global memento storage file.
	GlobalStorageFile,

	/// The global memento file inside global storage.
	GlobalStateFile,

	/// The new-install marker inside global storage.
	InstallMarkerFile,

	/// The app-data-relative directory holding all user profiles.
	ProfilesDirectory,

	/// The default profile's app-data-relative directory.
	DefaultProfileDirectory,

	/// The default profile's cache directory.
	DefaultProfileCacheDirectory,

	/// The app-data-relative directory holding per-workspace memento storage.
	WorkspaceStorageDirectory,

	/// The memento storage file name inside a workspace storage directory.
	WorkspaceStorageFile,

	/// The workspace-storage chat-images directory.
	ChatImagesDirectory,

	/// The user keybindings file name.
	KeybindingsLeaf,

	/// The global storage directory name under the user directory.
	GlobalStorageLeaf,

	/// The workspace storage directory name under the user directory.
	WorkspaceStorageLeaf,

	/// The user settings file, app-data-relative.
	SettingsFile,

	/// The user keybindings file, app-data-relative.
	KeybindingsFile,

	/// The user tasks file, app-data-relative.
	TasksFile,

	/// The user extensions manifest, app-data-relative.
	ExtensionsFile,

	/// The user MCP configuration, app-data-relative.
	MCPFile,

	/// The user language-models configuration, app-data-relative.
	LanguageModelsFile,

	/// The user agent-plugins directory, app-data-relative.
	AgentPluginsDirectory,

	/// The user extensions directory, app-data-relative.
	ExtensionsDirectory,

	/// The user prompts directory, app-data-relative.
	PromptsDirectory,

	/// The user snippets directory, app-data-relative.
	SnippetsDirectory,

	/// The user caches directory, app-data-relative.
	CacheDirectory,

	/// The default-profile configuration-defaults overrides directory.
	ConfigurationDefaultsOverridesDirectory,

	/// The app-data-relative log root.
	LogsDirectory,

	/// The home-relative product data directory leaf.
	HomeDataDirectory,

	/// The repository target directory.
	TargetDirectory,

	/// The knowledge store file under the repository target directory.
	StoreFile,

	/// The generated-artifact root.
	GeneratedDirectory,

	/// The generated profile-environment directory.
	GeneratedProfilesDirectory,

	/// The generated Rust profile-descriptor source.
	GeneratedProfileDescriptorsFile,

	/// The generated profile pairings table.
	GeneratedPairingsFile,

	/// The generated profile aliases table.
	GeneratedAliasesFile,

	/// The generated knowledge-DCE directory.
	GeneratedKnowledgeDCEDirectory,

	/// The generated ownership table.
	GeneratedOwnershipFile,

	/// The generated contribution-graph certificate.
	GeneratedContributionGraphCertificate,

	/// The generated platform-freeze certificate.
	GeneratedPlatformFreezeCertificate,

	/// The repository built-in extension cache directory.
	BuiltinExtensionCacheDirectory,

	/// The authored product manifest.
	ProductManifest,

	/// The tracked Tauri configuration manifest.
	TauriConfiguration,

	/// The workspace Cargo manifest.
	CargoManifest,

	/// The workspace Node package manifest.
	PackageManifest,

	/// The shared target temporary directory.
	TargetTempDirectory,

	/// The build-only test-build contract certificate.
	TestBuildCertificateFile,

	/// The build verification manifest.
	VerifyManifestFile,
}

impl Entry {

	/// Every entry, in table order.
	pub const All:&[Entry] = &[
		Entry::UserDirectory,

		Entry::GlobalStorageDirectory,

		Entry::GlobalStorageFile,

		Entry::GlobalStateFile,

		Entry::InstallMarkerFile,

		Entry::ProfilesDirectory,

		Entry::DefaultProfileDirectory,

		Entry::DefaultProfileCacheDirectory,

		Entry::WorkspaceStorageDirectory,

		Entry::WorkspaceStorageFile,

		Entry::ChatImagesDirectory,

		Entry::KeybindingsLeaf,

		Entry::GlobalStorageLeaf,

		Entry::WorkspaceStorageLeaf,

		Entry::SettingsFile,

		Entry::KeybindingsFile,

		Entry::TasksFile,

		Entry::ExtensionsFile,

		Entry::MCPFile,

		Entry::LanguageModelsFile,

		Entry::AgentPluginsDirectory,

		Entry::ExtensionsDirectory,

		Entry::PromptsDirectory,

		Entry::SnippetsDirectory,

		Entry::CacheDirectory,

		Entry::ConfigurationDefaultsOverridesDirectory,

		Entry::LogsDirectory,

		Entry::HomeDataDirectory,

		Entry::TargetDirectory,

		Entry::StoreFile,

		Entry::GeneratedDirectory,

		Entry::GeneratedProfilesDirectory,

		Entry::GeneratedProfileDescriptorsFile,

		Entry::GeneratedPairingsFile,

		Entry::GeneratedAliasesFile,

		Entry::GeneratedKnowledgeDCEDirectory,

		Entry::GeneratedOwnershipFile,

		Entry::GeneratedContributionGraphCertificate,

		Entry::GeneratedPlatformFreezeCertificate,

		Entry::BuiltinExtensionCacheDirectory,

		Entry::ProductManifest,

		Entry::TauriConfiguration,

		Entry::CargoManifest,

		Entry::PackageManifest,

		Entry::TargetTempDirectory,

		Entry::TestBuildCertificateFile,

		Entry::VerifyManifestFile,
	];

	/// The generated TypeScript constant name for the entry.
	pub const fn Key(self) -> &'static str {
		match self {
			Entry::UserDirectory => "UserDirectory",

			Entry::GlobalStorageDirectory => "GlobalStorageDirectory",

			Entry::GlobalStorageFile => "GlobalStorageFile",

			Entry::GlobalStateFile => "GlobalStateFile",

			Entry::InstallMarkerFile => "InstallMarkerFile",

			Entry::ProfilesDirectory => "ProfilesDirectory",

			Entry::DefaultProfileDirectory => "DefaultProfileDirectory",

			Entry::DefaultProfileCacheDirectory => {
				"DefaultProfileCacheDirectory"
			},

			Entry::WorkspaceStorageDirectory => "WorkspaceStorageDirectory",

			Entry::WorkspaceStorageFile => "WorkspaceStorageFile",

			Entry::ChatImagesDirectory => "ChatImagesDirectory",

			Entry::KeybindingsLeaf => "KeybindingsLeaf",

			Entry::GlobalStorageLeaf => "GlobalStorageLeaf",

			Entry::WorkspaceStorageLeaf => "WorkspaceStorageLeaf",

			Entry::SettingsFile => "SettingsFile",

			Entry::KeybindingsFile => "KeybindingsFile",

			Entry::TasksFile => "TasksFile",

			Entry::ExtensionsFile => "ExtensionsFile",

			Entry::MCPFile => "MCPFile",

			Entry::LanguageModelsFile => "LanguageModelsFile",

			Entry::AgentPluginsDirectory => "AgentPluginsDirectory",

			Entry::ExtensionsDirectory => "ExtensionsDirectory",

			Entry::PromptsDirectory => "PromptsDirectory",

			Entry::SnippetsDirectory => "SnippetsDirectory",

			Entry::CacheDirectory => "CacheDirectory",

			Entry::ConfigurationDefaultsOverridesDirectory => {
				"ConfigurationDefaultsOverridesDirectory"
			},

			Entry::LogsDirectory => "LogsDirectory",

			Entry::HomeDataDirectory => "HomeDataDirectory",

			Entry::TargetDirectory => "TargetDirectory",

			Entry::StoreFile => "StoreFile",

			Entry::GeneratedDirectory => "GeneratedDirectory",

			Entry::GeneratedProfilesDirectory => "GeneratedProfilesDirectory",

			Entry::GeneratedProfileDescriptorsFile => {
				"GeneratedProfileDescriptorsFile"
			},

			Entry::GeneratedPairingsFile => "GeneratedPairingsFile",

			Entry::GeneratedAliasesFile => "GeneratedAliasesFile",

			Entry::GeneratedKnowledgeDCEDirectory => {
				"GeneratedKnowledgeDCEDirectory"
			},

			Entry::GeneratedOwnershipFile => "GeneratedOwnershipFile",

			Entry::GeneratedContributionGraphCertificate => {
				"GeneratedContributionGraphCertificate"
			},

			Entry::GeneratedPlatformFreezeCertificate => {
				"GeneratedPlatformFreezeCertificate"
			},

			Entry::BuiltinExtensionCacheDirectory => {
				"BuiltinExtensionCacheDirectory"
			},

			Entry::ProductManifest => "ProductManifest",

			Entry::TauriConfiguration => "TauriConfiguration",

			Entry::CargoManifest => "CargoManifest",

			Entry::PackageManifest => "PackageManifest",

			Entry::TargetTempDirectory => "TargetTempDirectory",

			Entry::TestBuildCertificateFile => "TestBuildCertificateFile",

			Entry::VerifyManifestFile => "VerifyManifestFile",
		}
	}
}

/// One typed path-layout row.
#[derive(Clone, Copy, Debug)]
pub struct Row {

	/// The path entry this row names.
	pub Entry:Entry,

	/// The path family the row belongs to.
	pub Category:Category,

	/// The root the relative path is joined to.
	pub Base:Base,

	/// The root-relative path fragment, always forward-slash separated.
	pub Relative:&'static str,
}
