//! # Authentication: the authentication-provider and session contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   `authentication` namespace surface: `GetSession`, `GetAccounts`,
//!   `RegisterAuthenticationProvider`, `UnregisterAuthenticationProvider`,
//!   `CreateSession`, `RemoveSession` and `ValidateToken`.
//! - `GetSessions`, the `OnDidChangeSessions` subscription and the
//!   challenge/dynamic-provider methods (`GetSessionsFromChallenges`,
//!   `CreateSessionFromChallenges`, `RegisterDynamicAuthProvider`,
//!   `RegisterXaaAuthProvider`, `OnDidChangeDynamicAuthProviderTokens`) are
//!   provided methods with honest empty/`NotImplemented` defaults.
//! - `MUST` answer `Ok(None)` when no session exists and `Err(Common::Enum)`
//!   only for a host failure (mechanism: `Result<Option<_>, Common::Enum>`).
//! - `MUST` identify a session by the host's session identifier and a provider
//!   by its provider identifier (mechanism: `GetSession` and `RemoveSession`
//!   parameter types).
//! - Refuses a failed authentication operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Mountain's `Environment::AuthenticationProvider` overrides the
//!   `GetSessions`, `OnDidChangeSessions` and challenge/dynamic-provider
//!   defaults (and implements the session lifecycle) over the authentication
//!   provider/session registries and the ext-host reverse routes; the defaults
//!   above remain the contract for an environment without that provider.
//! - Renderer-attached ownership: the stock workbench
//!   `MainThreadAuthentication` and `IAuthenticationService` own provider
//!   registration and session lifecycle; Mountain's `AuthenticationProvider` is
//!   the fallback used when the renderer cannot reply. The four `auth:*`
//!   provider-relay wires (`auth:getSessions`, `auth:createSession`,
//!   `auth:removeSession`, `auth:validateToken`) are served natively by
//!   Mountain through this trait (`Authentication::Wire`); no auth wire is
//!   forwarded to Cocoon (Cocoon has no `auth:*` route).
//! - Built-in providers: only the shipped built-ins register providers;
//!   `github-authentication` ships (GitHub device-code/PAT flow for the
//!   `fiddee` URI scheme) and `microsoft-authentication` ships with its pinned
//!   Azure MSAL closure (`@azure/ms-rest-azure-env@2.0.0`,
//!   `@azure/msal-node@5.4.3`, `@azure/msal-node-extensions@5.3.2`,
//!   `@azure/msal-node-runtime@0.20.1`, the upstream no-op keytar mock and the
//!   installed `@vscode/extension-telemetry@0.9.9` / `vscode-tas-client@0.3.3`
//!   closure) and registers the `microsoft` and `microsoft-sovereign-cloud`
//!   authentication providers with the
//!   `microsoft-authentication.implementation` setting (`msal` or
//!   `msal-no-broker`). `copilot` stays withheld (proprietary bundled build; no
//!   `defaultChatAgent`), so no Copilot chat extension is advertised.
//! - Does not own the OAuth flow, token refresh or credential storage: the
//!   extension host and the host's secret storage own them. The browser
//!   workbench receives the native keyring-backed `ISecretStorageProvider`
//!   through the workbench construction options (`secretStorageProvider`,
//!   installed by `Sky::Bridge::Function::InstallSecretStorageProvider` and
//!   rewritten by `Rest::Rewrite::Resource::SecretStorage`), so
//!   `BrowserSecretStorageService` delegates get/set/delete/keys to Mountain's
//!   `secrets:workbench` channel and `Common::Secret::Provider::Trait`
//!   (workbench secret namespace); authentication sessions persist across
//!   restart in the OS keyring and `onDidChangeSecret` fires on set/delete.
//! - Does not deliver event payloads itself: `OnDidChangeSessions` records a
//!   listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and
//!   session-change notifications cross the Sky event channel and the extension
//!   host proxy out-of-band.
//! - Does not validate tokens beyond the host's `ValidateToken` answer.

/// Data transfer objects for the authentication surface.
#[path = "Authentication/DTO.rs"]
pub mod DTO;

/// The `authentication` namespace contract for an environment component:
/// provider registration, session lookup and session lifecycle.
#[async_trait]
pub trait ContractAuthentication:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Returns the session for `ProviderID`, or `None` when none exists.
	async fn GetSession(
		&self,

		ProviderID: String,

		Scopes: Vec<String>,

		Options: Option<Value>,
	) -> Result<Option<Value>, Common::ErrorCommon>;

	/// Returns every account for `ProviderID`.
	async fn GetAccounts(
		&self,

		ProviderID: String,
	) -> Result<Vec<Value>, Common::ErrorCommon>;

	/// Registers an authentication provider for `ProviderID`.
	async fn RegisterAuthenticationProvider(
		&self,

		ProviderID: String,

		Label: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Common::ErrorCommon>;

	/// Removes the authentication provider registered for `ProviderID`.
	async fn UnregisterAuthenticationProvider(
		&self,

		ProviderID: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Creates a new session for `ProviderID` and returns a
	/// `DTO::Session::AuthenticationSession::SessionAuthenticationSession`
	/// value. `Options` is forwarded to the provider (an object or `None`).
	async fn CreateSession(
		&self,

		ProviderID: String,

		Scopes: Vec<String>,

		Options: Option<Value>,
	) -> Result<Value, Common::ErrorCommon>;

	/// Removes the session identified by `SessionID` from `ProviderID`.
	async fn RemoveSession(
		&self,

		ProviderID: String,

		SessionID: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Validates `Token` for `ProviderID` and returns the host's verdict as
	/// an opaque value.
	async fn ValidateToken(
		&self,

		ProviderID: String,

		Token: String,
	) -> Result<Value, Common::ErrorCommon>;

	/// Returns every session for `ProviderID` matching `Scopes`.
	async fn GetSessions(
		&self,

		ProviderID: String,

		Scopes: Vec<String>,

		Options: Option<Value>,
	) -> Result<
		Vec<DTO::Session::AuthenticationSession::SessionAuthenticationSession>,
		Common::ErrorCommon,
	> {
		let _ = (ProviderID, Scopes, Options);

		Ok(Vec::new())
	}

	/// Subscribes to `authentication.onDidChangeSessions` for
	/// `ListenerHandle`.
	async fn OnDidChangeSessions(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Authentication::OnDidChangeSessions".to_string(),
		})
	}

	/// Returns every session for `ProviderID` matching the challenge
	/// `Constraint` and `Options`.
	async fn GetSessionsFromChallenges(
		&self,

		ProviderID: String,

		Constraint: Value,

		Options: Option<Value>,
	) -> Result<Vec<Value>, Common::ErrorCommon> {
		let _ = (ProviderID, Constraint, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Authentication::GetSessionsFromChallenges"
				.to_string(),
		})
	}

	/// Creates a session from the challenge `Constraint` and `Options`.
	async fn CreateSessionFromChallenges(
		&self,

		ProviderID: String,

		Constraint: Value,

		Options: Option<Value>,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = (ProviderID, Constraint, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Authentication::CreateSessionFromChallenges"
				.to_string(),
		})
	}

	/// Registers a dynamic authentication provider with `Details`.
	async fn RegisterDynamicAuthProvider(
		&self,

		ProviderID: String,

		Details: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderID, Details);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Authentication::RegisterDynamicAuthProvider"
				.to_string(),
		})
	}

	/// Registers an XAA authentication provider with `Details`.
	async fn RegisterXaaAuthProvider(
		&self,

		Details: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = Details;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Authentication::RegisterXaaAuthProvider".to_string(),
		})
	}

	/// Delivers updated dynamic-provider tokens.
	async fn OnDidChangeDynamicAuthProviderTokens(
		&self,

		ProviderID: String,

		ClientID: Option<String>,

		Tokens: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderID, ClientID, Tokens);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Authentication::OnDidChangeDynamicAuthProviderTokens"
				.to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
