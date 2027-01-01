//! # PlatformSignature: platform code-signature verification of update packages
//!
//! ## Contract
//!
//! - `Kind::Enum`: the package kind (`WindowsInstaller`, `MacOSDiskImage`,
//!   `MacOSPackage`, `LinuxDeb`, `LinuxRpm`, `LinuxAppImage`, `Unknown`).
//! - `Detect::Fn(Path) -> Kind::Enum`: classifies a package by its file
//!   extension.
//! - `Verify::Fn(Path, Kind) -> Result<(), String>`: verifies the package's
//!   platform code signature on the running host: Windows Authenticode through
//!   `WinVerifyTrust`; macOS Gatekeeper/package signature assessment through
//!   `spctl` and `pkgutil`; Linux detached GPG `.asc` through `gpg --verify` or
//!   Ed25519 `.sig` through `UpdateSignature::Verify::Fn` (fail closed when
//!   neither exists).
//! - `MUST` also verify a detached `<package>.sig` beside the package on every
//!   host when one exists, and refuse an invalid one (mechanism:
//!   `UpdateSignature::Verify::Fn`).
//! - `MUST` be the one platform-signature verifier: Mountain's
//!   `Verify_Installer` and Air's `UpdateManager::VerifyPlatformSignature`
//!   delegate here; the release pipeline signs the same artefacts (`Maintain
//!   Script::Release::Sign` and `Script::Release::Updater`).
//! - `MUST NOT` decide workspace trust, consent or extension signer trust:
//!   those decisions stay in `Hosted::Authorization`.
//!
//! ## Limits
//!
//! - macOS and Linux verification shells out to the host tools (`pkgutil`,
//!   `spctl`, `gpg`) through `Hosted::Process::Run::Block`; a missing tool or a
//!   non-zero exit is a refusal, never a pass.
//! - Windows verification calls `WinVerifyTrust` with revocation checks off
//!   (`WTD_REVOKE_NONE`), so it does not fetch revocation lists from the
//!   network.
//! - A package kind that belongs to another operating system is refused.
//! - Detached `.sig` verification reads the whole package into memory.

/// The package kinds the platform verifier understands.
pub mod Kind;

/// Classify a package by its file extension.
pub mod Detect;

/// Verify a package's platform code signature on this host.
pub mod Verify;

/// Project the gate as a canonical Container/Notice row and its `Verifies`
/// links.
pub mod Graph;
