//! # Common::Terminal::Table::Persistence::Rows: The terminal persistence and settings rows

/// The terminal persistence and settings rows.
pub const Const: &[super::super::super::Persistence::Row] = &[
	super::super::super::Persistence::Row {
		ID: "EnablePersistentSessions",

		Symbol: "EnablePersistentSessions",

		Key: "terminal.integrated.enablePersistentSessions",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (layout storage)",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:567-571",
	},
	super::super::super::Persistence::Row {
		ID: "PersistentSessionReviveProcess",

		Symbol: "PersistentSessionReviveProcess",

		Key: "terminal.integrated.persistentSessionReviveProcess",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::String,

		Default: "onExit",

		EnumValues: &["onExit", "onExitAndWindowClose", "never"],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (layout storage)",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:572-582",
	},
	super::super::super::Persistence::Row {
		ID: "PersistentSessionScrollback",

		Symbol: "PersistentSessionScrollback",

		Key: "terminal.integrated.persistentSessionScrollback",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Number,

		Default: "100",

		EnumValues: &[],

		Scope: "application",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (layout storage)",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:401-406",
	},
	super::super::super::Persistence::Row {
		ID: "InheritEnv",

		Symbol: "InheritEnvironment",

		Key: "terminal.integrated.inheritEnv",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: &[],

		Scope: "application",

		Implemented: false,

		Owner: "Mountain/TerminalProvider",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:395-400",
	},
	super::super::super::Persistence::Row {
		ID: "EnvironmentChangesRelaunch",

		Symbol: "EnvironmentChangesRelaunch",

		Key: "terminal.integrated.environmentChangesRelaunch",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:487-491",
	},
	super::super::super::Persistence::Row {
		ID: "UseWslProfiles",

		Symbol: "UseWslProfiles",

		Key: "terminal.integrated.useWslProfiles",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (WSL profiles not implemented)",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:390-394",
	},
	super::super::super::Persistence::Row {
		ID: "WindowsUseConptyDll",

		Symbol: "WindowsUseConptyDll",

		Key: "terminal.integrated.windowsUseConptyDll",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (portable-pty backend)",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:497-502",
	},
	super::super::super::Persistence::Row {
		ID: "ShellIntegrationEnabled",

		Symbol: "ShellIntegrationEnabled",

		Key: "terminal.integrated.shellIntegration.enabled",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Boolean,

		Default: "true",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider (LAND_SHELL_INTEGRATION gate instead)",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:634-639",
	},
	super::super::super::Persistence::Row {
		ID: "ShellIntegrationTimeout",

		Symbol: "ShellIntegrationTimeout",

		Key: "terminal.integrated.shellIntegration.timeout",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Integer,

		Default: "-1",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:653-660",
	},
	super::super::super::Persistence::Row {
		ID: "ShellIntegrationEnvironmentReporting",

		Symbol: "ShellIntegrationEnvironmentReporting",

		Key: "terminal.integrated.shellIntegration.environmentReporting",

		Kind: super::super::super::Persistence::Kind::Setting,

		ValueType: super::super::super::Persistence::ValueType::Dynamic,

		Default: "<product.quality != stable>",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "Mountain/TerminalProvider",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:667-671",
	},
	super::super::super::Persistence::Row {
		ID: "DefaultProfile",

		Symbol: "DefaultProfile",

		Key: "terminal.integrated.defaultProfile",

		Kind: super::super::super::Persistence::Kind::PlatformSetting,

		ValueType: super::super::super::Persistence::ValueType::String,

		Default: "null",

		EnumValues: &[],

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:454-477; vs/platform/terminal/common/terminal.ts:40-42",
	},
	super::super::super::Persistence::Row {
		ID: "Profiles",

		Symbol: "Profiles",

		Key: "terminal.integrated.profiles",

		Kind: super::super::super::Persistence::Kind::PlatformSetting,

		ValueType: super::super::super::Persistence::ValueType::Object,

		Default: "{}",

		EnumValues: &[],

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:228-249; vs/platform/terminal/common/terminal.ts:37-39",
	},
	super::super::super::Persistence::Row {
		ID: "AutomationProfile",

		Symbol: "AutomationProfile",

		Key: "terminal.integrated.automationProfile",

		Kind: super::super::super::Persistence::Kind::PlatformSetting,

		ValueType: super::super::super::Persistence::ValueType::Object,

		Default: "null",

		EnumValues: &[],

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:135-170; vs/platform/terminal/common/terminal.ts:31-33",
	},
	super::super::super::Persistence::Row {
		ID: "AgentHostProfile",

		Symbol: "AgentHostProfile",

		Key: "terminal.integrated.agentHostProfile",

		Kind: super::super::super::Persistence::Kind::PlatformSetting,

		ValueType: super::super::super::Persistence::ValueType::Object,

		Default: "null",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "not consumed",

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:171-227; vs/platform/terminal/common/terminal.ts:34-36",
	},
	super::super::super::Persistence::Row {
		ID: "Env",

		Symbol: "Environment",

		Key: "terminal.integrated.env",

		Kind: super::super::super::Persistence::Kind::PlatformSetting,

		ValueType: super::super::super::Persistence::ValueType::Object,

		Default: "{}",

		EnumValues: &[],

		Scope: "window",

		Implemented: false,

		Owner: "not consumed",

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:470-486; vs/platform/terminal/common/terminal.ts:95-97",
	},
	super::super::super::Persistence::Row {
		ID: "Shell",

		Symbol: "Shell",

		Key: "terminal.integrated.shell",

		Kind: super::super::super::Persistence::Kind::LegacySetting,

		ValueType: super::super::super::Persistence::ValueType::String,

		Default: "",

		EnumValues: &[],

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "Land legacy support in Terminal/Profiles/ResolveDefaultProfile.rs; upstream deprecates in favor of defaultProfile",
	},
	super::super::super::Persistence::Row {
		ID: "ShellArgs",

		Symbol: "ShellArguments",

		Key: "terminal.integrated.shellArgs",

		Kind: super::super::super::Persistence::Kind::LegacySetting,

		ValueType: super::super::super::Persistence::ValueType::Array,

		Default: "[]",

		EnumValues: &[],

		Scope: "window",

		Implemented: true,

		Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles",

		Upstream: "Land legacy support in Terminal/Profiles/ResolveDefaultProfile.rs; upstream deprecates in favor of defaultProfile",
	},
	super::super::super::Persistence::Row {
		ID: "TerminalLayoutInfo",

		Symbol: "TerminalLayoutInfo",

		Key: "",

		Kind: super::super::super::Persistence::Kind::StorageKey,

		ValueType: super::super::super::Persistence::ValueType::Object,

		Default: "null",

		EnumValues: &[],

		Scope: "workspace",

		Implemented: true,

		Owner: "Common::IPC::Channel::Wire::Terminal_Layout_Info",

		Upstream: "Land IPC/CommandRuntime/Runtime/Execute.rs:788-817,962-983; Common Workbench/IPC/Channel.rs:1329",
	},
];
