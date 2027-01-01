//! # Terminal::Provider: the integrated-terminal contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the host
//!   operations: `CreateTerminal`, `SendTextToTerminal`, `DisposeTerminal`,
//!   `ShowTerminal`, `HideTerminal`, `GetTerminalProcessID` and
//!   `ResizeTerminal`.
//! - `RegisterTerminalProfileProvider`, `RegisterTerminalLinkProvider`,
//!   `RegisterTerminalQuickFixProvider` and
//!   `RegisterTerminalCompletionProvider` default to an honest
//!   `Common::Enum::NotImplemented` refusal so an implementation that does not
//!   wire the provider families still satisfies the contract.
//! - `MUST` return `Common::Enum` on failure from every operation (mechanism:
//!   `Result<_, Common::Enum>`).
//!
//! ## Limits
//!
//! - Does not name a concrete shell or PTY backend: the contract names the
//!   terminal, not the binary.
//! - Does not mint `TerminalID`; it is the handle the host returned.
//! - Does not define terminal event subscriptions: `window.onDid*Terminal`
//!   lives on the `Window` contract, records its handle in the reserved
//!   `SubscriptionProvider` registry (bookkeeping only), and terminal events
//!   are delivered out-of-band through Cocoon `$acceptTerminal*` notifications
//!   and `sky://terminal/*` channels.
//!
//! Because: a terminal is a native PTY owned by the host; one contract is the
//! seam, so the UI never learns which PTY backend runs.

/// An abstract service contract for an environment component that can manage
/// integrated terminal processes.
///
/// Implemented by `MountainEnvironment` and responsible for spawning and
/// managing native pseudo-terminal (PTY) processes, handling their I/O, and
/// managing their lifecycle.
#[async_trait]
pub trait TerminalProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Creates a new terminal instance with the given options.
	///
	/// # Parameters
	/// * `OptionsValue`: A `serde_json::Value` DTO representing
	///   `TerminalOptions`, which can specify the name, shell path, arguments,
	///   etc. Native launches fold the workbench `localPty:createProcess`
	///   options into it: `shellIntegrationNonce` is the renderer's
	///   `options.shellIntegration.nonce` (reused as `VSCODE_NONCE` so the
	///   stock `ShellIntegrationAddon` trusts OSC 633 reports) and
	///   `shellIntegrationEnabled` is `options.shellIntegration.enabled`
	///   (`false` skips shell-integration script injection).
	///
	/// # Returns
	/// A `Result` containing a JSON `Value` with details of the created
	/// terminal (e.g., its ID and process ID), or a `Error::Common::Enum` on
	/// failure.
	async fn CreateTerminal(
		&self,

		OptionsValue: Value,
	) -> Result<Value, Common::ErrorCommon>;

	/// Sends a string of text as input to a specific terminal instance's
	/// underlying pseudo-terminal process.
	///
	/// # Parameters
	/// * `TerminalID`: The unique identifier of the target terminal.
	/// * `Text`: The text to send to the terminal's standard input.
	async fn SendTextToTerminal(
		&self,

		TerminalID: u64,

		Text: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Disposes of a specific terminal instance. This involves terminating the
	/// underlying shell process and cleaning up any associated resources.
	///
	/// # Parameters
	/// * `TerminalID`: The unique identifier of the terminal to dispose of.
	async fn DisposeTerminal(
		&self,

		TerminalID: u64,
	) -> Result<(), Common::ErrorCommon>;

	/// Shows a terminal in the UI, optionally giving it focus.
	///
	/// # Parameters
	/// * `TerminalID`: The unique identifier of the terminal to show.
	/// * `PreserveFocus`: If `true`, the terminal panel is revealed but focus
	///   is not given to it.
	async fn ShowTerminal(
		&self,

		TerminalID: u64,

		PreserveFocus: bool,
	) -> Result<(), Common::ErrorCommon>;

	/// Hides the terminal panel if the specified terminal is active.
	///
	/// # Parameters
	/// * `TerminalID`: The unique identifier of the terminal to hide.
	async fn HideTerminal(
		&self,

		TerminalID: u64,
	) -> Result<(), Common::ErrorCommon>;

	/// Gets the process ID (PID) of the underlying shell process for a
	/// terminal.
	///
	/// # Parameters
	/// * `TerminalID`: The unique identifier of the terminal to query.
	/// # Returns
	/// An `Option<u32>` with the PID if the process is running, or `None`.
	async fn GetTerminalProcessID(
		&self,

		TerminalID: u64,
	) -> Result<Option<u32>, Common::ErrorCommon>;

	/// Resizes the PTY backing a terminal to the given column/row count. The
	/// shell process receives SIGWINCH (POSIX) or the equivalent on Windows,
	/// so line-editing utilities like readline/shells pick up the new size.
	///
	/// # Parameters
	/// * `TerminalID`: The unique identifier of the terminal to resize.
	/// * `Columns`:   Desired column count (≥ 1).
	/// * `Rows`:      Desired row count (≥ 1).
	async fn ResizeTerminal(
		&self,

		TerminalID: u64,

		Columns: u16,

		Rows: u16,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers a terminal profile provider.
	async fn RegisterTerminalProfileProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Terminal::RegisterTerminalProfileProvider"
				.to_string(),
		})
	}

	/// Registers a terminal link provider.
	async fn RegisterTerminalLinkProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Terminal::RegisterTerminalLinkProvider".to_string(),
		})
	}

	/// Registers a terminal quick-fix provider.
	async fn RegisterTerminalQuickFixProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Terminal::RegisterTerminalQuickFixProvider"
				.to_string(),
		})
	}

	/// Registers a terminal completion provider.
	async fn RegisterTerminalCompletionProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Terminal::RegisterTerminalCompletionProvider"
				.to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
