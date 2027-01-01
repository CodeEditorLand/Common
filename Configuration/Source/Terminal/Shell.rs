//! # Common::Terminal::Shell: one shell-family registry row
//!
//! ## Contract
//!
//! - `Row`: one upstream shell family (`PosixShellType`, `WindowsShellType` or
//!   `GeneralShellType`), its canonical `ID`, generated `Symbol`, upstream enum
//!   spelling, vanilla `TerminalShellType` numeric value (`extHostTypes.ts`)
//!   and TypeScript keys, the Land `TerminalShellType` DTO mapping, the profile
//!   name, the profile-name aliases Land resolves, PATH executable candidates
//!   (with the Windows override), the `COMSPEC`/Git Bash probes, the shell
//!   integration injection recipe and the upstream citation.
//! - `Family`: `Posix`, `Windows` or `General`.
//! - `LandType`: `Unknown`, `Bash`, `Fish`, `PowerShell` or `Zsh` - the values
//!   of `Common::Services::Surface::Terminal::ShellIntegration::DTO::TerminalShellType::DTOTerminalShellType`.
//! - `InjectionKind`: `ArgumentsAfter` (bash `--init-file`), `InitCommand`
//!   (fish `--init-command source`), `ZdotDirectory` (zsh temporary `ZDOTDIR`)
//!   or `PowerShell` (`-NoExit -Command . <script>`).
//!
//! ## Limits
//!
//! - Rows carry facts only; `Common::Terminal::Resolve` owns probing and
//!   `Common::Terminal::Table` owns lookup.

/// One shell family registry row.
#[derive(Clone, Copy, Debug)]
pub struct Row {
	/// Canonical shell family id (normalized executable stem).
	pub ID: &'static str,

	/// Generated Rust constant suffix (`Shell_<Symbol>`) and TypeScript
	/// symbol.
	pub Symbol: &'static str,

	/// Upstream enum variant spelling (`Sh`, `Bash`, `PowerShell`, ...).
	pub UpstreamName: &'static str,

	/// Upstream shell-family group.
	pub Family: Family,

	/// Vanilla `extHostTypes.TerminalShellType` numeric value when the shell
	/// is one of the 14 upstream values.
	pub VanillaValue: Option<u8>,

	/// Lowercase TypeScript keys (whitespace/separators stripped) that map to
	/// `VanillaValue` in the generated `TerminalShellTypeValues` table.
	pub VanillaKeys: &'static [&'static str],

	/// Land `TerminalShellType` DTO value for this shell family.
	pub LandType: LandType,

	/// Human-readable profile name used by platform-default resolution.
	pub ProfileName: &'static str,

	/// Lowercase profile-name aliases resolved by `ResolveNamedShell`.
	pub Aliases: &'static [&'static str],

	/// Executable candidates probed on non-Windows hosts (and Windows when no
	/// `WindowsExecutables` override is present).
	pub Executables: &'static [&'static str],

	/// Executable candidates probed on Windows instead of `Executables`.
	pub WindowsExecutables: &'static [&'static str],

	/// Environment variable consulted before PATH candidates (for example
	/// `COMSPEC` for Command Prompt).
	pub EnvironmentFirst: Option<&'static str>,

	/// Whether the Windows Git for Windows install locations are probed before
	/// PATH candidates (`Git Bash`).
	pub GitBashProbe: bool,

	/// Shell integration injection recipe, when Land supports one.
	pub Integration: Option<Integration>,

	/// Upstream citation.
	pub Upstream: &'static str,
}

/// Upstream shell-family group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
	/// `PosixShellType`.
	Posix,

	/// `WindowsShellType`.
	Windows,

	/// `GeneralShellType`.
	General,
}

/// Land `TerminalShellType` DTO mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandType {
	/// `Unknown`.
	Unknown,

	/// `Bash`.
	Bash,

	/// `Fish`.
	Fish,

	/// `PowerShell`.
	PowerShell,

	/// `Zsh`.
	Zsh,
}

/// How Land injects shell integration for a shell family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InjectionKind {
	/// Append `--init-file <script>` after the user's arguments (bash).
	ArgumentsAfter,

	/// Append `--init-command source "<script>"` (fish).
	InitCommand,

	/// Create a temporary `ZDOTDIR` with a `.zshrc` that sources the script
	/// (zsh).
	ZdotDirectory,

	/// Append `-NoExit -Command . "<script>"` (PowerShell).
	PowerShell,
}

/// One shell integration injection recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Integration {
	/// Bundled script file name under `scripts/shell-integration`.
	pub Script: &'static str,

	/// Injection mechanism.
	pub Kind: InjectionKind,
}
