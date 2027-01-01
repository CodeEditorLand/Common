//! # Progress: the progress-reporting contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   `window.withProgress` / `Progress` surface: `BeginProgress`,
//!   `ReportProgress` and `EndProgress`.
//! - `MUST` return the host-assigned progress handle from `BeginProgress`
//!   (mechanism: `Result<u32, _>`).
//! - `MUST` answer `Ok(())` for an idempotent report or end and
//!   `Err(Common::Enum)` only for a host failure (mechanism: `Result`).
//! - Refuses a failed progress operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not render the progress notification or cancel the task: the host and
//!   `Sky` own rendering and cancellation.
//! - Does not model `Progress` task callbacks (`report`, `onCancellation`) as
//!   trait methods; the extension host invokes them through the reverse bridge.
//! - Does not replace the `progress:*` IPC wires or `sky://progress/*` events;
//!   those carry the same operations across the Wind boundary.
//! - Host implementation: Mountain's `Environment/OrphanProvider.rs` keeps
//!   reports in a process-local map keyed by handle and mirrors them to Sky
//!   (`sky://progress/start`, `sky://notification/progress-update`,
//!   `sky://notification/progress-end`).

/// Data transfer objects for the progress surface.
pub mod DTO;

/// The progress-reporting contract for an environment component.
#[async_trait]
pub trait WorkbenchProgress:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Begins a progress operation and returns its handle.
	async fn BeginProgress(
		&self,

		Location: DTO::ProgressLocation::DTOProgressLocation,

		Options: Value,
	) -> Result<u32, Common::ErrorCommon>;

	/// Reports progress for the operation identified by `Handle`.
	async fn ReportProgress(
		&self,

		Handle: u32,

		Value: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Ends the progress operation identified by `Handle`.
	async fn EndProgress(&self, Handle: u32)
	-> Result<(), Common::ErrorCommon>;
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
