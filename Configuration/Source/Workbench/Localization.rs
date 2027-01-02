//! # Localization: the l10n bundle and translation contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the `l10n`
//!   namespace surface: `GetBundle`, `Translate` and `GetURI`.
//! - `GetLocale`, `GetLocales`, `RegisterLocalizationBundle` and
//!   `OnDidChangeLocale` are provided methods with honest empty defaults or
//!   `Common::Enum::NotImplemented`.
//! - `MUST` return the bundle contents as a JSON object keyed by message key
//!   (mechanism: `Value` return of `GetBundle`).
//! - `MUST` return `Ok(None)` for a bundle with no file URI (mechanism:
//!   `GetURI` return type).
//! - Refuses a failed localization operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Mountain's `Environment::LocalizationProvider` overrides the `GetLocale`,
//!   `GetLocales`, `RegisterLocalizationBundle` and `OnDidChangeLocale`
//!   defaults over the localization bundle registry and extension `l10n`
//!   directories; the defaults above remain the contract for an environment
//!   without that provider.
//! - Does not load `.nls.json` files or choose the active locale: the host owns
//!   bundle discovery and locale resolution.
//! - Does not validate placeholder arguments: `Translate` substitutes them
//!   verbatim.
//! - Does not deliver event payloads itself: `OnDidChangeLocale` records a
//!   listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel.

/// Data transfer objects for the localization surface.
pub mod DTO;

/// Authored locale display-label aliases folded into the generated NLS
/// locale registry (`Maintain Tools NLS`).
pub mod LocaleLabels;

/// The one runtime localization resolver over the generated NLS bundles and
/// locale registry, shared `Hosted::ExtensionManifest::Localization` message
/// helpers and `l10n` bundle paths.
pub mod Resolver;

/// The shared runtime UI-language normalization and resolution owner.
pub mod Language;

pub use Language::{Language_Environment, NormalizeLanguage, ResolveLanguage};

/// The `l10n` namespace contract for an environment component: bundle
/// lookup, translation and bundle URI resolution.
#[async_trait]
pub trait WorkbenchLocalization:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Returns the bundle for `BundleID`, optionally for `Locale`.
	async fn GetBundle(
		&self,

		BundleID: String,

		Locale: Option<String>,
	) -> Result<Value, Common::ErrorCommon>;

	/// Translates `Key` in `BundleID`, substituting `Args`.
	async fn Translate(
		&self,

		BundleID: String,

		Key: String,

		Args: Vec<String>,
	) -> Result<String, Common::ErrorCommon>;

	/// Returns the URI of the bundle file for `BundleID`, or `None`.
	async fn GetURI(
		&self,

		BundleID: String,
	) -> Result<Option<Url>, Common::ErrorCommon>;

	/// Returns the active locale identifier.
	async fn GetLocale(&self) -> Result<String, Common::ErrorCommon> {
		Ok("en".to_string())
	}

	/// Returns every selectable locale.
	async fn GetLocales(
		&self,
	) -> Result<Vec<DTO::Locale::DTOLocale>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Registers a localization bundle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire bundle registration.
	async fn RegisterLocalizationBundle(
		&self,

		Bundle: DTO::Bundle::DTOBundle,
	) -> Result<(), Common::ErrorCommon> {
		let _ = Bundle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Localization::RegisterLocalizationBundle".to_string(),
		})
	}

	/// Subscribes to locale changes for `ListenerHandle`.
	async fn OnDidChangeLocale(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Localization::OnDidChangeLocale".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
