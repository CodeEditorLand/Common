//! # PlatformSignature::Kind: the package kinds the platform verifier understands
//!
//! ## Contract
//!
//! - `PlatformSignatureKindEnum`: `WindowsInstaller`, `MacOSDiskImage`, `MacOSPackage`, `LinuxDeb`,
//!   `LinuxRpm`, `LinuxAppImage` and `Unknown`.
//!
//! ## Limits
//!
//! - Plain enum only; `Detect` classifies paths and `Verify` owns verification.

/// The package kind whose platform signature is verified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformSignatureKindEnum {

	/// A Windows `.exe` or `.msi` installer with an Authenticode signature.
	WindowsInstaller,

	/// A macOS `.dmg` disk image assessed by Gatekeeper.
	MacOSDiskImage,

	/// A macOS `.pkg` installer package with a Developer ID installer
	/// signature.
	MacOSPackage,

	/// A Debian `.deb` package.
	LinuxDeb,

	/// An RPM `.rpm` package.
	LinuxRpm,

	/// A Linux AppImage bundle.
	LinuxAppImage,

	/// A file whose extension names no known package kind.
	Unknown,
}
