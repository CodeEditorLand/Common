//! # Common::Terminal::OSC: one terminal OSC handler row
//!
//! ## Contract
//!
//! - `Row`: one OSC shell-integration sequence from the pinned upstream
//!   `shellIntegrationAddon.ts`: protocol (`FinalTerm` 133, `VSCode` 633,
//!   `ITerm` 1337, `SetCWD` 7, `SetWindowsFriendlyCWD` 9), `Ps`, upstream
//!   `Code`, Land parser `LandCode` (identical except the upstream `EnvJson`
//!   sequence Land matches as `EnvJSON`), generated `Symbol`, `Action`,
//!   upstream `Format`, Land `LandFormat` when it differs, `Nonce` policy,
//!   whether Land's Sky relay currently parses the sequence (`Handled`) and the
//!   upstream citation.
//! - `Protocol`, `Action`, `Nonce`: the closed vocabularies of the row.
//!
//! ## Limits
//!
//! - `Handled` records Land's current Sky OSC relay
//!   (`InstallProgressTerminalWorkSpace.ts`); unhandled rows are upstream facts
//!   kept for future consumers and do not claim runtime parsing.

/// One terminal OSC handler row.
#[derive(Clone, Copy, Debug)]
pub struct Row {
	/// Upstream protocol family.
	pub Protocol: Protocol,

	/// OSC numeric parameter (`Ps`).
	pub Ps: u16,

	/// Upstream sequence code token (`A`, `EnvJson`, `SetMark`, ...; empty for
	/// `SetCWD`/`SetWindowsFriendlyCWD`).
	pub Code: &'static str,

	/// Code token Land's parser expects (identical to `Code` except
	/// `EnvJson` -> `EnvJSON`).
	pub LandCode: &'static str,

	/// Generated Rust constant suffix (`OSC_<Symbol>`).
	pub Symbol: &'static str,

	/// Semantic action.
	pub Action: Action,

	/// Upstream sequence format.
	pub Format: &'static str,

	/// Land sequence format when it differs from `Format` (empty when
	/// identical).
	pub LandFormat: &'static str,

	/// Nonce policy for the sequence.
	pub Nonce: Nonce,

	/// Whether Land's Sky OSC relay parses this sequence.
	pub Handled: bool,

	/// Upstream citation.
	pub Upstream: &'static str,
}

/// Upstream OSC protocol family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
	/// FinalTerm sequences (`OSC 133`).
	FinalTerm,

	/// VS Code-specific sequences (`OSC 633`).
	VSCode,

	/// iTerm sequences (`OSC 1337`).
	ITerm,

	/// `OSC 7 ; scheme://cwd ST`.
	SetCWD,

	/// `OSC 9 ; 9 ; <cwd> ST`.
	SetWindowsFriendlyCWD,
}

/// Semantic action of an OSC sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
	/// Prompt start (`A`).
	PromptStart,

	/// Command start (`B`).
	CommandStart,

	/// Command executed / output begins (`C`).
	CommandExecuted,

	/// Command finished (`D`).
	CommandFinished,

	/// Explicit command line (`E`).
	CommandLine,

	/// Line-continuation start (`F`).
	ContinuationStart,

	/// Line-continuation end (`G`).
	ContinuationEnd,

	/// Right-prompt start (`H`).
	RightPromptStart,

	/// Right-prompt end (`I`).
	RightPromptEnd,

	/// Arbitrary property (`P`).
	Property,

	/// Buffer mark (`SetMark`).
	SetMark,

	/// Full shell environment report (`EnvJson`).
	EnvironmentJSON,

	/// Single environment deletion (`EnvSingleDelete`).
	EnvironmentDelete,

	/// Single environment batch start (`EnvSingleStart`).
	EnvironmentStart,

	/// Single environment entry (`EnvSingleEntry`).
	EnvironmentEntry,

	/// Single environment batch end (`EnvSingleEnd`).
	EnvironmentEnd,

	/// Current working directory report.
	CurrentDirectory,

	/// Windows-friendly current directory report.
	SetWindowsFriendlyCWD,
}

/// Nonce policy for an OSC sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nonce {
	/// No nonce is carried.
	None,

	/// Nonce is optional.
	Optional,

	/// Nonce is mandatory for trust.
	Required,
}
