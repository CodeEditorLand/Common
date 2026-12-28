//! # Common::Profile::Layout::Test: typed path-layout table, constants and projection
//!
//! ## Contract
//!
//! - `ValidateReturnsOk`: the one table has exactly one clean row per entry and
//!   every row's base matches its category.
//! - `StorageConstantsPreserveValues`: the pre-existing storage and file
//!   constants keep their exact relative paths.
//! - `BuildAndManifestConstantsDeriveFromRows`: every build, manifest, runtime
//!   and test-output constant equals its table row.
//! - `HomeDataDirectoryUsesProductIdentity`: the home data directory leaf is
//!   the generated product identity's data folder name.
//! - `ProfileOutputDirectoryFormatsTargetProfile`: the build-plan helper yields
//!   `Target/<profile>`.
//! - `TableProjectionsPreserveOrder`: the startup directory, seed-file and
//!   resource tables keep their exact rows in order.
//! - `RenderedTypeScriptMatchesCheckedIn`: `Project::Fn()` is byte-identical to
//!   the checked-in Common projection.
//! - `MUST` fail on any drift; no silent skip.

/// The one table validates cleanly.
#[test]
fn ValidateReturnsOk() {

	super::Validate::Fn().expect("path layout validates");
}

/// The pre-existing storage and file constants keep their exact relative paths.
#[test]
fn StorageConstantsPreserveValues() {

	assert_eq!(super::Storage::UserDir::Const, "User");

	assert_eq!(super::Storage::GlobalStorageDir::Const, "User/globalStorage");

	assert_eq!(
		super::Storage::GlobalStorageFile::Const,

		"User/globalStorage.json"
	);

	assert_eq!(
		super::Storage::WorkspaceStorageDir::Const,

		"User/workspaceStorage"
	);

	assert_eq!(super::Storage::WorkspaceStorageFile::Const, "storage.json");

	assert_eq!(super::Storage::ProfilesDir::Const, "User/profiles");

	assert_eq!(
		super::Storage::InstallMarkerFile::Const,

		"User/globalStorage/storage.json"
	);

	assert_eq!(super::Storage::GlobalStorageLeaf::Const, "globalStorage");

	assert_eq!(super::Storage::WorkspaceStorageLeaf::Const, "workspaceStorage");

	assert_eq!(
		super::File::GlobalStateFile::Const,

		"User/globalStorage/global.json"
	);

	assert_eq!(super::File::SettingsFile::Const, "User/settings.json");

	assert_eq!(super::File::KeybindingsFile::Const, "keybindings.json");
}

/// Every named path constant equals its table row.
#[test]
fn BuildAndManifestConstantsDeriveFromRows() {

	for Each in super::Entry::All {
		let Relative = super::Resolve::Relative(*Each);

		assert!(!Relative.is_empty(), "{} has a row", Each.Key());
	}

	assert_eq!(super::Build::TargetDirectory::Const, "Target");

	assert_eq!(super::Build::StoreFile::Const, "Target/Knowledge.redb");

	assert_eq!(
		super::Build::GeneratedDirectory::Const,

		".config/land/generated"
	);

	assert_eq!(
		super::Build::GeneratedProfilesDirectory::Const,

		".config/land/generated/profiles"
	);

	assert_eq!(
		super::Build::GeneratedProfileDescriptorsFile::Const,

		".config/land/generated/Profile_Descriptors.rs"
	);

	assert_eq!(
		super::Build::GeneratedPairingsFile::Const,

		".config/land/generated/pairings.toml"
	);

	assert_eq!(
		super::Build::GeneratedAliasesFile::Const,

		".config/land/generated/aliases.toml"
	);

	assert_eq!(
		super::Build::GeneratedKnowledgeDCEDirectory::Const,

		".config/land/generated/knowledge-dce"
	);

	assert_eq!(
		super::Build::GeneratedOwnershipFile::Const,

		".config/land/generated/ownership/Ownership.toml"
	);

	assert_eq!(
		super::Build::GeneratedContributionGraphCertificate::Const,

		".config/land/generated/contribution-graph/Certificate.json"
	);

	assert_eq!(
		super::Build::GeneratedPlatformFreezeCertificate::Const,

		".config/land/generated/platform-freeze/Certificate.json"
	);

	assert_eq!(
		super::Build::BuiltinExtensionCacheDirectory::Const,

		"Target/Cache/BuiltinExtension"
	);

	assert_eq!(
		super::Manifest::ProductManifest::Const,

		"Element/Sky/Public/product.json"
	);

	assert_eq!(
		super::Manifest::TauriConfiguration::Const,

		"Element/Mountain/tauri.conf.json"
	);

	assert_eq!(super::Manifest::CargoManifest::Const, "Cargo.toml");

	assert_eq!(super::Manifest::PackageManifest::Const, "package.json");

	assert_eq!(super::Runtime::LogsDirectory::Const, "logs");

	assert_eq!(super::TestOutput::TargetTempDirectory::Const, "Target/tmp");

	assert_eq!(
		super::TestOutput::TestBuildCertificateFile::Const,

		"Target/land-test/TestBuildContract.certificate.json"
	);

	assert_eq!(
		super::TestOutput::VerifyManifestFile::Const,

		"Target/Verify/Manifest.json"
	);
}

/// The home data directory leaf is the generated product identity's data
/// folder name.
#[test]
fn HomeDataDirectoryUsesProductIdentity() {

	assert_eq!(
		super::Home::DataDirectory::Const,

		crate::Generated::ProductIdentity::ProductDataFolderName
	);

	assert_eq!(
		super::Resolve::BaseOf(super::Entry::HomeDataDirectory) as u8,

		super::Base::Home as u8
	);
}

/// The build-plan helper yields `Target/<profile>`.
#[test]
fn ProfileOutputDirectoryFormatsTargetProfile() {

	assert_eq!(super::Build::ProfileOutputDirectory("debug"), "Target/debug");

	assert_eq!(
		super::Build::ProfileOutputDirectory("release"),

		"Target/release"
	);
}

/// The startup directory, seed-file and resource tables keep their exact rows
/// in order.
#[test]
fn TableProjectionsPreserveOrder() {

	assert_eq!(
		super::Table::Dirs::Const,

		&[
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
		]
	);

	assert_eq!(
		super::Table::Files::Const,

		&[
			("User/settings.json", "{}"),

			("User/keybindings.json", "[]"),

			("User/tasks.json", "{}"),

			("User/extensions.json", "[]"),

			("User/mcp.json", "{}"),
		]
	);

	assert_eq!(
		super::Table::Resources::Const,

		&[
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
		]
	);
}

/// The rendered TypeScript projection matches the one checked-in Common
/// projection.
#[test]
fn RenderedTypeScriptMatchesCheckedIn() {

	let Rendered = super::Project::Fn();

	assert_eq!(
		Rendered,

		include_str!("../../../../../TypeScript/Generated/PathLayout.ts")
	);
}
