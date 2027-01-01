//! # Terminal::ShellIntegration: the terminal shell-integration contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   shell-integration surface: `RegisterShellIntegration`,
//!   `GetShellIntegration`, `ExecuteCommand` and `GetShellType`.
//! - `MUST` identify a terminal by the host's `TerminalID` (mechanism: shared
//!   `u64` parameter type).
//! - `MUST` return `Ok(None)` when a terminal has no active shell integration
//!   (mechanism: `Result<Option<_>, Common::Enum>`).
//! - Refuses a failed shell-integration operation with `Common::Enum`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not inject shell scripts or parse OSC 633 sequences: the terminal
//!   host owns shell integration injection.
//! - Does not model `onDidChangeTerminalShellIntegration`,
//!   `onDidStartTerminalShellExecution` or `onDidEndTerminalShellExecution`;
//!   those cross the Sky event channel and the `localPty:shellExecution*`
//!   wires.
//! - Does not stream command output: output crosses the terminal data channel.
//! - Host implementation: Mountain's `Environment/OrphanProvider.rs` tracks
//!   registrations in a process-local map, reports the terminal's cwd and shell
//!   type from the terminal state, and writes `ExecuteCommand` into the
//!   terminal's PTY input channel.

/// Data transfer objects for terminal shell integration.
pub mod DTO;

/// The terminal shell-integration contract for an environment component.
#[async_trait]
pub trait TerminalShellIntegrationTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Registers a shell-integration provider for `TerminalID`.
	async fn RegisterShellIntegration(
		&self,

		TerminalID: u64,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns the shell-integration state for `TerminalID`, or `None`.
	async fn GetShellIntegration(
		&self,

		TerminalID: u64,
	) -> Result<Option<Value>, Common::ErrorCommon>;

	/// Executes `CommandLine` in `TerminalID` through its shell integration.
	async fn ExecuteCommand(
		&self,

		TerminalID: u64,

		CommandLine: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns the shell type for `TerminalID`, or `None` when unknown.
	async fn GetShellType(
		&self,

		TerminalID: u64,
	) -> Result<
		Option<DTO::TerminalShellType::DTOTerminalShellType>,
		Common::ErrorCommon,
	>;
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
