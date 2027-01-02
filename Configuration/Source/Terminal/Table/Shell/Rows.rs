//! # Common::Terminal::Table::Shell::Rows: The 21 upstream shell families

/// The 21 upstream shell families.
pub const Const: &[super::super::super::Shell::Row] = &[
	super::super::super::Shell::Row {
		ID: "sh",

		Symbol: "Sh",

		UpstreamName: "Sh",

		Family: super::super::super::Shell::Family::Posix,

		VanillaValue: Some(1),

		VanillaKeys: &["sh"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "sh",

		Aliases: &["sh", "sh.exe"],

		Executables: &["sh"],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (PosixShellType.Sh); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Sh)",
	},
	super::super::super::Shell::Row {
		ID: "bash",

		Symbol: "Bash",

		UpstreamName: "Bash",

		Family: super::super::super::Shell::Family::Posix,

		VanillaValue: Some(2),

		VanillaKeys: &["bash"],

		LandType: super::super::super::Shell::LandType::Bash,

		ProfileName: "bash",

		Aliases: &["bash", "bash.exe"],

		Executables: &["bash"],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::super::super::Shell::Integration {
			Script: "bash.rc",
			Kind: super::super::super::Shell::InjectionKind::ArgumentsAfter,
		}),

		Upstream: "vs/platform/terminal/common/terminal.ts (PosixShellType.Bash); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Bash); Mountain::Environment::Runtime::Terminal::Computation::Compute",
	},
	super::super::super::Shell::Row {
		ID: "fish",

		Symbol: "Fish",

		UpstreamName: "Fish",

		Family: super::super::super::Shell::Family::Posix,

		VanillaValue: Some(3),

		VanillaKeys: &["fish"],

		LandType: super::super::super::Shell::LandType::Fish,

		ProfileName: "fish",

		Aliases: &["fish", "fish.exe"],

		Executables: &["fish"],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::super::super::Shell::Integration {
			Script: "fish.fish",
			Kind: super::super::super::Shell::InjectionKind::InitCommand,
		}),

		Upstream: "vs/platform/terminal/common/terminal.ts (PosixShellType.Fish); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Fish); Mountain::Environment::Runtime::Terminal::Computation::Compute",
	},
	super::super::super::Shell::Row {
		ID: "csh",

		Symbol: "Csh",

		UpstreamName: "Csh",

		Family: super::super::super::Shell::Family::Posix,

		VanillaValue: Some(4),

		VanillaKeys: &["csh"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "csh",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (PosixShellType.Csh); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Csh)",
	},
	super::super::super::Shell::Row {
		ID: "ksh",

		Symbol: "Ksh",

		UpstreamName: "Ksh",

		Family: super::super::super::Shell::Family::Posix,

		VanillaValue: Some(5),

		VanillaKeys: &["ksh"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "ksh",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (PosixShellType.Ksh); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Ksh)",
	},
	super::super::super::Shell::Row {
		ID: "zsh",

		Symbol: "Zsh",

		UpstreamName: "Zsh",

		Family: super::super::super::Shell::Family::Posix,

		VanillaValue: Some(6),

		VanillaKeys: &["zsh"],

		LandType: super::super::super::Shell::LandType::Zsh,

		ProfileName: "zsh",

		Aliases: &["zsh", "zsh.exe"],

		Executables: &["zsh"],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::super::super::Shell::Integration {
			Script: "zsh.zsh",
			Kind: super::super::super::Shell::InjectionKind::ZdotDirectory,
		}),

		Upstream: "vs/platform/terminal/common/terminal.ts (PosixShellType.Zsh); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Zsh); Mountain::Environment::Runtime::Terminal::Computation::Compute",
	},
	super::super::super::Shell::Row {
		ID: "cmd",

		Symbol: "CommandPrompt",

		UpstreamName: "CommandPrompt",

		Family: super::super::super::Shell::Family::Windows,

		VanillaValue: Some(7),

		VanillaKeys: &["cmd", "commandprompt"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "Command Prompt",

		Aliases: &["command prompt", "cmd", "cmd.exe"],

		Executables: &["cmd"],

		WindowsExecutables: &[],

		EnvironmentFirst: Some("COMSPEC"),

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (WindowsShellType.CommandPrompt); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.CommandPrompt); Mountain::Environment::Runtime::Terminal::Discovery::ResolveNamedShell",
	},
	super::super::super::Shell::Row {
		ID: "gitbash",

		Symbol: "GitBash",

		UpstreamName: "GitBash",

		Family: super::super::super::Shell::Family::Windows,

		VanillaValue: Some(8),

		VanillaKeys: &["gitbash"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "Git Bash",

		Aliases: &["git bash"],

		Executables: &["bash"],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: true,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (WindowsShellType.GitBash); vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Git Bash; initializeWindowsProfiles: ProfileSource.GitBash); Mountain::Environment::Runtime::Terminal::Discovery::GitBashPath",
	},
	super::super::super::Shell::Row {
		ID: "wsl",

		Symbol: "Wsl",

		UpstreamName: "Wsl",

		Family: super::super::super::Shell::Family::Windows,

		VanillaValue: None,

		VanillaKeys: &[],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "WSL",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (WindowsShellType.Wsl); vs/platform/terminal/node/terminalProfiles.ts (getWslProfiles)",
	},
	super::super::super::Shell::Row {
		ID: "pwsh",

		Symbol: "PowerShell",

		UpstreamName: "PowerShell",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: Some(9),

		VanillaKeys: &["powershell"],

		LandType: super::super::super::Shell::LandType::PowerShell,

		ProfileName: "PowerShell",

		Aliases: &["powershell", "powershell core", "pwsh", "pwsh.exe"],

		Executables: &["pwsh"],

		WindowsExecutables: &["pwsh", "powershell"],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::super::super::Shell::Integration {
			Script: "powershell.ps1",
			Kind: super::super::super::Shell::InjectionKind::PowerShell,
		}),

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.PowerShell); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.PowerShell); Mountain::Environment::Runtime::Terminal::Discovery::ResolveNamedShell",
	},
	super::super::super::Shell::Row {
		ID: "powershell",

		Symbol: "WindowsPowerShell",

		UpstreamName: "PowerShell",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: Some(9),

		VanillaKeys: &[],

		LandType: super::super::super::Shell::LandType::PowerShell,

		ProfileName: "Windows PowerShell",

		Aliases: &["windows powershell", "powershell.exe"],

		Executables: &["powershell"],

		WindowsExecutables: &["powershell"],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: Some(super::super::super::Shell::Integration {
			Script: "powershell.ps1",
			Kind: super::super::super::Shell::InjectionKind::PowerShell,
		}),

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Windows PowerShell; getPowershellPaths); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.PowerShell); Mountain::Environment::Runtime::Terminal::Computation::Compute",
	},
	super::super::super::Shell::Row {
		ID: "python",

		Symbol: "Python",

		UpstreamName: "Python",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: Some(10),

		VanillaKeys: &["python"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "python",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.Python); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Python)",
	},
	super::super::super::Shell::Row {
		ID: "julia",

		Symbol: "Julia",

		UpstreamName: "Julia",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: Some(11),

		VanillaKeys: &["julia"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "julia",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.Julia); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Julia)",
	},
	super::super::super::Shell::Row {
		ID: "nu",

		Symbol: "NuShell",

		UpstreamName: "NuShell",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: Some(12),

		VanillaKeys: &["nushell"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "nu",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.NuShell); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.NuShell)",
	},
	super::super::super::Shell::Row {
		ID: "node",

		Symbol: "Node",

		UpstreamName: "Node",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: Some(13),

		VanillaKeys: &["node"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "node",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.Node); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Node)",
	},
	super::super::super::Shell::Row {
		ID: "xonsh",

		Symbol: "Xonsh",

		UpstreamName: "Xonsh",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: Some(14),

		VanillaKeys: &["xonsh"],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "xonsh",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.Xonsh); vs/workbench/api/common/extHostTypes.ts (TerminalShellType.Xonsh)",
	},
	super::super::super::Shell::Row {
		ID: "claude",

		Symbol: "Claude",

		UpstreamName: "Claude",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: &[],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "claude",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.Claude)",
	},
	super::super::super::Shell::Row {
		ID: "codex",

		Symbol: "Codex",

		UpstreamName: "Codex",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: &[],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "codex",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.Codex)",
	},
	super::super::super::Shell::Row {
		ID: "commandcode",

		Symbol: "CommandCode",

		UpstreamName: "CommandCode",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: &[],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "commandcode",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.CommandCode)",
	},
	super::super::super::Shell::Row {
		ID: "copilot",

		Symbol: "Copilot",

		UpstreamName: "Copilot",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: &[],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "copilot",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.Copilot)",
	},
	super::super::super::Shell::Row {
		ID: "gemini",

		Symbol: "Gemini",

		UpstreamName: "Gemini",

		Family: super::super::super::Shell::Family::General,

		VanillaValue: None,

		VanillaKeys: &[],

		LandType: super::super::super::Shell::LandType::Unknown,

		ProfileName: "gemini",

		Aliases: &[],

		Executables: &[],

		WindowsExecutables: &[],

		EnvironmentFirst: None,

		GitBashProbe: false,

		Integration: None,

		Upstream: "vs/platform/terminal/common/terminal.ts (GeneralShellType.Gemini)",
	},
];
