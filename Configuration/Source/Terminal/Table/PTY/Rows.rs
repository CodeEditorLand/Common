//! # Common::Terminal::Table::PTY::Rows: The PTY backends

/// The PTY backends.
pub const Const: &[super::super::super::PTY::Row] = &[
	super::super::super::PTY::Row {
		ID: "portable-pty",

		Symbol: "PortablePTY",

		Status: super::super::super::PTY::Status::Implemented,

		Platforms: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Owner: "Mountain/TerminalProvider::CreateTerminal",

		Spawn: "portable_pty::NativePtySystem::openpty + CommandBuilder::spawn_command",

		Upstream: "Mountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::CreateTerminal",
	},
	super::super::super::PTY::Row {
		ID: "node-pty",

		Symbol: "NodePTY",

		Status: super::super::super::PTY::Status::UpstreamOnly,

		Platforms: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Owner: "VS Code ptyHost (vs/platform/terminal/node/terminalProcess.ts)",

		Spawn: "node-pty spawn(executable, args, options)",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts (TerminalProcess: node-pty spawn)",
	},
	super::super::super::PTY::Row {
		ID: "conpty",

		Symbol: "ConPTY",

		Status: super::super::super::PTY::Status::UpstreamOnly,

		Platforms:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Owner: "node-pty Windows backend",

		Spawn: "node-pty useConpty (Windows build >= 18309)",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts (TerminalProcess: useConpty/useConptyDll)",
	},
	super::super::super::PTY::Row {
		ID: "winpty",

		Symbol: "WinPTY",

		Status: super::super::super::PTY::Status::Removed,

		Platforms:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Owner: "removed upstream",

		Spawn: "",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts (TerminalProcess: Winpty has been removed)",
	},
];
