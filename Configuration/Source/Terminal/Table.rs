//! # Common::Terminal::Table: the authored terminal registry rows and lookups
//!
//! ## Contract
//!
//! - `ShellRows`: the 21 upstream shell families (`PosixShellType`,
//!   `WindowsShellType`, `GeneralShellType`) with their vanilla
//!   `TerminalShellType` values, Land aliases/candidates, integration recipes
//!   and upstream citations.
//! - `ProfileRows`: the 12 named profile presets from upstream auto-detection
//!   (`PowerShell`, `Windows PowerShell`, `Command Prompt`, `Git Bash`,
//!   `Cygwin`, `bash (MSYS2)`, `Cmder`, `WSL`, `bash`, `zsh`, `fish`, `sh`).
//! - `DefaultStepRows`: the ordered platform-default steps for Windows and Unix
//!   plus their fallback rows.
//! - `EnvironmentRows`: terminal environment keys/prefixes and merge layers.
//! - `OSCRows`: the 23 upstream OSC shell-integration sequences (`133`, `633`,
//!   `1337`, `7`, `9`) with Land's `EnvJSON` compatibility code.
//! - `PTYRows`: the `portable-pty`, `node-pty`, `conpty` and removed `winpty`
//!   backends.
//! - `PersistenceRows`: the terminal persistence/settings keys; the
//!   `terminal:layoutInfo` storage row names `Common::IPC::Channel` as owner
//!   and carries no duplicate literal.
//! - Lookups (`ShellOfID`, `ShellOfAlias`, `ProfileOfName`, `DefaultStepsFor`,
//!   `FallbackFor`, `EnvironmentOfSymbol`, `OSCOf`, `OSCOfSymbol`, `PTYOfID`,
//!   `PersistenceOfID`, `PersistenceOfKey`) are linear scans over the static
//!   rows; `Validate::Table` pins uniqueness.
//!
//! ## Limits
//!
//! - Static compile-time data only; no host probing or configuration reads.

const NoAliases: &[&str] = &[];

const NoExecutables: &[&str] = &[];

const NoArgs: &[&str] = &[];

const NoEnvironment: &[(&str, &str)] = &[];

const NoEnumValues: &[&str] = &[];

/// The 21 upstream shell families.
pub const ShellRows: &[super::Shell::Row] = &[
	super::Shell::Row {
		ID: "sh",

		Symbol: "Sh",

		UpstreamName: "Sh",

		Family: super::Shell::Family::Posix,

		VanillaValue: Some(1),

		VanillaKeys: &["sh"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "sh",

		Aliases: &["sh", "sh.exe"],

		Executables: &["sh"],

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Sh); vs/workbench/api/common/extHostTypes.ts:861-876 (TerminalShellType.Sh)",
	},
	super::Shell::Row {
		ID: "bash",

		Symbol: "Bash",

		UpstreamName: "Bash",

		Family: super::Shell::Family::Posix,

		VanillaValue: Some(2),

		VanillaKeys: &["bash"],

		LandType: super::Shell::LandType::Bash,

		ProfileName: "bash",

		Aliases: &["bash", "bash.exe"],

		Executables: &["bash"],

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::Shell::Integration {
			Script: "bash.rc",
			Kind: super::Shell::InjectionKind::ArgumentsAfter,
		}),

		Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Bash); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Computation/Compute.rs",
	},
	super::Shell::Row {
		ID: "fish",

		Symbol: "Fish",

		UpstreamName: "Fish",

		Family: super::Shell::Family::Posix,

		VanillaValue: Some(3),

		VanillaKeys: &["fish"],

		LandType: super::Shell::LandType::Fish,

		ProfileName: "fish",

		Aliases: &["fish", "fish.exe"],

		Executables: &["fish"],

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::Shell::Integration {
			Script: "fish.fish",
			Kind: super::Shell::InjectionKind::InitCommand,
		}),

		Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Fish); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Computation/Compute.rs",
	},
	super::Shell::Row {
		ID: "csh",

		Symbol: "Csh",

		UpstreamName: "Csh",

		Family: super::Shell::Family::Posix,

		VanillaValue: Some(4),

		VanillaKeys: &["csh"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "csh",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Csh); vs/workbench/api/common/extHostTypes.ts:861-876",
	},
	super::Shell::Row {
		ID: "ksh",

		Symbol: "Ksh",

		UpstreamName: "Ksh",

		Family: super::Shell::Family::Posix,

		VanillaValue: Some(5),

		VanillaKeys: &["ksh"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "ksh",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Ksh); vs/workbench/api/common/extHostTypes.ts:861-876",
	},
	super::Shell::Row {
		ID: "zsh",

		Symbol: "Zsh",

		UpstreamName: "Zsh",

		Family: super::Shell::Family::Posix,

		VanillaValue: Some(6),

		VanillaKeys: &["zsh"],

		LandType: super::Shell::LandType::Zsh,

		ProfileName: "zsh",

		Aliases: &["zsh", "zsh.exe"],

		Executables: &["zsh"],

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::Shell::Integration {
			Script: "zsh.zsh",
			Kind: super::Shell::InjectionKind::ZdotDirectory,
		}),

		Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Zsh); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Computation/Compute.rs",
	},
	super::Shell::Row {
		ID: "cmd",

		Symbol: "CommandPrompt",

		UpstreamName: "CommandPrompt",

		Family: super::Shell::Family::Windows,

		VanillaValue: Some(7),

		VanillaKeys: &["cmd", "commandprompt"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "Command Prompt",

		Aliases: &["command prompt", "cmd", "cmd.exe"],

		Executables: &["cmd"],

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: Some("COMSPEC"),

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:153-157 (WindowsShellType.CommandPrompt); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Discovery/ResolveNamedShell.rs",
	},
	super::Shell::Row {
		ID: "gitbash",

		Symbol: "GitBash",

		UpstreamName: "GitBash",

		Family: super::Shell::Family::Windows,

		VanillaValue: Some(8),

		VanillaKeys: &["gitbash"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "Git Bash",

		Aliases: &["git bash"],

		Executables: &["bash"],

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: true,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:153-157 (WindowsShellType.GitBash); vs/platform/terminal/node/terminalProfiles.ts:111-115,296-301; Land Terminal/Discovery/GitBashPath.rs",
	},
	super::Shell::Row {
		ID: "wsl",

		Symbol: "Wsl",

		UpstreamName: "Wsl",

		Family: super::Shell::Family::Windows,

		VanillaValue: None,

		VanillaKeys: NoAliases,

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "WSL",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:153-157 (WindowsShellType.Wsl); vs/platform/terminal/node/terminalProfiles.ts:357-399",
	},
	super::Shell::Row {
		ID: "pwsh",

		Symbol: "PowerShell",

		UpstreamName: "PowerShell",

		Family: super::Shell::Family::General,

		VanillaValue: Some(9),

		VanillaKeys: &["powershell"],

		LandType: super::Shell::LandType::PowerShell,

		ProfileName: "PowerShell",

		Aliases: &["powershell", "powershell core", "pwsh", "pwsh.exe"],

		Executables: &["pwsh"],

		WindowsExecutables: &["pwsh", "powershell"],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::Shell::Integration {
			Script: "powershell.ps1",
			Kind: super::Shell::InjectionKind::PowerShell,
		}),

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.PowerShell); vs/workbench/api/common/extHostTypes.ts:861-876 (TerminalShellType.PowerShell); Land Terminal/Discovery/ResolveNamedShell.rs",
	},
	super::Shell::Row {
		ID: "powershell",

		Symbol: "WindowsPowerShell",

		UpstreamName: "PowerShell",

		Family: super::Shell::Family::General,

		VanillaValue: Some(9),

		VanillaKeys: NoAliases,

		LandType: super::Shell::LandType::PowerShell,

		ProfileName: "Windows PowerShell",

		Aliases: &["windows powershell", "powershell.exe"],

		Executables: &["powershell"],

		WindowsExecutables: &["powershell"],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::Shell::Integration {
			Script: "powershell.ps1",
			Kind: super::Shell::InjectionKind::PowerShell,
		}),

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:106-110 (Windows PowerShell); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Computation/Compute.rs",
	},
	super::Shell::Row {
		ID: "python",

		Symbol: "Python",

		UpstreamName: "Python",

		Family: super::Shell::Family::General,

		VanillaValue: Some(10),

		VanillaKeys: &["python"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "python",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Python); vs/workbench/api/common/extHostTypes.ts:861-876",
	},
	super::Shell::Row {
		ID: "julia",

		Symbol: "Julia",

		UpstreamName: "Julia",

		Family: super::Shell::Family::General,

		VanillaValue: Some(11),

		VanillaKeys: &["julia"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "julia",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Julia); vs/workbench/api/common/extHostTypes.ts:861-876",
	},
	super::Shell::Row {
		ID: "nu",

		Symbol: "NuShell",

		UpstreamName: "NuShell",

		Family: super::Shell::Family::General,

		VanillaValue: Some(12),

		VanillaKeys: &["nushell"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "nu",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.NuShell); vs/workbench/api/common/extHostTypes.ts:861-876 (TerminalShellType.NuShell)",
	},
	super::Shell::Row {
		ID: "node",

		Symbol: "Node",

		UpstreamName: "Node",

		Family: super::Shell::Family::General,

		VanillaValue: Some(13),

		VanillaKeys: &["node"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "node",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Node); vs/workbench/api/common/extHostTypes.ts:861-876",
	},
	super::Shell::Row {
		ID: "xonsh",

		Symbol: "Xonsh",

		UpstreamName: "Xonsh",

		Family: super::Shell::Family::General,

		VanillaValue: Some(14),

		VanillaKeys: &["xonsh"],

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "xonsh",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Xonsh); vs/workbench/api/common/extHostTypes.ts:861-876",
	},
	super::Shell::Row {
		ID: "claude",

		Symbol: "Claude",

		UpstreamName: "Claude",

		Family: super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: NoAliases,

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "claude",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Claude)",
	},
	super::Shell::Row {
		ID: "codex",

		Symbol: "Codex",

		UpstreamName: "Codex",

		Family: super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: NoAliases,

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "codex",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Codex)",
	},
	super::Shell::Row {
		ID: "commandcode",

		Symbol: "CommandCode",

		UpstreamName: "CommandCode",

		Family: super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: NoAliases,

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "commandcode",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.CommandCode)",
	},
	super::Shell::Row {
		ID: "copilot",

		Symbol: "Copilot",

		UpstreamName: "Copilot",

		Family: super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: NoAliases,

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "copilot",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Copilot)",
	},
	super::Shell::Row {
		ID: "gemini",

		Symbol: "Gemini",

		UpstreamName: "Gemini",

		Family: super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: NoAliases,

		LandType: super::Shell::LandType::Unknown,

		ProfileName: "gemini",

		Aliases: NoAliases,

		Executables: NoExecutables,

		WindowsExecutables: NoExecutables,

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Gemini)",
	},
];

/// The 12 named profile presets.
pub const ProfileRows: &[super::Profile::Row] = &[
	super::Profile::Row {
		Name: "PowerShell",

		Symbol: "PowerShell",

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::Profile::Source::PowerShell,

		Shell: "pwsh",

		Executables: &["pwsh", "powershell"],

		Args: NoArgs,

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:101-105,302-306",
	},
	super::Profile::Row {
		Name: "Windows PowerShell",

		Symbol: "WindowsPowerShell",

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::Profile::Source::Path,

		Shell: "powershell",

		Executables: &["powershell"],

		Args: NoArgs,

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:106-110",
	},
	super::Profile::Row {
		Name: "Command Prompt",

		Symbol: "CommandPrompt",

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::Profile::Source::Path,

		Shell: "cmd",

		Executables: &["cmd"],

		Args: NoArgs,

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:116-120",
	},
	super::Profile::Row {
		Name: "Git Bash",

		Symbol: "GitBash",

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::Profile::Source::GitBash,

		Shell: "gitbash",

		Executables: &["bash"],

		Args: &["--login", "-i"],

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:111-115,296-301,309-346",
	},
	super::Profile::Row {
		Name: "Cygwin",

		Symbol: "Cygwin",

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::Profile::Source::Path,

		Shell: "bash",

		Executables: NoExecutables,

		Args: &["--login"],

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:121-128",
	},
	super::Profile::Row {
		Name: "bash (MSYS2)",

		Symbol: "BashMSYS2",

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::Profile::Source::Path,

		Shell: "bash",

		Executables: NoExecutables,

		Args: &["--login", "-i"],

		Environment: &[("CHERE_INVOKING", "1")],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:129-138",
	},
	super::Profile::Row {
		Name: "Cmder",

		Symbol: "Cmder",

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::Profile::Source::Path,

		Shell: "cmd",

		Executables: NoExecutables,

		Args: &["/K", "<cmderPath>"],

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:139-146",
	},
	super::Profile::Row {
		Name: "WSL",

		Symbol: "Wsl",

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::Profile::Source::Wsl,

		Shell: "wsl",

		Executables: NoExecutables,

		Args: &["-d", "<distro>"],

		Environment: NoEnvironment,

		AutoDetected: false,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:357-399",
	},
	super::Profile::Row {
		Name: "bash",

		Symbol: "Bash",

		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Source: super::Profile::Source::UnixShells,

		Shell: "bash",

		Executables: &["bash"],

		Args: NoArgs,

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:411-451 (/etc/shells detection)",
	},
	super::Profile::Row {
		Name: "zsh",

		Symbol: "Zsh",

		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Source: super::Profile::Source::UnixShells,

		Shell: "zsh",

		Executables: &["zsh"],

		Args: NoArgs,

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:411-451 (/etc/shells detection)",
	},
	super::Profile::Row {
		Name: "fish",

		Symbol: "Fish",

		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Source: super::Profile::Source::UnixShells,

		Shell: "fish",

		Executables: &["fish"],

		Args: NoArgs,

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:411-451 (/etc/shells detection)",
	},
	super::Profile::Row {
		Name: "sh",

		Symbol: "Sh",

		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Source: super::Profile::Source::UnixShells,

		Shell: "sh",

		Executables: &["sh"],

		Args: NoArgs,

		Environment: NoEnvironment,

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:411-451 (/etc/shells detection)",
	},
];

/// The ordered platform-default resolution steps and their fallback rows.
pub const DefaultStepRows: &[super::DefaultStep::Row] = &[
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Order: 0,

		Kind: super::DefaultStep::Kind::Path,

		Value: "pwsh",

		Profile: "PowerShell",

		Name: "PowerShell",

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:101-105; Land Terminal/Profiles/PlatformDefaultProfile.rs order",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Order: 1,

		Kind: super::DefaultStep::Kind::Path,

		Value: "powershell",

		Profile: "Windows PowerShell",

		Name: "Windows PowerShell",

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:106-110; Land Terminal/Profiles/PlatformDefaultProfile.rs order",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Order: 2,

		Kind: super::DefaultStep::Kind::Path,

		Value: "cmd",

		Profile: "Command Prompt",

		Name: "Command Prompt",

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:116-120; Land Terminal/Profiles/PlatformDefaultProfile.rs order",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Order: 3,

		Kind: super::DefaultStep::Kind::Environment,

		Value: "COMSPEC",

		Profile: "Command Prompt",

		Name: "Command Prompt",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs COMSPEC fallback",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Order: 4,

		Kind: super::DefaultStep::Kind::Fallback,

		Value: "cmd.exe",

		Profile: "Command Prompt",

		Name: "Command Prompt",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs cmd.exe fallback",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 0,

		Kind: super::DefaultStep::Kind::Environment,

		Value: "SHELL",

		Profile: "",

		Name: "",

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts:457-465 (getLoginShells); Land Terminal/Profiles/PlatformDefaultProfile.rs SHELL",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 1,

		Kind: super::DefaultStep::Kind::Path,

		Value: "bash",

		Profile: "bash",

		Name: "bash",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs PATH order",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 2,

		Kind: super::DefaultStep::Kind::Path,

		Value: "zsh",

		Profile: "zsh",

		Name: "zsh",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs PATH order",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 3,

		Kind: super::DefaultStep::Kind::Path,

		Value: "fish",

		Profile: "fish",

		Name: "fish",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs PATH order",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 4,

		Kind: super::DefaultStep::Kind::Path,

		Value: "sh",

		Profile: "sh",

		Name: "sh",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs PATH order",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 5,

		Kind: super::DefaultStep::Kind::Absolute,

		Value: "/bin/bash",

		Profile: "bash",

		Name: "bash",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs absolute candidates",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 6,

		Kind: super::DefaultStep::Kind::Absolute,

		Value: "/bin/zsh",

		Profile: "zsh",

		Name: "zsh",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs absolute candidates",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 7,

		Kind: super::DefaultStep::Kind::Absolute,

		Value: "/usr/bin/fish",

		Profile: "fish",

		Name: "fish",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs absolute candidates",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 8,

		Kind: super::DefaultStep::Kind::Absolute,

		Value: "/bin/sh",

		Profile: "sh",

		Name: "sh",

		Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs absolute candidates",
	},
	super::DefaultStep::Row {
		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Order: 9,

		Kind: super::DefaultStep::Kind::Fallback,

		Value: "sh",

		Profile: "sh",

		Name: "sh",

		Upstream: "Land Terminal/Profiles/ResolveDefaultProfile.rs sh fallback",
	},
];

/// The terminal environment facts and merge layers.
pub const EnvironmentRows: &[super::Environment::Row] = &[
	super::Environment::Row {
		Key: "VSCODE_",

		Symbol: "VSCodePrefix",

		Value: "",

		Kind: super::Environment::Kind::StripPrefix,

		Layer: super::Environment::Layer::Inherited,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/base/common/processes.ts:123-136 (sanitizeProcessEnvironment); Land TerminalProvider/Contract/ImplTerminalProvider.rs strips VSCODE_*",
	},
	super::Environment::Row {
		Key: "ELECTRON_",

		Symbol: "ElectronPrefix",

		Value: "",

		Kind: super::Environment::Kind::StripPrefix,

		Layer: super::Environment::Layer::Inherited,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/base/common/processes.ts:123-136 (sanitizeProcessEnvironment); Land TerminalProvider/Contract/ImplTerminalProvider.rs strips ELECTRON_*",
	},
	super::Environment::Row {
		Key: "TERM_PROGRAM",

		Symbol: "TermProgram",

		Value: "vscode",

		Kind: super::Environment::Kind::Set,

		Layer: super::Environment::Layer::Identity,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)",
	},
	super::Environment::Row {
		Key: "TERM_PROGRAM_VERSION",

		Symbol: "TermProgramVersion",

		Value: "<version>",

		Kind: super::Environment::Kind::Dynamic,

		Layer: super::Environment::Layer::Identity,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)",
	},
	super::Environment::Row {
		Key: "COLORTERM",

		Symbol: "Colorterm",

		Value: "truecolor",

		Kind: super::Environment::Kind::Set,

		Layer: super::Environment::Layer::Identity,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)",
	},
	super::Environment::Row {
		Key: "LANG",

		Symbol: "Lang",

		Value: "<locale>",

		Kind: super::Environment::Kind::Dynamic,

		Layer: super::Environment::Layer::Identity,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)",
	},
	super::Environment::Row {
		Key: "TERM",

		Symbol: "Term",

		Value: "xterm-256color",

		Kind: super::Environment::Kind::Set,

		Layer: super::Environment::Layer::TerminalType,

		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/ptyService.ts (node-pty xterm-256color); Land TerminalProvider/Contract/ImplTerminalProvider.rs",
	},
	super::Environment::Row {
		Key: "VSCODE_NONCE",

		Symbol: "VSCodeNonce",

		Value: "<nonce>",

		Kind: super::Environment::Kind::Dynamic,

		Layer: super::Environment::Layer::Nonce,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:91-93 (envMixin VSCODE_NONCE)",
	},
	super::Environment::Row {
		Key: "VSCODE_INJECTION",

		Symbol: "VSCodeInjection",

		Value: "1",

		Kind: super::Environment::Kind::Set,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:87-89 (envMixin VSCODE_INJECTION)",
	},
	super::Environment::Row {
		Key: "VSCODE_SHELL_ENV_REPORTING",

		Symbol: "VSCodeShellEnvironmentReporting",

		Value: "PATH,VIRTUAL_ENV,HOME,SHELL,PWD",

		Kind: super::Environment::Kind::Set,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:94-105 (scopedDownShellEnvs)",
	},
	super::Environment::Row {
		Key: "VSCODE_STABLE",

		Symbol: "VSCodeStable",

		Value: "<1|0>",

		Kind: super::Environment::Kind::Dynamic,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:122,137,159,193",
	},
	super::Environment::Row {
		Key: "VSCODE_SHELL_LOGIN",

		Symbol: "VSCodeShellLogin",

		Value: "1",

		Kind: super::Environment::Kind::Set,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:128,150,199",
	},
	super::Environment::Row {
		Key: "VSCODE_A11Y_MODE",

		Symbol: "VSCodeAccessibilityMode",

		Value: "<0|1>",

		Kind: super::Environment::Kind::Dynamic,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Windows,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:110",
	},
	super::Environment::Row {
		Key: "VSCODE_PATH_PREFIX",

		Symbol: "VSCodePathPrefix",

		Value: "<prepends>",

		Kind: super::Environment::Kind::Dynamic,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:291-313 (addEnvMixinPathPrefix)",
	},
	super::Environment::Row {
		Key: "ZDOTDIR",

		Symbol: "ZdotDirectory",

		Value: "<temp>",

		Kind: super::Environment::Kind::Dynamic,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:252; Land Terminal/Computation/Compute.rs zsh ZDOTDIR",
	},
	super::Environment::Row {
		Key: "USER_ZDOTDIR",

		Symbol: "UserZdotDirectory",

		Value: "<original>",

		Kind: super::Environment::Kind::Dynamic,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:253-254",
	},
	super::Environment::Row {
		Key: "VSCODE_SHELL_INTEGRATION",

		Symbol: "VSCodeShellIntegration",

		Value: "1",

		Kind: super::Environment::Kind::Set,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "Land Mountain/scripts/shell-integration/*.sh|*.fish|*.ps1 read VSCODE_SHELL_INTEGRATION; Land Terminal/Computation/Compute.rs",
	},
	super::Environment::Row {
		Key: "LAND_SHELL_INTEGRATION",

		Symbol: "LandShellIntegrationGate",

		Value: "0",

		Kind: super::Environment::Kind::Gate,

		Layer: super::Environment::Layer::ShellIntegration,

		Platform: super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "Land Terminal/Computation/Compute.rs:9-16 (LAND_SHELL_INTEGRATION=0 disables injection)",
	},
];

/// The upstream OSC shell-integration sequences.
pub const OSCRows: &[super::OSC::Row] = &[
	super::OSC::Row {
		Protocol: super::OSC::Protocol::FinalTerm,

		Ps: 133,

		Code: "A",

		LandCode: "A",

		Symbol: "FinalTerm_PromptStart",

		Action: super::OSC::Action::PromptStart,

		Format: "OSC 133 ; A ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:60-66",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::FinalTerm,

		Ps: 133,

		Code: "B",

		LandCode: "B",

		Symbol: "FinalTerm_CommandStart",

		Action: super::OSC::Action::CommandStart,

		Format: "OSC 133 ; B ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:68-73",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::FinalTerm,

		Ps: 133,

		Code: "C",

		LandCode: "C",

		Symbol: "FinalTerm_CommandExecuted",

		Action: super::OSC::Action::CommandExecuted,

		Format: "OSC 133 ; C ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:75-80",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::FinalTerm,

		Ps: 133,

		Code: "D",

		LandCode: "D",

		Symbol: "FinalTerm_CommandFinished",

		Action: super::OSC::Action::CommandFinished,

		Format: "OSC 133 ; D [; <ExitCode>] ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:82-88",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "A",

		LandCode: "A",

		Symbol: "VSCode_PromptStart",

		Action: super::OSC::Action::PromptStart,

		Format: "OSC 633 ; A ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:103-111",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "B",

		LandCode: "B",

		Symbol: "VSCode_CommandStart",

		Action: super::OSC::Action::CommandStart,

		Format: "OSC 633 ; B ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:113-120",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "C",

		LandCode: "C",

		Symbol: "VSCode_CommandExecuted",

		Action: super::OSC::Action::CommandExecuted,

		Format: "OSC 633 ; C ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:122-129",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "D",

		LandCode: "D",

		Symbol: "VSCode_CommandFinished",

		Action: super::OSC::Action::CommandFinished,

		Format: "OSC 633 ; D [; <ExitCode>] ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:131-141",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "E",

		LandCode: "E",

		Symbol: "VSCode_CommandLine",

		Action: super::OSC::Action::CommandLine,

		Format: "OSC 633 ; E [; <CommandLine> [; <Nonce>]] ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::Optional,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:143-169",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "F",

		LandCode: "F",

		Symbol: "VSCode_ContinuationStart",

		Action: super::OSC::Action::ContinuationStart,

		Format: "OSC 633 ; F ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:171-178",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "G",

		LandCode: "G",

		Symbol: "VSCode_ContinuationEnd",

		Action: super::OSC::Action::ContinuationEnd,

		Format: "OSC 633 ; G ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:180-187",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "H",

		LandCode: "H",

		Symbol: "VSCode_RightPromptStart",

		Action: super::OSC::Action::RightPromptStart,

		Format: "OSC 633 ; H ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:189-196",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "I",

		LandCode: "I",

		Symbol: "VSCode_RightPromptEnd",

		Action: super::OSC::Action::RightPromptEnd,

		Format: "OSC 633 ; I ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:198-205",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "P",

		LandCode: "P",

		Symbol: "VSCode_Property",

		Action: super::OSC::Action::Property,

		Format: "OSC 633 ; P ; <Property>=<Value> ST",

		LandFormat: "OSC 633 ; P ; cwd=<path> ST",

		Nonce: super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:207-227",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "SetMark",

		LandCode: "SetMark",

		Symbol: "VSCode_SetMark",

		Action: super::OSC::Action::SetMark,

		Format: "OSC 633 ; SetMark [; Id=<string>] [; Hidden] ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:229-239",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvJson",

		LandCode: "EnvJSON",

		Symbol: "VSCode_EnvironmentJSON",

		Action: super::OSC::Action::EnvironmentJSON,

		Format: "OSC 633 ; EnvJson ; <Environment> ; <Nonce> ST",

		LandFormat: "OSC 633 ; EnvJSON ; <Environment> ; <Nonce> ST",

		Nonce: super::OSC::Nonce::Required,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:241-253; Land Sky InstallProgressTerminalWorkSpace.ts:2406-2408 (EnvJSON compatibility)",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvSingleDelete",

		LandCode: "EnvSingleDelete",

		Symbol: "VSCode_EnvironmentDelete",

		Action: super::OSC::Action::EnvironmentDelete,

		Format: "OSC 633 ; EnvSingleDelete ; <EnvironmentKey> ; <EnvironmentValue> [; <Nonce>] ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::Optional,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:255-265",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvSingleStart",

		LandCode: "EnvSingleStart",

		Symbol: "VSCode_EnvironmentStart",

		Action: super::OSC::Action::EnvironmentStart,

		Format: "OSC 633 ; EnvSingleStart ; <Clear> [; <Nonce>] ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::Optional,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:267-278",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvSingleEntry",

		LandCode: "EnvSingleEntry",

		Symbol: "VSCode_EnvironmentEntry",

		Action: super::OSC::Action::EnvironmentEntry,

		Format: "OSC 633 ; EnvSingleEntry ; <EnvironmentKey> ; <EnvironmentValue> [; <Nonce>] ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::Optional,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:280-290",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvSingleEnd",

		LandCode: "EnvSingleEnd",

		Symbol: "VSCode_EnvironmentEnd",

		Action: super::OSC::Action::EnvironmentEnd,

		Format: "OSC 633 ; EnvSingleEnd [; <Nonce>] ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::Optional,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:292-303",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::ITerm,

		Ps: 1337,

		Code: "SetMark",

		LandCode: "SetMark",

		Symbol: "ITerm_SetMark",

		Action: super::OSC::Action::SetMark,

		Format: "OSC 1337 ; SetMark ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:309-315",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::ITerm,

		Ps: 1337,

		Code: "CurrentDir",

		LandCode: "CurrentDir",

		Symbol: "ITerm_CurrentDirectory",

		Action: super::OSC::Action::CurrentDirectory,

		Format: "OSC 1337 ; CurrentDir=<Cwd> ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:317-322",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::SetCWD,

		Ps: 7,

		Code: "",

		LandCode: "",

		Symbol: "SetCWD",

		Action: super::OSC::Action::CurrentDirectory,

		Format: "OSC 7 ; scheme://cwd ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:717-730",
	},
	super::OSC::Row {
		Protocol: super::OSC::Protocol::SetWindowsFriendlyCWD,

		Ps: 9,

		Code: "9",

		LandCode: "9",

		Symbol: "SetWindowsFriendlyCWD",

		Action: super::OSC::Action::SetWindowsFriendlyCWD,

		Format: "OSC 9 ; 9 ; <cwd> ST",

		LandFormat: "",

		Nonce: super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:704",
	},
];

/// The PTY backends.
pub const PTYRows: &[super::PTY::Row] = &[
	super::PTY::Row {
		ID: "portable-pty",

		Symbol: "PortablePTY",

		Status: super::PTY::Status::Implemented,

		Platforms: super::Platform::TerminalPlatformEnumType::Any,

		Owner: "Mountain/TerminalProvider::CreateTerminal",

		Spawn: "portable_pty::NativePtySystem::openpty + CommandBuilder::spawn_command",

		Upstream: "Land TerminalProvider/Contract/ImplTerminalProvider.rs:272-289",
	},
	super::PTY::Row {
		ID: "node-pty",

		Symbol: "NodePTY",

		Status: super::PTY::Status::UpstreamOnly,

		Platforms: super::Platform::TerminalPlatformEnumType::Any,

		Owner: "VS Code ptyHost (vs/platform/terminal/node/terminalProcess.ts)",

		Spawn: "node-pty spawn(executable, args, options)",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts:23,322",
	},
	super::PTY::Row {
		ID: "conpty",

		Symbol: "ConPTY",

		Status: super::PTY::Status::UpstreamOnly,

		Platforms: super::Platform::TerminalPlatformEnumType::Windows,

		Owner: "node-pty Windows backend",

		Spawn: "node-pty useConpty (Windows build >= 18309)",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts:161-162",
	},
	super::PTY::Row {
		ID: "winpty",

		Symbol: "WinPTY",

		Status: super::PTY::Status::Removed,

		Platforms: super::Platform::TerminalPlatformEnumType::Windows,

		Owner: "removed upstream",

		Spawn: "",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts:257 (Winpty has been removed)",
	},
];

/// The terminal persistence and settings rows.
pub const PersistenceRows: &[super::Persistence::Row] = &[
	super::Persistence::Row {
		ID: "EnablePersistentSessions",

		Symbol: "EnablePersistentSessions",

		Key: "terminal.integrated.enablePersistentSessions",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (layout storage)",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:567-571",
	},
	super::Persistence::Row {
		ID: "PersistentSessionReviveProcess",

		Symbol: "PersistentSessionReviveProcess",

		Key: "terminal.integrated.persistentSessionReviveProcess",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::String,

		Default: "onExit",

		EnumValues: &["onExit", "onExitAndWindowClose", "never"],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (layout storage)",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:572-582",
	},
	super::Persistence::Row {
		ID: "PersistentSessionScrollback",

		Symbol: "PersistentSessionScrollback",

		Key: "terminal.integrated.persistentSessionScrollback",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Number,

		Default: "100",

		EnumValues: NoEnumValues,

		Scope: "application",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (layout storage)",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:401-406",
	},
	super::Persistence::Row {
		ID: "InheritEnv",

		Symbol: "InheritEnvironment",

		Key: "terminal.integrated.inheritEnv",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: NoEnumValues,

		Scope: "application",

		Implemented: false,

		Owner: "Mountain/TerminalProvider",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:395-400",
	},
	super::Persistence::Row {
		ID: "EnvironmentChangesRelaunch",

		Symbol: "EnvironmentChangesRelaunch",

		Key: "terminal.integrated.environmentChangesRelaunch",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:487-491",
	},
	super::Persistence::Row {
		ID: "UseWslProfiles",

		Symbol: "UseWslProfiles",

		Key: "terminal.integrated.useWslProfiles",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (WSL profiles not implemented)",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:390-394",
	},
	super::Persistence::Row {
		ID: "WindowsUseConptyDll",

		Symbol: "WindowsUseConptyDll",

		Key: "terminal.integrated.windowsUseConptyDll",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (portable-pty backend)",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:497-502",
	},
	super::Persistence::Row {
		ID: "ShellIntegrationEnabled",

		Symbol: "ShellIntegrationEnabled",

		Key: "terminal.integrated.shellIntegration.enabled",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (LAND_SHELL_INTEGRATION gate instead)",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:634-639",
	},
	super::Persistence::Row {
		ID: "ShellIntegrationTimeout",

		Symbol: "ShellIntegrationTimeout",

		Key: "terminal.integrated.shellIntegration.timeout",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Integer,

		Default: "-1",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:653-660",
	},
	super::Persistence::Row {
		ID: "ShellIntegrationEnvironmentReporting",

		Symbol: "ShellIntegrationEnvironmentReporting",

		Key: "terminal.integrated.shellIntegration.environmentReporting",

		Kind: super::Persistence::Kind::Setting,

		ValueType: super::Persistence::ValueType::Dynamic,

		Default: "<product.quality != stable>",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:667-671",
	},
	super::Persistence::Row {
		ID: "DefaultProfile",

		Symbol: "DefaultProfile",

		Key: "terminal.integrated.defaultProfile",

		Kind: super::Persistence::Kind::PlatformSetting,

		ValueType: super::Persistence::ValueType::String,

		Default: "null",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:454-477; vs/platform/terminal/common/terminal.ts:40-42",
	},
	super::Persistence::Row {
		ID: "Profiles",

		Symbol: "Profiles",

		Key: "terminal.integrated.profiles",

		Kind: super::Persistence::Kind::PlatformSetting,

		ValueType: super::Persistence::ValueType::Object,

		Default: "{}",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:228-249; vs/platform/terminal/common/terminal.ts:37-39",
	},
	super::Persistence::Row {
		ID: "AutomationProfile",

		Symbol: "AutomationProfile",

		Key: "terminal.integrated.automationProfile",

		Kind: super::Persistence::Kind::PlatformSetting,

		ValueType: super::Persistence::ValueType::Object,

		Default: "null",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:135-170; vs/platform/terminal/common/terminal.ts:31-33",
	},
	super::Persistence::Row {
		ID: "AgentHostProfile",

		Symbol: "AgentHostProfile",

		Key: "terminal.integrated.agentHostProfile",

		Kind: super::Persistence::Kind::PlatformSetting,

		ValueType: super::Persistence::ValueType::Object,

		Default: "null",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "not consumed",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:171-227; vs/platform/terminal/common/terminal.ts:34-36",
	},
	super::Persistence::Row {
		ID: "Env",

		Symbol: "Environment",

		Key: "terminal.integrated.env",

		Kind: super::Persistence::Kind::PlatformSetting,

		ValueType: super::Persistence::ValueType::Object,

		Default: "{}",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: false,

		Owner: "not consumed",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:470-486; vs/platform/terminal/common/terminal.ts:95-97",
	},
	super::Persistence::Row {
		ID: "Shell",

		Symbol: "Shell",

		Key: "terminal.integrated.shell",

		Kind: super::Persistence::Kind::LegacySetting,

		ValueType: super::Persistence::ValueType::String,

		Default: "",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "Land legacy support in Terminal/Profiles/ResolveDefaultProfile.rs; upstream deprecates in favor of defaultProfile",
	},
	super::Persistence::Row {
		ID: "ShellArgs",

		Symbol: "ShellArguments",

		Key: "terminal.integrated.shellArgs",

		Kind: super::Persistence::Kind::LegacySetting,

		ValueType: super::Persistence::ValueType::Array,

		Default: "[]",

		EnumValues: NoEnumValues,

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "Land legacy support in Terminal/Profiles/ResolveDefaultProfile.rs; upstream deprecates in favor of defaultProfile",
	},
	super::Persistence::Row {
		ID: "TerminalLayoutInfo",

		Symbol: "TerminalLayoutInfo",

		Key: "",

		Kind: super::Persistence::Kind::StorageKey,

		ValueType: super::Persistence::ValueType::Object,

		Default: "null",

		EnumValues: NoEnumValues,

		Scope: "workspace",

		Implemented: true,

		Owner: "Common::IPC::Channel::Wire::Terminal_Layout_Info",

		Upstream: "Land IPC/CommandRuntime/Runtime/Execute.rs:788-817,962-983; Common Workbench/IPC/Channel.rs:1329",
	},
];

/// Looks up a shell row by canonical `ID`.
pub fn ShellOfID(ID: &str) -> Option<&'static super::Shell::Row> {
	ShellRows.iter().find(|Each| Each.ID == ID)
}

/// Looks up a shell row by a lowercase profile-name alias.
pub fn ShellOfAlias(Alias: &str) -> Option<&'static super::Shell::Row> {
	ShellRows.iter().find(|Each| Each.Aliases.contains(&Alias))
}

/// Looks up a profile row by name.
pub fn ProfileOfName(Name: &str) -> Option<&'static super::Profile::Row> {
	ProfileRows.iter().find(|Each| Each.Name == Name)
}

/// Returns the ordered non-fallback default steps for `Platform`.
pub fn DefaultStepsFor(
	Platform: super::Platform::TerminalPlatformEnumType,
) -> Vec<&'static super::DefaultStep::Row> {
	let mut Rows: Vec<&'static super::DefaultStep::Row> = DefaultStepRows
		.iter()
		.filter(|Each| {
			Each.Platform == Platform
				&& Each.Kind != super::DefaultStep::Kind::Fallback
		})
		.collect();

	Rows.sort_by_key(|Each| Each.Order);

	Rows
}

/// Returns the fallback default step for `Platform`.
pub fn FallbackFor(
	Platform: super::Platform::TerminalPlatformEnumType,
) -> Option<&'static super::DefaultStep::Row> {
	DefaultStepRows.iter().find(|Each| {
		Each.Platform == Platform
			&& Each.Kind == super::DefaultStep::Kind::Fallback
	})
}

/// Looks up an environment row by symbol.
pub fn EnvironmentOfSymbol(
	Symbol: &str,
) -> Option<&'static super::Environment::Row> {
	EnvironmentRows.iter().find(|Each| Each.Symbol == Symbol)
}

/// Looks up an OSC row by `Ps` and either upstream or Land code.
pub fn OSCOf(Ps: u16, Code: &str) -> Option<&'static super::OSC::Row> {
	OSCRows.iter().find(|Each| {
		Each.Ps == Ps && (Each.Code == Code || Each.LandCode == Code)
	})
}

/// Looks up an OSC row by symbol.
pub fn OSCOfSymbol(Symbol: &str) -> Option<&'static super::OSC::Row> {
	OSCRows.iter().find(|Each| Each.Symbol == Symbol)
}

/// Looks up a PTY backend row by id.
pub fn PTYOfID(ID: &str) -> Option<&'static super::PTY::Row> {
	PTYRows.iter().find(|Each| Each.ID == ID)
}

/// Looks up a persistence row by stable id.
pub fn PersistenceOfID(ID: &str) -> Option<&'static super::Persistence::Row> {
	PersistenceRows.iter().find(|Each| Each.ID == ID)
}

/// Looks up a persistence row by setting key.
pub fn PersistenceOfKey(Key: &str) -> Option<&'static super::Persistence::Row> {
	PersistenceRows.iter().find(|Each| !Each.Key.is_empty() && Each.Key == Key)
}
