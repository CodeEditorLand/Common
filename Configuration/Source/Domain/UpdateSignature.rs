//! # UpdateSignature: detached Ed25519 verification of update packages
//!
//! ## Contract
//!
//! - `Verify::Fn(Path, Signature) -> Result<(), String>`: verifies the base64
//!   Ed25519 `Signature` over the bytes of `Path` against the base64 public key
//!   in `LAND_UPDATE_PUBLIC_KEY`.
//! - `MUST` fail closed: an unset or empty `LAND_UPDATE_PUBLIC_KEY`, a key that
//!   is not valid base64, a signature that is not valid base64, an unreadable
//!   file and a failed verification all return `Err(String)`; a signed package
//!   is never accepted without a configured key.
//! - `MUST` be the one Ed25519 update-signature verifier: Air's
//!   `UpdateManager::VerifySignature` and Mountain's `PlatformSignature`
//!   detached `.sig` check delegate here (mechanism:
//!   `UpdateSignature::Verify::Fn`).
//!
//! ## Limits
//!
//! - Reads the whole package into memory for verification.
//! - Does not fetch the key from the network; the key is deployment
//!   configuration read from
//!   `Hosted::Environment::Typed::ReadLandUpdatePublicKey`.

/// Verify a detached Ed25519 signature over an update package file.
pub mod Verify;

/// Project the policy as a canonical Container/Notice row and its `Verifies`
/// links.
pub mod Graph;
