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

		Upstream: "vs/base/common/processes.ts (sanitizeProcessEnvironment); Mountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::CreateTerminal (strips VSCODE_*)",
	},
	super::super::super::Environment::Row {
		Key: "ELECTRON_",

		Symbol: "ElectronPrefix",

		Value: "",

		Kind: super::super::super::Environment::Kind::StripPrefix,

		Layer: super::super::super::Environment::Layer::Inherited,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/base/common/processes.ts (sanitizeProcessEnvironment); Mountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::CreateTerminal (strips ELECTRON_*)",
	},
	super::super::super::Environment::Row {
		Key: "TERM_PROGRAM",

		Symbol: "TermProgram",

		Value: "vscode",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::Identity,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts (addTerminalEnvironmentKeys)",
	},
	super::super::super::Environment::Row {
		Key: "TERM_PROGRAM_VERSION",

		Symbol: "TermProgramVersion",

		Value: "<version>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::Identity,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts (addTerminalEnvironmentKeys)",
	},
	super::super::super::Environment::Row {
		Key: "COLORTERM",

		Symbol: "Colorterm",

		Value: "truecolor",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::Identity,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts (addTerminalEnvironmentKeys)",
	},
	super::super::super::Environment::Row {
		Key: "LANG",

		Symbol: "Lang",

		Value: "<locale>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::Identity,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts (addTerminalEnvironmentKeys)",
	},
	super::super::super::Environment::Row {
		Key: "TERM",

		Symbol: "Term",

		Value: "xterm-256color",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::TerminalType,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/ptyService.ts (node-pty xterm-256color); Mountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::CreateTerminal",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_NONCE",

		Symbol: "VSCodeNonce",

		Value: "<nonce>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::Nonce,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (getShellIntegrationInjection: envMixin VSCODE_NONCE)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_INJECTION",

		Symbol: "VSCodeInjection",

		Value: "1",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (getShellIntegrationInjection: envMixin VSCODE_INJECTION)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_SHELL_ENV_REPORTING",

		Symbol: "VSCodeShellEnvironmentReporting",

		Value: "PATH,VIRTUAL_ENV,HOME,SHELL,PWD",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (getShellIntegrationInjection: scopedDownShellEnvs)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_STABLE",

		Symbol: "VSCodeStable",

		Value: "<1|0>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (getShellIntegrationInjection: VSCODE_STABLE)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_SHELL_LOGIN",

		Symbol: "VSCodeShellLogin",

		Value: "1",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (getShellIntegrationInjection: VSCODE_SHELL_LOGIN)",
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

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (getShellIntegrationInjection: VSCODE_A11Y_MODE)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_PATH_PREFIX",

		Symbol: "VSCodePathPrefix",

		Value: "<prepends>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (addEnvMixinPathPrefix)",
	},
	super::super::super::Environment::Row {
		Key: "ZDOTDIR",

		Symbol: "ZdotDirectory",

		Value: "<temp>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: true,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (getShellIntegrationInjection: ZDOTDIR); Mountain::Environment::Runtime::Terminal::Computation::Compute (zsh ZDOTDIR)",
	},
	super::super::super::Environment::Row {
		Key: "USER_ZDOTDIR",

		Symbol: "UserZdotDirectory",

		Value: "<original>",

		Kind: super::super::super::Environment::Kind::Dynamic,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Unix,

		Implemented: false,

		Upstream: "vs/platform/terminal/node/terminalEnvironment.ts (getShellIntegrationInjection: USER_ZDOTDIR)",
	},
	super::super::super::Environment::Row {
		Key: "VSCODE_SHELL_INTEGRATION",

		Symbol: "VSCodeShellIntegration",

		Value: "1",

		Kind: super::super::super::Environment::Kind::Set,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "Element/Mountain/scripts/shell-integration/{bash.rc,fish.fish,powershell.ps1,zsh.zsh} (VSCODE_SHELL_INTEGRATION); Mountain::Environment::Runtime::Terminal::Computation::Compute",
	},
	super::super::super::Environment::Row {
		Key: "LAND_SHELL_INTEGRATION",

		Symbol: "LandShellIntegrationGate",

		Value: "0",

		Kind: super::super::super::Environment::Kind::Gate,

		Layer: super::super::super::Environment::Layer::ShellIntegration,

		Platform: super::super::super::Platform::TerminalPlatformEnumType::Any,

		Implemented: true,

		Upstream: "Mountain::Environment::Runtime::Terminal::Computation::Compute (LAND_SHELL_INTEGRATION=0 disables injection)",
	},
];
