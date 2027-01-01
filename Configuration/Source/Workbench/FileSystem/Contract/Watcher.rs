//! # FileSystem::Watcher: the recursive-watch contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `RegisterWatcher(&self, Handle: String, Root: PathBuf, IsRecursive: bool,
//!   Pattern: Option<String>) -> Result<(), Common::Enum>` and
//!   `UnregisterWatcher(&self, Handle: String) -> Result<(), Common::Enum>`.
//! - `MUST` echo the caller's `Handle` in every emitted event so the host can
//!   route events to the right subscriber (mechanism: `Handle: String` passed
//!   through).
//! - Refuses a failed operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not compile `Pattern`, deliver events or decide which paths match;
//!   implementations own the watcher and its error. An unknown handle on
//!   `UnregisterWatcher` is documented to resolve to `Ok(())`; the contract
//!   does not enforce it.

/// An abstract service contract for registering and cancelling recursive
/// filesystem watchers.
#[async_trait]
pub trait ContractWatcher:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Registers a new watcher.
	///
	/// `Handle` is a caller-supplied identifier (e.g. `"watcher:7"`) that must
	/// be echoed back in every emitted event. When `Pattern` is present, events
	/// whose path does not match the compiled pattern are dropped before
	/// crossing the IPC boundary.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the registration.
	async fn RegisterWatcher(
		&self,

		Handle: String,

		Root: PathBuf,

		IsRecursive: bool,

		Pattern: Option<String>,
	) -> Result<(), Common::ErrorCommon>;

	/// Cancels a watcher registered with `RegisterWatcher`.
	///
	/// Unknown handles resolve to `Ok(())` so callers may safely call
	/// `dispose()` without tracking registration state.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the cancellation.
	async fn UnregisterWatcher(
		&self,

		Handle: String,
	) -> Result<(), Common::ErrorCommon>;
}

/// A single watch event emitted from the underlying notifier.
pub mod Event;

/// The kind of event a watcher observed.
pub mod EventKind;

use std::path::PathBuf;

use async_trait::async_trait;

use crate::{Environment, Error::Common};
