//! # Profile::Layout::Build: repository-relative build and generated paths
//!
//! ## Contract
//!
//! - Every `Const` is the repository-relative path of one build input or
//!   generated artifact, derived from `Table::Rows::All` through
//!   `Resolve::Relative` (no second literal).
//! - `StoreFile::{Selector, Derived_Selector, Is_Selector, Has_Selector,`
//!   `Strip_Selector, Starts_With_Store}`: canonical
//!   `Target/Knowledge.redb#<Selector>`
//!   construction and predicates from the path `Const` and the Store kind rows
//!   (no second store path or selector literal).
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
	///
	/// The path and selector shape are owned by `Hosted::Store_Path`; every
	/// member delegates there so the store literal has one spelling.
	pub const Const: &str = Hosted::Store_Path::Const;

	/// Canonical store selector `<StoreFile>#<Label>` for one store section.
	pub fn Selector(Label: &str) -> String { Hosted::Store_Path::Selector(Label) }

	/// Canonical derived-kind selector `<StoreFile>#Derived<Kind>` from the
	/// Store kind row.
	pub fn Derived_Selector(Kind: Store::Derived::Kind::DerivedKindEnum) -> String {
		Selector(&Kind.Selector_Key())
	}

	/// Whether `Path` is a store selector (`<StoreFile>#...`).
	pub fn Has_Selector(Path: &str) -> bool { Hosted::Store_Path::Has_Selector(Path) }

	/// The selector label after `<StoreFile>#`, or `None` when `Path` is not a
	/// store selector.
	pub fn Strip_Selector(Path: &str) -> Option<&str> {
		Hosted::Store_Path::Strip_Selector(Path)
	}

	/// Whether `Path` is the store file itself or one of its selectors.
	pub fn Is_Selector(Path: &str) -> bool { Hosted::Store_Path::Is_Selector(Path) }

	/// Whether `Path` starts with the store file path (legacy prefix test).
	pub fn Starts_With_Store(Path: &str) -> bool {
		Hosted::Store_Path::Starts_With_Store(Path)
	}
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
