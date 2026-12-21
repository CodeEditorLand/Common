//! # Common::Probe::Terminal: the terminal shell and profile policy tables
//!
//! ## Contract
//!
//! - `ComSpecVariable`, `TerminalVariable`, `ShellVariable`: the environment
//!   variables naming the Windows external terminal, the Linux external
//!   terminal and the Unix default shell.
//! - `DefaultWindowsCommand`, `DefaultLinuxCommand`, `ITermApp`, `TerminalApp`,
//!   `ITermProbes`: the external-terminal fallbacks and macOS bundle names and
//!   `/Applications` probe paths.
//! - `UnixShells`: the Unix profile discovery paths in probe order;
//!   `UnixFallbackShells` and `UnixShellFallback`: the default-shell search
//!   order and final fallback; `ShellsFile`: the `/etc/shells` path.
//! - `WindowsShells:&[WindowsShell]`: the Windows profile rows (name, env root,
//!   path suffix, args) in probe order; `WindowsPath(Row)` resolves a row's
//!   path with each root's env fallback, `WindowsPathWithFallback(Row,
//!   Fallback)` resolves it with a caller-supplied fallback.
//! - `MUST` every terminal handler read these tables, never re-list a shell
//!   path, bundle name or environment variable (mechanism: constants and
//!   `WindowsShells`).
//!
//! ## Limits
//!
//! - Does not check existence or executability; handlers probe the paths.
//! - Upstream VS Code shell/profile knowledge; candidate for a Rest fact later,
//!   owned here until then.
//!
//! Because: Mountain's ExternalTerminal and LocalPTY handlers carried these
//! literals by hand; one shared table keeps their copies from drifting.

/// `$COMSPEC` variable naming the Windows external terminal.
pub const ComSpecVariable:&str = "COMSPEC";

/// `$TERMINAL` variable naming the Linux external terminal.
pub const TerminalVariable:&str = "TERMINAL";

/// `$SHELL` variable naming the Unix default shell.
pub const ShellVariable:&str = "SHELL";

/// Windows external-terminal default when `COMSPEC` is unset or blank.
pub const DefaultWindowsCommand:&str = "cmd.exe";

/// Linux external-terminal default when `TERMINAL` is unset or blank.
pub const DefaultLinuxCommand:&str = "/usr/bin/x-terminal-emulator";

/// macOS app bundle name for iTerm.
pub const ITermApp:&str = "iTerm.app";

/// macOS app bundle name for Terminal.
pub const TerminalApp:&str = "Terminal.app";

/// macOS `/Applications` probes for an installed iTerm bundle.
pub const ITermProbes:&[&str] =
	&["/Applications/iTerm.app", "/Applications/iTerm2.app"];

/// The Unix shell paths `LocalPTYGetProfiles` probes, in order.
pub const UnixShells:&[&str] = &[
	"/bin/zsh",
	"/bin/bash",
	"/bin/sh",
	"/usr/bin/zsh",
	"/usr/bin/bash",
	"/usr/bin/fish",
	"/usr/local/bin/fish",
	"/usr/local/bin/zsh",
	"/usr/local/bin/bash",
	"/bin/dash",
	"/usr/bin/ksh",
	"/usr/bin/tcsh",
	"/bin/csh",
	"/usr/bin/pwsh",
	"/usr/local/bin/pwsh",
];

/// The Unix default-shell search order when `$SHELL` is unset.
pub const UnixFallbackShells:&[&str] = &["/bin/zsh", "/bin/bash", "/bin/sh"];

/// The final Unix default-shell fallback and unset-`$SHELL` profile default.
pub const UnixShellFallback:&str = "/bin/sh";

/// The system shell list read by `LocalPTYGetProfiles`.
pub const ShellsFile:&str = "/etc/shells";

/// `%SystemRoot%` variable.
pub const SystemRootVariable:&str = "SystemRoot";

/// `%SystemRoot%` fallback when the variable is unset.
pub const SystemRootFallback:&str = "C:\\Windows";

/// `%ProgramFiles%` variable.
pub const ProgramFilesVariable:&str = "ProgramFiles";

/// `%ProgramFiles%` fallback when the variable is unset.
pub const ProgramFilesFallback:&str = "C:\\Program Files";

/// `%LOCALAPPDATA%` variable.
pub const LocalAppDataVariable:&str = "LOCALAPPDATA";

/// `%LOCALAPPDATA%` fallback when the variable is unset.
pub const LocalAppDataFallback:&str = "C:\\Users\\User\\AppData\\Local";

/// How a Windows shell row's path is anchored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsRoot {
	/// `%SystemRoot%`.
	SystemRoot,

	/// `%ProgramFiles%`.
	ProgramFiles,

	/// `%LOCALAPPDATA%`.
	LocalAppData,

	/// Absolute path, no environment root.
	Absolute,
}

/// One Windows terminal profile row.
#[derive(Debug, Clone, Copy)]
pub struct WindowsShell {
	/// Profile display name.
	pub Name:&'static str,

	/// Environment root the path is joined to, or `Absolute`.
	pub Root:WindowsRoot,

	/// Path suffix joined to the root, or the absolute path.
	pub Path:&'static str,

	/// Arguments passed to the shell.
	pub Args:&'static [&'static str],
}

/// Profile name for Windows PowerShell.
pub const PowerShell:&str = "PowerShell";

/// Profile name for PowerShell 7.
pub const PowerShell7:&str = "PowerShell 7";

/// Profile name for Command Prompt.
pub const CommandPrompt:&str = "Command Prompt";

/// Profile name for system Git Bash.
pub const GitBash:&str = "Git Bash";

/// Profile name for user Git Bash.
pub const GitBashUser:&str = "Git Bash (User)";

/// Profile name for WSL.
pub const WSL:&str = "WSL";

/// Profile name for MSYS2.
pub const MSYS2:&str = "MSYS2";

/// Profile name for Cygwin.
pub const Cygwin:&str = "Cygwin";

/// Windows PowerShell profile row.
pub const PowerShellRow:WindowsShell = WindowsShell {
	Name:PowerShell,

	Root:WindowsRoot::SystemRoot,

	Path:"\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",

	Args:&["-NoLogo"],
};

/// PowerShell 7 profile row.
pub const PowerShell7Row:WindowsShell = WindowsShell {
	Name:PowerShell7,

	Root:WindowsRoot::ProgramFiles,

	Path:"\\PowerShell\\7\\pwsh.exe",

	Args:&["-NoLogo"],
};

/// Command Prompt profile row.
pub const CommandPromptRow:WindowsShell = WindowsShell {
	Name:CommandPrompt,

	Root:WindowsRoot::SystemRoot,

	Path:"\\System32\\cmd.exe",

	Args:&[],
};

/// System Git Bash profile row.
pub const GitBashRow:WindowsShell = WindowsShell {
	Name:GitBash,

	Root:WindowsRoot::ProgramFiles,

	Path:"\\Git\\bin\\bash.exe",

	Args:&["--login", "-i"],
};

/// User Git Bash profile row.
pub const GitBashUserRow:WindowsShell = WindowsShell {
	Name:GitBashUser,

	Root:WindowsRoot::LocalAppData,

	Path:"\\Programs\\Git\\bin\\bash.exe",

	Args:&["--login", "-i"],
};

/// WSL profile row.
pub const WSLRow:WindowsShell = WindowsShell {
	Name:WSL,

	Root:WindowsRoot::SystemRoot,

	Path:"\\System32\\wsl.exe",

	Args:&[],
};

/// MSYS2 profile row.
pub const MSYS2Row:WindowsShell = WindowsShell {
	Name:MSYS2,

	Root:WindowsRoot::Absolute,

	Path:"C:\\msys64\\usr\\bin\\bash.exe",

	Args:&["--login", "-i"],
};

/// Cygwin profile row.
pub const CygwinRow:WindowsShell = WindowsShell {
	Name:Cygwin,

	Root:WindowsRoot::Absolute,

	Path:"C:\\cygwin64\\bin\\bash.exe",

	Args:&["--login", "-i"],
};

/// Every Windows shell profile row, in probe order.
pub const WindowsShells:&[WindowsShell] = &[
	PowerShellRow,
	PowerShell7Row,
	CommandPromptRow,
	GitBashRow,
	GitBashUserRow,
	WSLRow,
	MSYS2Row,
	CygwinRow,
];

/// Reads `Variable`, falling back to `Fallback` when unset.
fn EnvOr(Variable:&str, Fallback:&str) -> String {
	std::env::var(Variable).unwrap_or_else(|_| Fallback.to_string())
}

/// Resolves `Root` from its environment variable, falling back to `Fallback`
/// when unset; `Absolute` ignores `Fallback`.
pub fn WindowsRootPath(Root:WindowsRoot, Fallback:&str) -> String {
	match Root {
		WindowsRoot::SystemRoot => EnvOr(SystemRootVariable, Fallback),

		WindowsRoot::ProgramFiles => EnvOr(ProgramFilesVariable, Fallback),

		WindowsRoot::LocalAppData => EnvOr(LocalAppDataVariable, Fallback),

		WindowsRoot::Absolute => String::new(),
	}
}

/// Resolves `Row`'s path, using `Fallback` for an unset root environment
/// variable.
pub fn WindowsPathWithFallback(Row:&WindowsShell, Fallback:&str) -> String {
	if Row.Root == WindowsRoot::Absolute {
		Row.Path.to_string()
	} else {
		format!("{}{}", WindowsRootPath(Row.Root, Fallback), Row.Path)
	}
}

/// Resolves `Row`'s path, using each root's default fallback.
pub fn WindowsPath(Row:&WindowsShell) -> String {
	let Fallback = match Row.Root {
		WindowsRoot::SystemRoot => SystemRootFallback,

		WindowsRoot::ProgramFiles => ProgramFilesFallback,

		WindowsRoot::LocalAppData => LocalAppDataFallback,

		WindowsRoot::Absolute => "",
	};

	WindowsPathWithFallback(Row, Fallback)
}
