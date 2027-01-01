//! # Profile::Layout::Manifest: repository-relative authored manifests
//!
//! ## Contract
//!
//! - `ProductManifest::Const`: `Element/Sky/Public/product.json`, the single
//!   authored product identity document.
//! - `TauriConfiguration::Const`: `Element/Mountain/tauri.conf.json`, the
//!   tracked Tauri configuration.
//! - `CargoManifest::Const` and `PackageManifest::Const`: the workspace
//!   `Cargo.toml` and `package.json`.
//! - `MUST` every row be `Base::Repository`; the validator proves it.
//!
//! ## Limits
//!
//! - Owns relative paths only; reading and validating manifest contents stays
//!   with the owning generator or validator.

/// The authored product manifest.
pub mod ProductManifest {
	/// The authored product manifest.
	pub const Const: &str =
		super::super::Resolve::Relative(super::super::Entry::ProductManifest);
}

/// The tracked Tauri configuration manifest.
pub mod TauriConfiguration {
	/// The tracked Tauri configuration manifest.
	pub const Const: &str = super::super::Resolve::Relative(
		super::super::Entry::TauriConfiguration,
	);
}

/// The workspace Cargo manifest.
pub mod CargoManifest {
	/// The workspace Cargo manifest.
	pub const Const: &str =
		super::super::Resolve::Relative(super::super::Entry::CargoManifest);
}

/// The workspace Node package manifest.
pub mod PackageManifest {
	/// The workspace Node package manifest.
	pub const Const: &str =
		super::super::Resolve::Relative(super::super::Entry::PackageManifest);
}
