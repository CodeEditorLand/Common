//! # Common::Terminal::Table::OSC::Rows: The upstream OSC shell-integration sequences

/// The upstream OSC shell-integration sequences.
pub const Const: &[super::super::super::OSC::Row] = &[
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::FinalTerm,

		Ps: 133,

		Code: "A",

		LandCode: "A",

		Symbol: "FinalTerm_PromptStart",

		Action: super::super::super::OSC::Action::PromptStart,

		Format: "OSC 133 ; A ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (FinalTermOscPt.PromptStart)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::FinalTerm,

		Ps: 133,

		Code: "B",

		LandCode: "B",

		Symbol: "FinalTerm_CommandStart",

		Action: super::super::super::OSC::Action::CommandStart,

		Format: "OSC 133 ; B ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (FinalTermOscPt.CommandStart)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::FinalTerm,

		Ps: 133,

		Code: "C",

		LandCode: "C",

		Symbol: "FinalTerm_CommandExecuted",

		Action: super::super::super::OSC::Action::CommandExecuted,

		Format: "OSC 133 ; C ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (FinalTermOscPt.CommandExecuted)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::FinalTerm,

		Ps: 133,

		Code: "D",

		LandCode: "D",

		Symbol: "FinalTerm_CommandFinished",

		Action: super::super::super::OSC::Action::CommandFinished,

		Format: "OSC 133 ; D [; <ExitCode>] ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (FinalTermOscPt.CommandFinished)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "A",

		LandCode: "A",

		Symbol: "VSCode_PromptStart",

		Action: super::super::super::OSC::Action::PromptStart,

		Format: "OSC 633 ; A ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.PromptStart)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "B",

		LandCode: "B",

		Symbol: "VSCode_CommandStart",

		Action: super::super::super::OSC::Action::CommandStart,

		Format: "OSC 633 ; B ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.CommandStart)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "C",

		LandCode: "C",

		Symbol: "VSCode_CommandExecuted",

		Action: super::super::super::OSC::Action::CommandExecuted,

		Format: "OSC 633 ; C ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.CommandExecuted)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "D",

		LandCode: "D",

		Symbol: "VSCode_CommandFinished",

		Action: super::super::super::OSC::Action::CommandFinished,

		Format: "OSC 633 ; D [; <ExitCode>] ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.CommandFinished)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "E",

		LandCode: "E",

		Symbol: "VSCode_CommandLine",

		Action: super::super::super::OSC::Action::CommandLine,

		Format: "OSC 633 ; E [; <CommandLine> [; <Nonce>]] ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::Optional,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.CommandLine)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "F",

		LandCode: "F",

		Symbol: "VSCode_ContinuationStart",

		Action: super::super::super::OSC::Action::ContinuationStart,

		Format: "OSC 633 ; F ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.ContinuationStart)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "G",

		LandCode: "G",

		Symbol: "VSCode_ContinuationEnd",

		Action: super::super::super::OSC::Action::ContinuationEnd,

		Format: "OSC 633 ; G ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.ContinuationEnd)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "H",

		LandCode: "H",

		Symbol: "VSCode_RightPromptStart",

		Action: super::super::super::OSC::Action::RightPromptStart,

		Format: "OSC 633 ; H ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.RightPromptStart)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "I",

		LandCode: "I",

		Symbol: "VSCode_RightPromptEnd",

		Action: super::super::super::OSC::Action::RightPromptEnd,

		Format: "OSC 633 ; I ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.RightPromptEnd)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "P",

		LandCode: "P",

		Symbol: "VSCode_Property",

		Action: super::super::super::OSC::Action::Property,

		Format: "OSC 633 ; P ; <Property>=<Value> ST",

		LandFormat: "OSC 633 ; P ; cwd=<path> ST",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.Property)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "SetMark",

		LandCode: "SetMark",

		Symbol: "VSCode_SetMark",

		Action: super::super::super::OSC::Action::SetMark,

		Format: "OSC 633 ; SetMark [; Id=<string>] [; Hidden] ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.SetMark)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvJson",

		LandCode: "EnvJSON",

		Symbol: "VSCode_EnvironmentJSON",

		Action: super::super::super::OSC::Action::EnvironmentJSON,

		Format: "OSC 633 ; EnvJson ; <Environment> ; <Nonce> ST",

		LandFormat: "OSC 633 ; EnvJSON ; <Environment> ; <Nonce> ST",

		Nonce: super::super::super::OSC::Nonce::Required,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.EnvJson); Sky::Bridge::InstallProgressTerminalWorkSpace::Value::OSC::OSCEnvJSONPattern and Sky::Bridge::InstallProgressTerminalWorkSpace::Function::ShellIntegration::NotifyShellOSC (EnvJSON compatibility)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvSingleDelete",

		LandCode: "EnvSingleDelete",

		Symbol: "VSCode_EnvironmentDelete",

		Action: super::super::super::OSC::Action::EnvironmentDelete,

		Format: "OSC 633 ; EnvSingleDelete ; <EnvironmentKey> ; <EnvironmentValue> [; <Nonce>] ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::Optional,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.EnvSingleDelete)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvSingleStart",

		LandCode: "EnvSingleStart",

		Symbol: "VSCode_EnvironmentStart",

		Action: super::super::super::OSC::Action::EnvironmentStart,

		Format: "OSC 633 ; EnvSingleStart ; <Clear> [; <Nonce>] ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::Optional,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.EnvSingleStart)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvSingleEntry",

		LandCode: "EnvSingleEntry",

		Symbol: "VSCode_EnvironmentEntry",

		Action: super::super::super::OSC::Action::EnvironmentEntry,

		Format: "OSC 633 ; EnvSingleEntry ; <EnvironmentKey> ; <EnvironmentValue> [; <Nonce>] ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::Optional,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.EnvSingleEntry)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::VSCode,

		Ps: 633,

		Code: "EnvSingleEnd",

		LandCode: "EnvSingleEnd",

		Symbol: "VSCode_EnvironmentEnd",

		Action: super::super::super::OSC::Action::EnvironmentEnd,

		Format: "OSC 633 ; EnvSingleEnd [; <Nonce>] ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::Optional,

		Handled: true,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (VSCodeOscPt.EnvSingleEnd)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::ITerm,

		Ps: 1337,

		Code: "SetMark",

		LandCode: "SetMark",

		Symbol: "ITerm_SetMark",

		Action: super::super::super::OSC::Action::SetMark,

		Format: "OSC 1337 ; SetMark ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (ITermOscPt.SetMark)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::ITerm,

		Ps: 1337,

		Code: "CurrentDir",

		LandCode: "CurrentDir",

		Symbol: "ITerm_CurrentDirectory",

		Action: super::super::super::OSC::Action::CurrentDirectory,

		Format: "OSC 1337 ; CurrentDir=<Cwd> ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (ITermOscPt.CurrentDir)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::SetCWD,

		Ps: 7,

		Code: "",

		LandCode: "",

		Symbol: "SetCWD",

		Action: super::super::super::OSC::Action::CurrentDirectory,

		Format: "OSC 7 ; scheme://cwd ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (ShellIntegrationAddon._doHandleSetCwd)",
	},
	super::super::super::OSC::Row {
		Protocol: super::super::super::OSC::Protocol::SetWindowsFriendlyCWD,

		Ps: 9,

		Code: "9",

		LandCode: "9",

		Symbol: "SetWindowsFriendlyCWD",

		Action: super::super::super::OSC::Action::SetWindowsFriendlyCWD,

		Format: "OSC 9 ; 9 ; <cwd> ST",

		LandFormat: "",

		Nonce: super::super::super::OSC::Nonce::None,

		Handled: false,

		Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts (ShellIntegrationAddon._doHandleSetWindowsFriendlyCwd)",
	},
];
