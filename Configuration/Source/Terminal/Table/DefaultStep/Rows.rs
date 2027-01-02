//! # Common::Terminal::Table::DefaultStep::Rows: The ordered platform-default resolution steps and their fallback rows

/// The ordered platform-default resolution steps and their fallback rows.
pub const Const: &[super::super::super::DefaultStep::Row] = &[
	super::super::super::DefaultStep::Row {
		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Order: 0,

		Kind: super::super::super::DefaultStep::Kind::Path,

		Value: "pwsh",

		Profile: "PowerShell",

		Name: "PowerShell",

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: PowerShell); Common::Terminal::Resolve::PlatformDefaultProfile (order)",
	},
	super::super::super::DefaultStep::Row {
		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Order: 1,

		Kind: super::super::super::DefaultStep::Kind::Path,

		Value: "powershell",

		Profile: "Windows PowerShell",

		Name: "Windows PowerShell",

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Windows PowerShell); Common::Terminal::Resolve::PlatformDefaultProfile (order)",
	},
	super::super::super::DefaultStep::Row {
		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Order: 2,

		Kind: super::super::super::DefaultStep::Kind::Path,

		Value: "cmd",

		Profile: "Command Prompt",

		Name: "Command Prompt",

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (detectAvailableWindowsProfiles: Command Prompt); Common::Terminal::Resolve::PlatformDefaultProfile (order)",
	},
	super::super::super::DefaultStep::Row {
		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Order: 3,

		Kind: super::super::super::DefaultStep::Kind::Environment,

		Value: "COMSPEC",

		Profile: "Command Prompt",

		Name: "Command Prompt",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (COMSPEC fallback)",
	},
	super::super::super::DefaultStep::Row {
		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Order: 4,

		Kind: super::super::super::DefaultStep::Kind::Fallback,

		Value: "cmd.exe",

		Profile: "Command Prompt",

		Name: "Command Prompt",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (cmd.exe fallback)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 0,

		Kind: super::super::super::DefaultStep::Kind::Environment,

		Value: "SHELL",

		Profile: "",

		Name: "",

		Upstream: "vs/platform/terminal/node/terminalProfiles.ts (getLoginShells); Common::Terminal::Resolve::PlatformDefaultProfile (SHELL)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 1,

		Kind: super::super::super::DefaultStep::Kind::Path,

		Value: "bash",

		Profile: "bash",

		Name: "bash",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (PATH order)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 2,

		Kind: super::super::super::DefaultStep::Kind::Path,

		Value: "zsh",

		Profile: "zsh",

		Name: "zsh",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (PATH order)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 3,

		Kind: super::super::super::DefaultStep::Kind::Path,

		Value: "fish",

		Profile: "fish",

		Name: "fish",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (PATH order)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 4,

		Kind: super::super::super::DefaultStep::Kind::Path,

		Value: "sh",

		Profile: "sh",

		Name: "sh",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (PATH order)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 5,

		Kind: super::super::super::DefaultStep::Kind::Absolute,

		Value: "/bin/bash",

		Profile: "bash",

		Name: "bash",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (absolute candidates)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 6,

		Kind: super::super::super::DefaultStep::Kind::Absolute,

		Value: "/bin/zsh",

		Profile: "zsh",

		Name: "zsh",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (absolute candidates)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 7,

		Kind: super::super::super::DefaultStep::Kind::Absolute,

		Value: "/usr/bin/fish",

		Profile: "fish",

		Name: "fish",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (absolute candidates)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 8,

		Kind: super::super::super::DefaultStep::Kind::Absolute,

		Value: "/bin/sh",

		Profile: "sh",

		Name: "sh",

		Upstream: "Common::Terminal::Resolve::PlatformDefaultProfile (absolute candidates)",
	},
	super::super::super::DefaultStep::Row {
		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Order: 9,

		Kind: super::super::super::DefaultStep::Kind::Fallback,

		Value: "sh",

		Profile: "sh",

		Name: "sh",

		Upstream: "Common::Terminal::Resolve::ResolveDefaultProfile (sh fallback)",
	},
];
