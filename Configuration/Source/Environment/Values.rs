//! # Environment::Values: the `env` namespace contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `env` namespace
//!   surface: machine/session identity, app metadata, clipboard, shell,
//!   telemetry state, remote name, UI kind, log level and external URI
//!   operations.
//! - `MUST` return the host's stable machine and session identifiers
//!   (mechanism: `GetMachineID` / `GetSessionID`).
//! - `MUST` return `Ok(None)` when no remote authority or shell is known
//!   (mechanism: `Result<Option<_>, Common::Enum>`).
//! - Refuses a failed environment lookup with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not change the environment or persist values: the host owns the
//!   environment.
//! - Does not model `onDidChangeShell`, `onDidChangeTelemetryEnabled` or
//!   `onDidChangeLogLevel`; those cross the Sky event channel.
//! - Does not expose the `env.power` sub-API or data channels; those are
//!   separate contracts (`Power`, `DataChannel`).

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};

/// Data transfer objects for the `env` namespace.
pub mod DTO;

/// The `env` namespace contract for an environment component.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Returns the host's stable machine identifier.
	async fn GetMachineID(&self) -> Result<String, Common::Enum>;

	/// Returns the current session identifier.
	async fn GetSessionID(&self) -> Result<String, Common::Enum>;

	/// Returns the UI language identifier.
	async fn GetLanguage(&self) -> Result<String, Common::Enum>;

	/// Returns the application name.
	async fn GetAppName(&self) -> Result<String, Common::Enum>;

	/// Returns the application root path.
	async fn GetAppRoot(&self) -> Result<String, Common::Enum>;

	/// Returns the application host identifier.
	async fn GetAppHost(&self) -> Result<String, Common::Enum>;

	/// Returns the application URI scheme.
	async fn GetUriScheme(&self) -> Result<String, Common::Enum>;

	/// Returns the clipboard's current text.
	async fn GetClipboard(&self) -> Result<String, Common::Enum>;

	/// Returns the default shell path, or `None` when unknown.
	async fn GetShell(&self) -> Result<Option<String>, Common::Enum>;

	/// Reports whether telemetry is enabled.
	async fn IsTelemetryEnabled(&self) -> Result<bool, Common::Enum>;

	/// Returns the remote name, or `None` when not remote.
	async fn GetRemoteName(&self) -> Result<Option<String>, Common::Enum>;

	/// Returns the UI kind.
	async fn GetUiKind(&self) -> Result<DTO::UiKind, Common::Enum>;

	/// Returns the current log level.
	async fn GetLogLevel(&self) -> Result<DTO::LogLevel, Common::Enum>;

	/// Opens `URI` externally, optionally with `Options`.
	async fn OpenExternal(
		&self,

		URI:Url,

		Options:Option<Value>,
	) -> Result<bool, Common::Enum>;

	/// Resolves `URI` to an externally reachable URI.
	async fn AsExternalUri(&self, URI:Url) -> Result<Url, Common::Enum>;
}
