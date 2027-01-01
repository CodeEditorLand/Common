//! # URIHandler: the URI handler and external-URI-opener contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   `window.registerUriHandler`, `window.registerExternalUriOpener` and
//!   `env.openExternal`/`env.asExternalUri` surface: `RegisterURIHandler`,
//!   `UnregisterURIHandler`, `RegisterExternalURIOpener`,
//!   `UnregisterExternalURIOpener`, `OpenExternal` and `AsExternalURI`.
//! - `MUST` return `Ok(false)` for an external open the host refused
//!   (mechanism: `Result<bool, Common::Enum>`).
//! - `MUST` allocate handler handles in the host and return them (mechanism:
//!   `Result<u32, _>`).
//! - Refuses a failed URI operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not parse URI handler payloads or choose an external opener: the host
//!   and the workbench own routing.
//! - Does not model `onDidReceiveUriHandler` events; those cross the Sky event
//!   channel.
//! - Does not cover contributed URI opener metadata beyond registration.
//! - Host implementation: Mountain's `Environment/OrphanProvider.rs` stores URI
//!   handlers and external openers in `Feature.MainThread.Services.URIOpeners`
//!   and delegates `OpenExternal`/`AsExternalURI` to
//!   `Environment::Values::EnvironmentValues`.

/// The URI handler and external-URI-opener contract for an environment
/// component.
#[async_trait]
pub trait SurfaceURIHandler:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Registers a URI handler for `Scheme`.
	async fn RegisterURIHandler(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<u32, Common::ErrorCommon>;

	/// Removes the URI handler identified by `Handle`.
	async fn UnregisterURIHandler(
		&self,

		Handle: u32,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers an external URI opener for the given schemes.
	async fn RegisterExternalURIOpener(
		&self,

		OpenerID: String,

		Schemes: Vec<String>,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Common::ErrorCommon>;

	/// Removes the external URI opener identified by `OpenerID`.
	async fn UnregisterExternalURIOpener(
		&self,

		OpenerID: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Opens `URI` externally and reports whether the host opened it.
	async fn OpenExternal(
		&self,

		URI: Url,

		Options: Option<Value>,
	) -> Result<bool, Common::ErrorCommon>;

	/// Resolves `URI` to an externally reachable URI.
	async fn AsExternalURI(&self, URI: Url)
	-> Result<Url, Common::ErrorCommon>;
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
