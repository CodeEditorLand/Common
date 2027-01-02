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

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts (terminal.integrated.enablePersistentSessions)",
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

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts (terminal.integrated.persistentSessionReviveProcess)",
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

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts (terminal.integrated.persistentSessionScrollback)",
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

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts (terminal.integrated.inheritEnv)",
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

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts (terminal.integrated.environmentChangesRelaunch)",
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

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts (terminal.integrated.useWslProfiles)",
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

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts (terminal.integrated.windowsUseConptyDll)",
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

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts (terminal.integrated.shellIntegration.enabled)",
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

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts (terminal.integrated.shellIntegration.timeout)",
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

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts (terminal.integrated.shellIntegration.environmentReporting)",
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

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts (terminal.integrated.defaultProfile); vs/platform/terminal/common/terminal.ts (TerminalSettingId.DefaultProfileLinux/DefaultProfileMacOs/DefaultProfileWindows)",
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

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts (terminal.integrated.profiles); vs/platform/terminal/common/terminal.ts (TerminalSettingId.ProfilesLinux/ProfilesMacOs/ProfilesWindows)",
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

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts (terminal.integrated.automationProfile); vs/platform/terminal/common/terminal.ts (TerminalSettingId.AutomationProfileLinux/AutomationProfileMacOs/AutomationProfileWindows)",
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

		Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts (terminal.integrated.agentHostProfile); vs/platform/terminal/common/terminal.ts (TerminalSettingId.AgentHostProfileLinux/AgentHostProfileMacOs/AgentHostProfileWindows)",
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

		Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts (terminal.integrated.env); vs/platform/terminal/common/terminal.ts (TerminalSettingId.EnvLinux/EnvMacOs/EnvWindows)",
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

		Upstream: "Common::Terminal::Resolve::ResolveDefaultProfile (legacy terminal.integrated.shell; upstream deprecates in favor of defaultProfile)",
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

		Upstream: "Common::Terminal::Resolve::ResolveDefaultProfile (legacy terminal.integrated.shellArgs; upstream deprecates in favor of defaultProfile)",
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

		Upstream: "Mountain::IPC::CommandRuntime::Runtime::Execute; Common::IPC::Channel::Wire::Terminal_Layout_Info (terminal:layoutInfo)",
	},
];
