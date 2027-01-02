//! # UpdateSignature::Verify: verify a detached Ed25519 signature over a package
//!
//! ## Contract
//!
//! - `Fn(Path, Signature) -> Result<(), String>`: decodes the base64 public key
//!   from `LAND_UPDATE_PUBLIC_KEY` and the base64 signature, reads `Path`, and
//!   verifies the Ed25519 signature over the file bytes.
//! - Refuses an unset key with `"LAND_UPDATE_PUBLIC_KEY is not set; update
//!   signature cannot be verified"`, an invalid key with `"Invalid
//!   LAND_UPDATE_PUBLIC_KEY (base64): ..."`, an invalid signature encoding with
//!   `"Invalid update signature encoding: ..."`, an unreadable file with
//!   `"Cannot read update package for signature verification: ..."` and a
//!   failed verification with `"Update signature did not verify for {:?}"`
//!   (mechanism: `match` / `map_err`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory.

/// Verifies a detached base64 Ed25519 signature over the file at `Path`.
///
/// # Errors
///
/// Returns a message when `LAND_UPDATE_PUBLIC_KEY` is unset or invalid, the
/// signature is not valid base64, the file is unreadable, or the signature
/// does not verify.
pub fn Fn(Path: &Path, Signature: &str) -> Result<(), String> {
	// The Ed25519 public key is deployment configuration, not source: a
	// signed package with no configured key must fail closed instead of
	// being accepted unverified.
	let EncodedKey = match Hosted::Environment::Typed::ReadLandUpdatePublicKey()
	{
		Some(Key) if !Key.trim().is_empty() => Key,

		_ => {
			return Err(String::from(
				"LAND_UPDATE_PUBLIC_KEY is not set; update signature \
				 cannot be verified",
			));
		},
	};

	let Decode = base64::engine::general_purpose::STANDARD;

	let PublicKey = Decode.decode(EncodedKey.trim()).map_err(|Error| {
		format!("Invalid LAND_UPDATE_PUBLIC_KEY (base64): {Error}")
	})?;

	let SignatureBytes = Decode.decode(Signature.trim()).map_err(|Error| {
		format!("Invalid update signature encoding: {Error}")
	})?;

	let Contents = Hosted::File::Reads::Bytes::Fn(Path).map_err(|Error| {
		format!(
			"Cannot read update package for signature verification: {Error}"
		)
	})?;

	UnparsedPublicKey::new(&ED25519, &PublicKey)
		.verify(&Contents, &SignatureBytes)
		.map_err(|_| format!("Update signature did not verify for {:?}", Path))
}

use std::path::Path;

use base64::Engine as _;
use ring::signature::{ED25519, UnparsedPublicKey};
