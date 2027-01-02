//! # Common::Terminal::Profile: one named terminal profile row
//!
//! ## Contract
//!
//! - `Row`: a named profile preset from the pinned upstream auto-detection
//!   tables (`PowerShell`, `Windows PowerShell`, `Git Bash`, `Command Prompt`,
//!   `Cygwin`, `bash (MSYS2)`, `Cmder`, `WSL`, and the Unix `/etc/shells`
//!   profiles `bash`, `zsh`, `fish`, `sh`) with its platform, source kind,
//!   shell family, executable candidates, default arguments, environment,
//!   auto-detection flag and upstream citation.
//! - `Source`: `PowerShell`, `GitBash`, `Path`, `UnixShells` or `Wsl`.
//!
//! ## Limits
//!
//! - Rows describe profiles Land may resolve; runtime configuration entries
//!   from `terminal.integrated.profiles.<platform>` still override them through
//!   `Common::Terminal::Resolve::ProfileEntry`.

/// One named terminal profile row.
#[derive(Clone, Copy, Debug)]
pub struct Row {
	/// Profile name (`PowerShell`, `Git Bash`, `bash`, ...).
	pub Name: &'static str,

	/// Generated Rust constant suffix (`Profile_<Symbol>`).
	pub Symbol: &'static str,

	/// Platform the profile is detected on.
	pub Platform: super::Platform::TerminalPlatformEnumType,

	/// How upstream derives the executable paths.
	pub Source: Source,

	/// Shell family id from `Common::Terminal::Table::Shell::Rows::Const`.
	pub Shell: &'static str,

	/// Executable names probed on PATH for platform-default resolution.
	pub Executables: &'static [&'static str],

	/// Default arguments upstream passes for the profile.
	pub Args: &'static [&'static str],

	/// Default environment upstream mixes for the profile.
	pub Environment: &'static [(&'static str, &'static str)],

	/// Whether upstream marks the profile auto-detected.
	pub AutoDetected: bool,

	/// Upstream citation.
	pub Upstream: &'static str,
}

/// How upstream derives the profile's executable paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
	/// Enumerated PowerShell installations (`ProfileSource.Pwsh`).
	PowerShell,

	/// Git for Windows install locations (`ProfileSource.GitBash`).
	GitBash,

	/// An explicit or template path.
	Path,

	/// `/etc/shells` entries.
	UnixShells,

	/// `wsl.exe -l -q` distributions.
	Wsl,
}
