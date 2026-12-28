//! # Profile::Layout::TestOutput: repository-relative test and verification outputs
//!
//! ## Contract
//!
//! - `TargetTempDirectory::Const`: `Target/tmp`, the shared target temporary
//!   root Rest tests stage under and `Maintain Tools PruneIncremental` scans.
//! - `TestBuildCertificateFile::Const`: the build-only test-build contract
//!   certificate, never checked in.
//! - `VerifyManifestFile::Const`: the build verification manifest.
//! - `MUST` every row be `Base::Repository`; the validator proves it.
//!
//! ## Limits
//!
//! - Does not create, clean or write test outputs; the owning test or tool
//!   decides that.

/// The shared target temporary directory.
pub mod TargetTempDirectory {
	/// The shared target temporary directory.
	pub const Const:&str = super::super::Resolve::Relative(
		super::super::Entry::TargetTempDirectory,
	);
}

/// The build-only test-build contract certificate.
pub mod TestBuildCertificateFile {
	/// The build-only test-build contract certificate.
	pub const Const:&str = super::super::Resolve::Relative(
		super::super::Entry::TestBuildCertificateFile,
	);
}

/// The build verification manifest.
pub mod VerifyManifestFile {
	/// The build verification manifest.
	pub const Const:&str = super::super::Resolve::Relative(
		super::super::Entry::VerifyManifestFile,
	);
}
