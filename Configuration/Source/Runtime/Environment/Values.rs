//! # Environment::Values: the `env` namespace contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the `env`
//!   namespace surface: machine/session identity, app metadata, clipboard,
//!   shell, telemetry state, remote name, UI kind, log level and external URI
//!   operations.
//! - `OnDidChangeShell`, `OnDidChangeTelemetryEnabled`, `OnDidChangeLogLevel`
//!   and `OnDidChangeRemoteName` are provided subscriptions defaulting to
//!   `Common::Enum::NotImplemented`.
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
//! - Does not deliver event payloads itself: the `OnDidChange*` subscriptions
//!   record a listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel.
//! - Does not expose the `env.power` sub-API or data channels; those are
//!   separate contracts (`Power`, `DataChannel`).

/// Data transfer objects for the `env` namespace.
pub mod DTO;

/// The `env` namespace contract for an environment component.
#[async_trait]
pub trait EnvironmentValues:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Returns the host's stable machine identifier.
	async fn GetMachineID(&self) -> Result<String, Common::ErrorCommon>;

	/// Returns the current session identifier.
	async fn GetSessionID(&self) -> Result<String, Common::ErrorCommon>;

	/// Returns the UI language identifier.
	async fn GetLanguage(&self) -> Result<String, Common::ErrorCommon>;

	/// Returns the application name.
	async fn GetAppName(&self) -> Result<String, Common::ErrorCommon>;

	/// Returns the application root path.
	async fn GetAppRoot(&self) -> Result<String, Common::ErrorCommon>;

	/// Returns the application host identifier.
	async fn GetAppHost(&self) -> Result<String, Common::ErrorCommon>;

	/// Returns the application URI scheme.
	async fn GetURIScheme(&self) -> Result<String, Common::ErrorCommon>;

	/// Returns the clipboard's current text.
	async fn GetClipboard(&self) -> Result<String, Common::ErrorCommon>;

	/// Returns the default shell path, or `None` when unknown.
	async fn GetShell(&self) -> Result<Option<String>, Common::ErrorCommon>;

	/// Reports whether telemetry is enabled.
	async fn IsTelemetryEnabled(&self) -> Result<bool, Common::ErrorCommon>;

	/// Returns the remote name, or `None` when not remote.
	async fn GetRemoteName(
		&self,
	) -> Result<Option<String>, Common::ErrorCommon>;

	/// Returns the UI kind.
	async fn GetUIKind(
		&self,
	) -> Result<DTO::UIKind::DTOUIKind, Common::ErrorCommon>;

	/// Returns the current log level.
	async fn GetLogLevel(
		&self,
	) -> Result<DTO::LogLevel::DTOLogLevel, Common::ErrorCommon>;

	/// Opens `URI` externally, optionally with `Options`.
	async fn OpenExternal(
		&self,

		URI: Url,

		Options: Option<Value>,
	) -> Result<bool, Common::ErrorCommon>;

	/// Resolves `URI` to an externally reachable URI.
	async fn AsExternalURI(&self, URI: Url)
	-> Result<Url, Common::ErrorCommon>;

	/// Subscribes to `env.onDidChangeShell` for `ListenerHandle`.
	async fn OnDidChangeShell(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Environment::OnDidChangeShell".to_string(),
		})
	}

	/// Subscribes to `env.onDidChangeTelemetryEnabled` for `ListenerHandle`.
	async fn OnDidChangeTelemetryEnabled(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Environment::OnDidChangeTelemetryEnabled".to_string(),
		})
	}

	/// Subscribes to `env.onDidChangeLogLevel` for `ListenerHandle`.
	async fn OnDidChangeLogLevel(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Environment::OnDidChangeLogLevel".to_string(),
		})
	}

	/// Subscribes to `env.onDidChangeRemoteName` for `ListenerHandle`.
	async fn OnDidChangeRemoteName(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Environment::OnDidChangeRemoteName".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
