//! # Profile::Layout::Build: repository-relative build and generated paths
//!
//! ## Contract
//!
//! - Every `Const` is the repository-relative path of one build input or
//!   generated artifact, derived from `Table::Rows::All` through
//!   `Resolve::Relative` (no second literal).
//! - `ProfileOutputDirectory(Profile) -> String`: the repository-relative
//!   `Target/<profile>` output directory the build plan (`land.build-plan/1`)
//!   resolves from a Cargo profile.
//! - `MUST` every row be `Base::Repository`; the validator proves it.
//!
//! ## Limits
//!
//! - Does not resolve `LandRoot`, create directories or write artifacts.
//! - Route-specific directories below `Target/` that the build plan derives
//!   from a route descriptor stay owned by that plan.

/// The repository target directory.
pub mod TargetDirectory {
	/// The repository target directory.
	pub const Const: &str =
		super::super::Resolve::Relative(super::super::Entry::TargetDirectory);
}

/// The knowledge store file under the repository target directory.
pub mod StoreFile {
	/// The knowledge store file under the repository target directory.
	pub const Const: &str =
		super::super::Resolve::Relative(super::super::Entry::StoreFile);
}

/// The generated-artifact root.
pub mod GeneratedDirectory {
	/// The generated-artifact root.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedDirectory,
	);
}

/// The generated profile-environment directory.
pub mod GeneratedProfilesDirectory {
	/// The generated profile-environment directory.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedProfilesDirectory,
	);
}

/// The generated Rust profile-descriptor source.
pub mod GeneratedProfileDescriptorsFile {
	/// The generated Rust profile-descriptor source.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedProfileDescriptorsFile,
	);
}

/// The generated profile pairings table.
pub mod GeneratedPairingsFile {
	/// The generated profile pairings table.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedPairingsFile,
	);
}

/// The generated profile aliases table.
pub mod GeneratedAliasesFile {
	/// The generated profile aliases table.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedAliasesFile,
	);
}

/// The generated knowledge-DCE directory.
pub mod GeneratedKnowledgeDCEDirectory {
	/// The generated knowledge-DCE directory.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedKnowledgeDCEDirectory,
	);
}

/// The generated ownership table.
pub mod GeneratedOwnershipFile {
	/// The generated ownership table.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedOwnershipFile,
	);
}

/// The generated contribution-graph certificate.
pub mod GeneratedContributionGraphCertificate {
	/// The generated contribution-graph certificate.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedContributionGraphCertificate,
	);
}

/// The generated platform-freeze certificate.
pub mod GeneratedPlatformFreezeCertificate {
	/// The generated platform-freeze certificate.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::GeneratedPlatformFreezeCertificate,
	);
}

/// The repository built-in extension cache directory.
pub mod BuiltinExtensionCacheDirectory {
	/// The repository built-in extension cache directory.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::BuiltinExtensionCacheDirectory,
	);
}

/// Returns the repository-relative `Target/<Profile>` output directory.
pub fn ProfileOutputDirectory(Profile: &str) -> String {
	format!("{}/{}", TargetDirectory::Const, Profile)
}
