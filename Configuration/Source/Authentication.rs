//! # Authentication: the authentication-provider and session contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `authentication`
//!   namespace surface: `GetSession`, `GetAccounts`, `RegisterAuthenticationProvider`,
//!   `UnregisterAuthenticationProvider`, `CreateSession`, `RemoveSession` and
//!   `ValidateToken`.
//! - `GetSessions` and the `OnDidChangeSessions` subscription are provided
//!   methods with honest empty/`NotImplemented` defaults.
//! - `MUST` answer `Ok(None)` when no session exists and `Err(Common::Enum)`
//!   only for a host failure (mechanism: `Result<Option<_>, Common::Enum>`).
//! - `MUST` identify a session by the host's session identifier and a
//!   provider by its provider identifier (mechanism: `GetSession` and
//!   `RemoveSession` parameter types).
//! - Refuses a failed authentication operation with `Common::Enum`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not own the OAuth flow, token refresh or credential storage: the
//!   extension host and the host's secret storage own them.
//! - Does not deliver event payloads itself: `OnDidChangeSessions` records a
//!   listener handle and session-change notifications cross the Sky event
//!   channel and the extension host proxy.
//! - Does not validate tokens beyond the host's `ValidateToken` answer.

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};

/// Data transfer objects for the authentication surface.
pub mod DTO;

/// The `authentication` namespace contract for an environment component:
/// provider registration, session lookup and session lifecycle.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Returns the session for `ProviderID`, or `None` when none exists.
	async fn GetSession(
		&self,

		ProviderID:String,

		Scopes:Vec<String>,

		Options:Option<Value>,
	) -> Result<Option<Value>, Common::Enum>;

	/// Returns every account for `ProviderID`.
	async fn GetAccounts(
		&self,

		ProviderID:String,
	) -> Result<Vec<Value>, Common::Enum>;

	/// Registers an authentication provider for `ProviderID`.
	async fn RegisterAuthenticationProvider(
		&self,

		ProviderID:String,

		Label:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Common::Enum>;

	/// Removes the authentication provider registered for `ProviderID`.
	async fn UnregisterAuthenticationProvider(
		&self,

		ProviderID:String,
	) -> Result<(), Common::Enum>;

	/// Creates a new session for `ProviderID` and returns a
	/// `DTO::AuthenticationSession` value.
	async fn CreateSession(
		&self,

		ProviderID:String,

		Scopes:Vec<String>,
	) -> Result<Value, Common::Enum>;

	/// Removes the session identified by `SessionID` from `ProviderID`.
	async fn RemoveSession(
		&self,

		ProviderID:String,

		SessionID:String,
	) -> Result<(), Common::Enum>;

	/// Validates `Token` for `ProviderID` and returns the host's verdict as
	/// an opaque value.
	async fn ValidateToken(
		&self,

		ProviderID:String,

		Token:String,
	) -> Result<Value, Common::Enum>;

	/// Returns every session for `ProviderID` matching `Scopes`.
	async fn GetSessions(
		&self,

		ProviderID:String,

		Scopes:Vec<String>,

		Options:Option<Value>,
	) -> Result<Vec<DTO::AuthenticationSession>, Common::Enum> {
		let _ = (ProviderID, Scopes, Options);

		Ok(Vec::new())
	}

	/// Subscribes to `authentication.onDidChangeSessions` for
	/// `ListenerHandle`.
	async fn OnDidChangeSessions(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Authentication::OnDidChangeSessions".to_string(),
		})
	}
}
