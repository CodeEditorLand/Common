//! # Common::Terminal::Table::Environment::Rows: The terminal environment facts and merge layers

/// The terminal environment facts and merge layers.
pub const Const: &[super::super::super::Environment::Row] = &[
	super::super::super::Environment::Row {
		Key: "VSCODE_",

		Symbol: "VSCodePrefix",

		Value: "",

		Kind: super::super::super::Environment::Kind::StripPrefix,

		Layer: super::super::super::Environment::Layer::Inherited,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/base/common/processes.ts:123-136 (sanitizeProcessEnvironment); Land TerminalProvider/Contract/ImplTerminalProvider/Lifecycle/CreateTerminal.rs strips VSCODE_*",
	},
	super::super::super::Environment::Row {
		Key: "ELECTRON_",

		Symbol: "ElectronPrefix",

		Value: "",

		Kind: super::super::super::Environment::Kind::StripPrefix,

		Layer: super::super::super::Environment::Layer::Inherited,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/base/common/processes.ts:123-136 (sanitizeProcessEnvironment); Land TerminalProvider/Contract/ImplTerminalProvider/Lifecycle/CreateTerminal.rs strips ELECTRON_*",
	},
	super::super::super::Environment::Row {
		Key: "TERM_PROGRAM",

		Symbol: "TermProgram",

		Value: "vscode",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::Identity,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)",
	},
	super::super::super::Environment::Row {
		Key: "TERM_PROGRAM_VERSION",

		Symbol: "TermProgramVersion",

		Value: "<version>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::Identity,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)",
	},
	super::super::super::Environment::Row {
		Key: "COLORTERM",

		Symbol: "Colorterm",

		Value: "truecolor",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::Identity,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)",
	},
	super::super::super::Environment::Row {
		Key: "LANG",

		Symbol: "Lang",

		Value: "<locale>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::Identity,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)",
	},
	super::super::super::Environment::Row {
		Key: "TERM",

		Symbol: "Term",

		Value: "xterm-256color",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::TerminalType,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/ptyService.ts (node-pty xterm-256color); Land TerminalProvider/Contract/ImplTerminalProvider/Lifecycle/CreateTerminal.rs",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_NONCE",

		Symbol: "VSCodeNonce",

		Value: "<nonce>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::Nonce,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:91-93 (envMixin VSCODE_NONCE)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_INJECTION",

		Symbol: "VSCodeInjection",

		Value: "1",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:87-89 (envMixin VSCODE_INJECTION)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_SHELL_ENV_REPORTING",

		Symbol: "VSCodeShellEnvironmentReporting",

		Value: "PATH,VIRTUAL_ENV,HOME,SHELL,PWD",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:94-105 (scopedDownShellEnvs)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_STABLE",

		Symbol: "VSCodeStable",

		Value: "<1|0>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:122,137,159,193",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_SHELL_LOGIN",

		Symbol: "VSCodeShellLogin",

		Value: "1",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:128,150,199",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_A11Y_MODE",

		Symbol: "VSCodeAccessibilityMode",

		Value: "<0|1>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform:
			super::super::super::Platform::TerminalPlatformEnumType::Windows,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:110",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_PATH_PREFIX",

		Symbol: "VSCodePathPrefix",

		Value: "<prepends>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:291-313 (addEnvMixinPathPrefix)",
	},
	super::super::super::Environment::Row {
		Key: "ZDOTDIR",

		Symbol: "ZdotDirectory",

		Value: "<temp>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:252; Land Terminal/Computation/Compute.rs zsh ZDOTDIR",
	},
	super::super::super::Environment::Row {
		Key: "USER_ZDOTDIR",

		Symbol: "UserZdotDirectory",

		Value: "<original>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:253-254",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_SHELL_INTEGRATION",

		Symbol: "VSCodeShellIntegration",

		Value: "1",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "Land Mountain/scripts/shell-integration/*.sh|*.fish|*.ps1 read VSCODE_SHELL_INTEGRATION; Land Terminal/Computation/Compute.rs",
	},
	super::super::super::Environment::Row {
		Key: "LAND_SHELL_INTEGRATION",

		Symbol: "LandShellIntegrationGate",

		Value: "0",

		Kind: super::super::super::Environment::Kind::Gate,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "Land Terminal/Computation/Compute.rs:9-16 (LAND_SHELL_INTEGRATION=0 disables injection)",
	},
];
