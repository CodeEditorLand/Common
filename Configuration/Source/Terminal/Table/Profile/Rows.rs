//! # Common::Terminal::Table::Profile::Rows: The 12 named profile presets

/// The 12 named profile presets.
pub const Const: &[super::super::super::Profile::Row] = &[
	super::super::super::Profile::Row {
		Name: "PowerShell",

		Symbol: "PowerShell",

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::super::super::Profile::Source::PowerShell,

		Shell: "pwsh",

		Executables: &["pwsh", "powershell"],

		Args: &[],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: PowerShell; initializeWindowsProfiles: ProfileSource.Pwsh)",
	},
	super::super::super::Profile::Row {
		Name: "Windows PowerShell",

		Symbol: "WindowsPowerShell",

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::super::super::Profile::Source::Path,

		Shell: "powershell",

		Executables: &["powershell"],

		Args: &[],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Windows PowerShell)",
	},
	super::super::super::Profile::Row {
		Name: "Command Prompt",

		Symbol: "CommandPrompt",

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::super::super::Profile::Source::Path,

		Shell: "cmd",

		Executables: &["cmd"],

		Args: &[],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Command Prompt)",
	},
	super::super::super::Profile::Row {
		Name: "Git Bash",

		Symbol: "GitBash",

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::super::super::Profile::Source::GitBash,

		Shell: "gitbash",

		Executables: &["bash"],

		Args: &["--login", "-i"],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Git Bash; initializeWindowsProfiles: ProfileSource.GitBash; getGitBashPaths)",
	},
	super::super::super::Profile::Row {
		Name: "Cygwin",

		Symbol: "Cygwin",

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::super::super::Profile::Source::Path,

		Shell: "bash",

		Executables: &[],

		Args: &["--login"],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Cygwin)",
	},
	super::super::super::Profile::Row {
		Name: "bash (MSYS2)",

		Symbol: "BashMSYS2",

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::super::super::Profile::Source::Path,

		Shell: "bash",

		Executables: &[],

		Args: &["--login", "-i"],

		Environment: &[("CHERE_INVOKING", "1")],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: bash (MSYS2))",
	},
	super::super::super::Profile::Row {
		Name: "Cmder",

		Symbol: "Cmder",

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::super::super::Profile::Source::Path,

		Shell: "cmd",

		Executables: &[],

		Args: &["/K", "<cmderPath>"],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Cmder)",
	},
	super::super::super::Profile::Row {
		Name: "WSL",

		Symbol: "Wsl",

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Source: super::super::super::Profile::Source::Wsl,

		Shell: "wsl",

		Executables: &[],

		Args: &["-d", "<distro>"],

		Environment: &[],

		AutoDetected: false,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (getWslProfiles)",
	},
	super::super::super::Profile::Row {
		Name: "bash",

		Symbol: "Bash",

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Source: super::super::super::Profile::Source::UnixShells,

		Shell: "bash",

		Executables: &["bash"],

		Args: &[],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableUnixProfiles: /etc/shells)",
	},
	super::super::super::Profile::Row {
		Name: "zsh",

		Symbol: "Zsh",

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Source: super::super::super::Profile::Source::UnixShells,

		Shell: "zsh",

		Executables: &["zsh"],

		Args: &[],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableUnixProfiles: /etc/shells)",
	},
	super::super::super::Profile::Row {
		Name: "fish",

		Symbol: "Fish",

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Source: super::super::super::Profile::Source::UnixShells,

		Shell: "fish",

		Executables: &["fish"],

		Args: &[],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableUnixProfiles: /etc/shells)",
	},
	super::super::super::Profile::Row {
		Name: "sh",

		Symbol: "Sh",

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Source: super::super::super::Profile::Source::UnixShells,

		Shell: "sh",

		Executables: &["sh"],

		Args: &[],

		Environment: &[],

		AutoDetected: true,

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableUnixProfiles: /etc/shells)",
	},
];
