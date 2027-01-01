//! # Authentication::DTO: authentication session data transfer objects
//!
//! ## Contract
//!
//! - `Session::AuthenticationSession::SessionAuthenticationSession`,
//!   `Account::AuthenticationAccount::AccountAuthenticationAccount`,
//!   `Account::AuthenticationProviderOptions::AccountAuthenticationProviderOptions` and
//!   `Session::AuthenticationSessionOptions::SessionAuthenticationSessionOptions`: serializable shapes for
//!   the `authentication` namespace, fields serialised `camelCase`.
//! - `Session::AuthenticationSessionChangeEvent::SessionAuthenticationSessionChangeEvent`: the added, removed
//!   and changed sessions of one `authentication.onDidChangeSessions`
//!   notification.
//! - `MUST` keep `Scopes` as the scope strings the provider granted (mechanism:
//!   `Vec<String>` field).
//! - `MUST` keep `AccessToken` out of any display or log surface: the DTO is a
//!   wire carrier, never a presentation shape (mechanism: field documentation
//!   and consumer obligation).
//!
//! ## Limits
//!
//! - Does not validate scopes or tokens: the provider owns their meaning.
//! - Does not model the `AuthenticationProvider` callbacks (`getSessions`,
//!   `createSession`, `removeSession`); the extension host invokes them through
//!   the reverse bridge.

/// authentication account and provider-option DTOs
#[path = "DTO/Account.rs"]
pub mod Account;

/// authentication session, option and change-event DTOs
#[path = "DTO/Session.rs"]
pub mod Session;
