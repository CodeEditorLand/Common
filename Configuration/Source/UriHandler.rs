//! # UriHandler: the URI handler and external-URI-opener contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the
//!   `window.registerUriHandler`, `window.registerExternalUriOpener` and
//!   `env.openExternal`/`env.asExternalUri` surface:
//!   `RegisterUriHandler`, `UnregisterUriHandler`,
//!   `RegisterExternalUriOpener`, `UnregisterExternalUriOpener`,
//!   `OpenExternal` and `AsExternalUri`.
//! - `MUST` return `Ok(false)` for an external open the host refused
//!   (mechanism: `Result<bool, Common::Enum>`).
//! - `MUST` allocate handler handles in the host and return them (mechanism:
//!   `Result<u32, _>`).
//! - Refuses a failed URI operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not parse URI handler payloads or choose an external opener: the
//!   host and the workbench own routing.
//! - Does not model `onDidReceiveUriHandler` events; those cross the Sky
//!   event channel.
//! - Does not cover contributed URI opener metadata beyond registration.
//! - Host implementation: Mountain's `Environment/OrphanProvider.rs` stores
//!   URI handlers and external openers in
//!   `Feature.MainThread.Services.UriOpeners` and delegates
//!   `OpenExternal`/`AsExternalUri` to `Environment::Values::Trait`.

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};

/// The URI handler and external-URI-opener contract for an environment
/// component.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Registers a URI handler for `Scheme`.
	async fn RegisterUriHandler(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<u32, Common::Enum>;

	/// Removes the URI handler identified by `Handle`.
	async fn UnregisterUriHandler(
		&self,

		Handle:u32,
	) -> Result<(), Common::Enum>;

	/// Registers an external URI opener for the given schemes.
	async fn RegisterExternalUriOpener(
		&self,

		OpenerID:String,

		Schemes:Vec<String>,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Common::Enum>;

	/// Removes the external URI opener identified by `OpenerID`.
	async fn UnregisterExternalUriOpener(
		&self,

		OpenerID:String,
	) -> Result<(), Common::Enum>;

	/// Opens `URI` externally and reports whether the host opened it.
	async fn OpenExternal(
		&self,

		URI:Url,

		Options:Option<Value>,
	) -> Result<bool, Common::Enum>;

	/// Resolves `URI` to an externally reachable URI.
	async fn AsExternalUri(&self, URI:Url) -> Result<Url, Common::Enum>;
}
