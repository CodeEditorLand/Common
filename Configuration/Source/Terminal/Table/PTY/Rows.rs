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

		Upstream: "Land TerminalProvider/Contract/ImplTerminalProvider/Lifecycle/CreateTerminal.rs:259-276",
	},
	super::super::super::PTY::Row {
		ID: "node-pty",

		Symbol: "NodePTY",

		Status: super::super::super::PTY::Status::UpstreamOnly,

		Platforms: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Owner: "VS Code ptyHost (vs/platform/terminal/node/terminalProcess.ts)",

		Spawn: "node-pty spawn(executable, args, options)",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts:23,322",
	},
	super::super::super::PTY::Row {
		ID: "conpty",

		Symbol: "ConPTY",

		Status: super::super::super::PTY::Status::UpstreamOnly,

		Platforms:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Owner: "node-pty Windows backend",

		Spawn: "node-pty useConpty (Windows build >= 18309)",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts:161-162",
	},
	super::super::super::PTY::Row {
		ID: "winpty",

		Symbol: "WinPTY",

		Status: super::super::super::PTY::Status::Removed,

		Platforms:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Owner: "removed upstream",

		Spawn: "",

		Upstream: "vs/platform/terminal/node/terminalProcess.ts:257 (Winpty has been removed)",
	},
];
