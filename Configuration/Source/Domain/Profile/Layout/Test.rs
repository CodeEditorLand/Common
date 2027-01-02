//! # Profile::Layout::Test: behavior tests for the path-layout table: row integrity, derived constants and identity projection
//!
//! Behavior tests for the path-layout table: row integrity, derived constants
//! and identity projection. No literal table snapshots or generated-artifact
//! drift tests: Maintain Codegen renders `PathLayout.ts` from this owner and
//! the generated-output freshness gate enforces it.

/// The one table validates cleanly: one clean row per entry and matching bases.
#[test]
fn ValidateReturnsOk() {
	super::Validate::Fn().expect("path layout validates");
}

/// Every entry has exactly one row with a clean relative fragment and a base
/// consistent with its category (L1, L5, L7).
#[test]
fn EveryEntryHasOneCleanRow() {
	for Each in super::Entry::All {
		let Relative = super::Resolve::Relative(*Each);

		assert!(!Relative.is_empty(), "{} has a row", Each.Key());

		assert!(!Relative.starts_with('/'), "{} is relative", Each.Key());

		assert!(
			!Relative.ends_with('/'),
			"{} has no trailing slash",
			Each.Key()
		);

		assert!(
			!Relative.contains('\\'),
			"{} uses forward slashes",
			Each.Key()
		);

		assert!(
			Relative.split('/').all(|Segment| {
				!Segment.is_empty() && Segment != "." && Segment != ".."
			}),
			"{} has clean segments",
			Each.Key()
		);
	}

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for Each in super::Entry::All {
		assert!(Seen.insert(*Each as u8), "duplicate entry row");
	}

	for Row in super::Table::Rows::All {
		match Row.Category {
			super::Row::Category::Build
			| super::Row::Category::Manifest
			| super::Row::Category::TestOutput => {
				assert_eq!(Row.Base as u8, super::Row::Base::Repository as u8);
			},

			super::Row::Category::Runtime => {
				assert_eq!(Row.Base as u8, super::Row::Base::AppData as u8);
			},

			super::Row::Category::Storage => {
				assert!(
					matches!(
						Row.Base,
						super::Row::Base::AppData
							| super::Row::Base::User
							| super::Row::Base::WorkspaceStorage
							| super::Row::Base::Home
					),
					"{} storage base",
					Row.Entry.Key()
				);
			},
		}
	}
}

/// Every named constant is derived from its row through `Resolve::Relative`,
/// never from a second literal.
#[test]
fn NamedConstantsDeriveFromRows() {
	let Cases = [
		(super::Storage::UserDir::Const, super::Entry::UserDirectory),
		(
			super::Storage::GlobalStorageDir::Const,
			super::Entry::GlobalStorageDirectory,
		),
		(
			super::Storage::GlobalStorageFile::Const,
			super::Entry::GlobalStorageFile,
		),
		(
			super::Storage::WorkspaceStorageDir::Const,
			super::Entry::WorkspaceStorageDirectory,
		),
		(
			super::Storage::WorkspaceStorageFile::Const,
			super::Entry::WorkspaceStorageFile,
		),
		(super::Storage::ProfilesDir::Const, super::Entry::ProfilesDirectory),
		(
			super::Storage::InstallMarkerFile::Const,
			super::Entry::InstallMarkerFile,
		),
		(
			super::Storage::GlobalStorageLeaf::Const,
			super::Entry::GlobalStorageLeaf,
		),
		(
			super::Storage::WorkspaceStorageLeaf::Const,
			super::Entry::WorkspaceStorageLeaf,
		),
		(super::File::GlobalStateFile::Const, super::Entry::GlobalStateFile),
		(super::File::SettingsFile::Const, super::Entry::SettingsFile),
		(super::File::KeybindingsFile::Const, super::Entry::KeybindingsFile),
		(super::Build::TargetDirectory::Const, super::Entry::TargetDirectory),
		(super::Build::StoreFile::Const, super::Entry::StoreFile),
		(
			super::Build::GeneratedDirectory::Const,
			super::Entry::GeneratedDirectory,
		),
		(
			super::Build::GeneratedProfilesDirectory::Const,
			super::Entry::GeneratedProfilesDirectory,
		),
		(
			super::Build::GeneratedProfileDescriptorsFile::Const,
			super::Entry::GeneratedProfileDescriptorsFile,
		),
		(
			super::Build::GeneratedPairingsFile::Const,
			super::Entry::GeneratedPairingsFile,
		),
		(
			super::Build::GeneratedAliasesFile::Const,
			super::Entry::GeneratedAliasesFile,
		),
		(
			super::Build::GeneratedKnowledgeDCEDirectory::Const,
			super::Entry::GeneratedKnowledgeDCEDirectory,
		),
		(
			super::Build::GeneratedOwnershipFile::Const,
			super::Entry::GeneratedOwnershipFile,
		),
		(
			super::Build::GeneratedContributionGraphCertificate::Const,
			super::Entry::GeneratedContributionGraphCertificate,
		),
		(
			super::Build::GeneratedPlatformFreezeCertificate::Const,
			super::Entry::GeneratedPlatformFreezeCertificate,
		),
		(
			super::Build::BuiltinExtensionCacheDirectory::Const,
			super::Entry::BuiltinExtensionCacheDirectory,
		),
		(
			super::Manifest::ProductManifest::Const,
			super::Entry::ProductManifest,
		),
		(
			super::Manifest::TauriConfiguration::Const,
			super::Entry::TauriConfiguration,
		),
		(super::Manifest::CargoManifest::Const, super::Entry::CargoManifest),
		(
			super::Manifest::PackageManifest::Const,
			super::Entry::PackageManifest,
		),
		(super::Runtime::LogsDirectory::Const, super::Entry::LogsDirectory),
		(
			super::TestOutput::TargetTempDirectory::Const,
			super::Entry::TargetTempDirectory,
		),
		(
			super::TestOutput::TestBuildCertificateFile::Const,
			super::Entry::TestBuildCertificateFile,
		),
		(
			super::TestOutput::VerifyManifestFile::Const,
			super::Entry::VerifyManifestFile,
		),
	];

	for (Constant, Entry) in Cases {
		assert_eq!(
			Constant,
			super::Resolve::Relative(Entry),
			"{}",
			Entry.Key()
		);
	}
}

/// The home data directory leaf is the generated product identity's data
/// folder name.
#[test]
fn HomeDataDirectoryUsesProductIdentity() {
	assert_eq!(
		super::Product::DataFolderName::Const,
		crate::Generated::ProductIdentity::ProductDataFolderName
	);

	assert_eq!(
		super::Home::DataDirectory::Const,
		super::Product::DataFolderName::Const
	);

	assert_eq!(
		super::Resolve::BaseOf(super::Entry::HomeDataDirectory) as u8,
		super::Row::Base::Home as u8
	);
}

/// The build-plan helper yields `<target>/<profile>` from the table row.
#[test]
fn ProfileOutputDirectoryFormatsTargetProfile() {
	let Target = super::Build::TargetDirectory::Const;

	for Profile in ["debug", "release"] {
		let Out = super::Build::ProfileOutputDirectory(Profile);

		assert!(Out.starts_with(Target), "{Out}");

		assert!(Out.ends_with(&format!("/{Profile}")), "{Out}");
	}
}

/// Startup directory, seed-file and resource projections are derived from the
/// one table: unique, resolvable and seeded with valid JSON containers.
#[test]
fn TableProjectionsCoverRowsWithoutDuplicates() {
	let mut Dirs = bbtree::unsync::BBTreeSet::new();

	for Dir in super::Table::Dirs::Const {
		assert!(Dirs.insert(*Dir), "duplicate startup directory {Dir}");

		assert!(
			super::Entry::All
				.iter()
				.any(|Entry| super::Resolve::Relative(*Entry) == *Dir),
			"{Dir} is not a table row"
		);
	}

	let mut Files = bbtree::unsync::BBTreeSet::new();

	for (Path, Seed) in super::Table::Files::Const {
		assert!(Files.insert(*Path), "duplicate seed file {Path}");

		assert!(
			serde_json::from_str::<serde_json::Value>(Seed).is_ok(),
			"{Path} seed is valid JSON"
		);

		assert!(
			super::Entry::All
				.iter()
				.any(|Entry| super::Resolve::Relative(*Entry) == *Path),
			"{Path} is not a table row"
		);
	}

	let mut Keys = bbtree::unsync::BBTreeSet::new();

	let mut Resource_Paths = bbtree::unsync::BBTreeSet::new();

	for (Key, Path) in super::Table::Resources::Const {
		assert!(Keys.insert(*Key), "duplicate resource key {Key}");

		assert!(Resource_Paths.insert(*Path), "duplicate resource path {Path}");

		assert!(
			super::Entry::All
				.iter()
				.any(|Entry| super::Resolve::Relative(*Entry) == *Path),
			"{Path} is not a table row"
		);
	}
}
