//! # Localization: the l10n bundle and translation contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `l10n` namespace
//!   surface: `GetBundle`, `Translate` and `GetUri`.
//! - `MUST` return the bundle contents as a JSON object keyed by message key
//!   (mechanism: `Value` return of `GetBundle`).
//! - `MUST` return `Ok(None)` for a bundle with no file URI (mechanism:
//!   `GetUri` return type).
//! - Refuses a failed localization operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not load `.nls.json` files or choose the active locale: the host
//!   owns bundle discovery and locale resolution.
//! - Does not validate placeholder arguments: `Translate` substitutes them
//!   verbatim.
//! - Does not model `onDidChangeLocale`; that crosses the Sky event channel.

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};

/// Data transfer objects for the localization surface.
pub mod DTO;

/// The `l10n` namespace contract for an environment component: bundle
/// lookup, translation and bundle URI resolution.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Returns the bundle for `BundleID`, optionally for `Locale`.
	async fn GetBundle(
		&self,

		BundleID:String,

		Locale:Option<String>,
	) -> Result<Value, Common::Enum>;

	/// Translates `Key` in `BundleID`, substituting `Args`.
	async fn Translate(
		&self,

		BundleID:String,

		Key:String,

		Args:Vec<String>,
	) -> Result<String, Common::Enum>;

	/// Returns the URI of the bundle file for `BundleID`, or `None`.
	async fn GetUri(
		&self,

		BundleID:String,
	) -> Result<Option<Url>, Common::Enum>;
}
