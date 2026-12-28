/**
 * # TerminalRegistry: generated terminal profile, shell, environment, OSC, PTY and persistence registry
 *
 * Projected from `Common::Terminal::Table` by `Maintain Codegen TerminalRegistry`.
 * Do not edit by hand.
 */

export type TerminalPlatform = "Any" | "Windows" | "Unix";

export type TerminalShellFamily = "Posix" | "Windows" | "General";

export type TerminalShellLandType =
	| "Unknown"
	| "Bash"
	| "Fish"
	| "PowerShell"
	| "Zsh";

export type TerminalInjectionKind =
	| "ArgsAfter"
	| "InitCommand"
	| "ZdotDir"
	| "PowerShell";

export interface TerminalIntegration {
	readonly Script: string;

	readonly Kind: TerminalInjectionKind;
}

export interface TerminalShellRow {
	readonly ID: string;

	readonly Symbol: string;

	readonly UpstreamName: string;

	readonly Family: TerminalShellFamily;

	readonly VanillaValue: number | null;

	readonly VanillaKeys: readonly string[];

	readonly LandType: TerminalShellLandType;

	readonly ProfileName: string;

	readonly Aliases: readonly string[];

	readonly Executables: readonly string[];

	readonly WindowsExecutables: readonly string[];

	readonly EnvironmentFirst: string | null;

	readonly GitBashProbe: boolean;

	readonly Integration: TerminalIntegration | null;

	readonly Upstream: string;
}

export const TerminalShells: readonly TerminalShellRow[] = [
	{ ID: "sh", Symbol: "Sh", UpstreamName: "Sh", Family: "Posix", VanillaValue: 1, VanillaKeys: ["sh"], LandType: "Unknown", ProfileName: "sh", Aliases: ["sh", "sh.exe"], Executables: ["sh"], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Sh); vs/workbench/api/common/extHostTypes.ts:861-876 (TerminalShellType.Sh)" },
	{ ID: "bash", Symbol: "Bash", UpstreamName: "Bash", Family: "Posix", VanillaValue: 2, VanillaKeys: ["bash"], LandType: "Bash", ProfileName: "bash", Aliases: ["bash", "bash.exe"], Executables: ["bash"], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: { Script: "bash.rc", Kind: "ArgsAfter" }, Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Bash); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Computation/Compute.rs" },
	{ ID: "fish", Symbol: "Fish", UpstreamName: "Fish", Family: "Posix", VanillaValue: 3, VanillaKeys: ["fish"], LandType: "Fish", ProfileName: "fish", Aliases: ["fish", "fish.exe"], Executables: ["fish"], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: { Script: "fish.fish", Kind: "InitCommand" }, Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Fish); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Computation/Compute.rs" },
	{ ID: "csh", Symbol: "Csh", UpstreamName: "Csh", Family: "Posix", VanillaValue: 4, VanillaKeys: ["csh"], LandType: "Unknown", ProfileName: "csh", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Csh); vs/workbench/api/common/extHostTypes.ts:861-876" },
	{ ID: "ksh", Symbol: "Ksh", UpstreamName: "Ksh", Family: "Posix", VanillaValue: 5, VanillaKeys: ["ksh"], LandType: "Unknown", ProfileName: "ksh", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Ksh); vs/workbench/api/common/extHostTypes.ts:861-876" },
	{ ID: "zsh", Symbol: "Zsh", UpstreamName: "Zsh", Family: "Posix", VanillaValue: 6, VanillaKeys: ["zsh"], LandType: "Zsh", ProfileName: "zsh", Aliases: ["zsh", "zsh.exe"], Executables: ["zsh"], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: { Script: "zsh.zsh", Kind: "ZdotDir" }, Upstream: "vs/platform/terminal/common/terminal.ts:144-152 (PosixShellType.Zsh); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Computation/Compute.rs" },
	{ ID: "cmd", Symbol: "CommandPrompt", UpstreamName: "CommandPrompt", Family: "Windows", VanillaValue: 7, VanillaKeys: ["cmd", "commandprompt"], LandType: "Unknown", ProfileName: "Command Prompt", Aliases: ["command prompt", "cmd", "cmd.exe"], Executables: ["cmd"], WindowsExecutables: [], EnvironmentFirst: "COMSPEC", GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:153-157 (WindowsShellType.CommandPrompt); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Discovery/ResolveNamedShell.rs" },
	{ ID: "gitbash", Symbol: "GitBash", UpstreamName: "GitBash", Family: "Windows", VanillaValue: 8, VanillaKeys: ["gitbash"], LandType: "Unknown", ProfileName: "Git Bash", Aliases: ["git bash"], Executables: ["bash"], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: true, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:153-157 (WindowsShellType.GitBash); vs/platform/terminal/node/terminalProfiles.ts:111-115,296-301; Land Terminal/Discovery/GitBashPath.rs" },
	{ ID: "wsl", Symbol: "Wsl", UpstreamName: "Wsl", Family: "Windows", VanillaValue: null, VanillaKeys: [], LandType: "Unknown", ProfileName: "WSL", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:153-157 (WindowsShellType.Wsl); vs/platform/terminal/node/terminalProfiles.ts:357-399" },
	{ ID: "pwsh", Symbol: "PowerShell", UpstreamName: "PowerShell", Family: "General", VanillaValue: 9, VanillaKeys: ["powershell"], LandType: "PowerShell", ProfileName: "PowerShell", Aliases: ["powershell", "powershell core", "pwsh", "pwsh.exe"], Executables: ["pwsh"], WindowsExecutables: ["pwsh", "powershell"], EnvironmentFirst: null, GitBashProbe: false, Integration: { Script: "powershell.ps1", Kind: "PowerShell" }, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.PowerShell); vs/workbench/api/common/extHostTypes.ts:861-876 (TerminalShellType.PowerShell); Land Terminal/Discovery/ResolveNamedShell.rs" },
	{ ID: "powershell", Symbol: "WindowsPowerShell", UpstreamName: "PowerShell", Family: "General", VanillaValue: 9, VanillaKeys: [], LandType: "PowerShell", ProfileName: "Windows PowerShell", Aliases: ["windows powershell", "powershell.exe"], Executables: ["powershell"], WindowsExecutables: ["powershell"], EnvironmentFirst: null, GitBashProbe: false, Integration: { Script: "powershell.ps1", Kind: "PowerShell" }, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:106-110 (Windows PowerShell); vs/workbench/api/common/extHostTypes.ts:861-876; Land Terminal/Computation/Compute.rs" },
	{ ID: "python", Symbol: "Python", UpstreamName: "Python", Family: "General", VanillaValue: 10, VanillaKeys: ["python"], LandType: "Unknown", ProfileName: "python", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Python); vs/workbench/api/common/extHostTypes.ts:861-876" },
	{ ID: "julia", Symbol: "Julia", UpstreamName: "Julia", Family: "General", VanillaValue: 11, VanillaKeys: ["julia"], LandType: "Unknown", ProfileName: "julia", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Julia); vs/workbench/api/common/extHostTypes.ts:861-876" },
	{ ID: "nu", Symbol: "NuShell", UpstreamName: "NuShell", Family: "General", VanillaValue: 12, VanillaKeys: ["nushell"], LandType: "Unknown", ProfileName: "nu", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.NuShell); vs/workbench/api/common/extHostTypes.ts:861-876 (TerminalShellType.NuShell)" },
	{ ID: "node", Symbol: "Node", UpstreamName: "Node", Family: "General", VanillaValue: 13, VanillaKeys: ["node"], LandType: "Unknown", ProfileName: "node", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Node); vs/workbench/api/common/extHostTypes.ts:861-876" },
	{ ID: "xonsh", Symbol: "Xonsh", UpstreamName: "Xonsh", Family: "General", VanillaValue: 14, VanillaKeys: ["xonsh"], LandType: "Unknown", ProfileName: "xonsh", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Xonsh); vs/workbench/api/common/extHostTypes.ts:861-876" },
	{ ID: "claude", Symbol: "Claude", UpstreamName: "Claude", Family: "General", VanillaValue: null, VanillaKeys: [], LandType: "Unknown", ProfileName: "claude", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Claude)" },
	{ ID: "codex", Symbol: "Codex", UpstreamName: "Codex", Family: "General", VanillaValue: null, VanillaKeys: [], LandType: "Unknown", ProfileName: "codex", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Codex)" },
	{ ID: "commandcode", Symbol: "CommandCode", UpstreamName: "CommandCode", Family: "General", VanillaValue: null, VanillaKeys: [], LandType: "Unknown", ProfileName: "commandcode", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.CommandCode)" },
	{ ID: "copilot", Symbol: "Copilot", UpstreamName: "Copilot", Family: "General", VanillaValue: null, VanillaKeys: [], LandType: "Unknown", ProfileName: "copilot", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Copilot)" },
	{ ID: "gemini", Symbol: "Gemini", UpstreamName: "Gemini", Family: "General", VanillaValue: null, VanillaKeys: [], LandType: "Unknown", ProfileName: "gemini", Aliases: [], Executables: [], WindowsExecutables: [], EnvironmentFirst: null, GitBashProbe: false, Integration: null, Upstream: "vs/platform/terminal/common/terminal.ts:159-171 (GeneralShellType.Gemini)" },
];

export type TerminalProfileSource =
	| "PowerShell"
	| "GitBash"
	| "Path"
	| "UnixShells"
	| "Wsl";

export interface TerminalProfileRow {
	readonly Name: string;

	readonly Symbol: string;

	readonly Platform: TerminalPlatform;

	readonly Source: TerminalProfileSource;

	readonly Shell: string;

	readonly Executables: readonly string[];

	readonly Args: readonly string[];

	readonly Environment: readonly (readonly [string, string])[];

	readonly AutoDetected: boolean;

	readonly Upstream: string;
}

export const TerminalProfiles: readonly TerminalProfileRow[] = [
	{ Name: "PowerShell", Symbol: "PowerShell", Platform: "Windows", Source: "PowerShell", Shell: "pwsh", Executables: ["pwsh", "powershell"], Args: [], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:101-105,302-306" },
	{ Name: "Windows PowerShell", Symbol: "WindowsPowerShell", Platform: "Windows", Source: "Path", Shell: "powershell", Executables: ["powershell"], Args: [], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:106-110" },
	{ Name: "Command Prompt", Symbol: "CommandPrompt", Platform: "Windows", Source: "Path", Shell: "cmd", Executables: ["cmd"], Args: [], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:116-120" },
	{ Name: "Git Bash", Symbol: "GitBash", Platform: "Windows", Source: "GitBash", Shell: "gitbash", Executables: ["bash"], Args: ["--login", "-i"], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:111-115,296-301,309-346" },
	{ Name: "Cygwin", Symbol: "Cygwin", Platform: "Windows", Source: "Path", Shell: "bash", Executables: [], Args: ["--login"], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:121-128" },
	{ Name: "bash (MSYS2)", Symbol: "BashMSYS2", Platform: "Windows", Source: "Path", Shell: "bash", Executables: [], Args: ["--login", "-i"], Environment: [["CHERE_INVOKING", "1"]], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:129-138" },
	{ Name: "Cmder", Symbol: "Cmder", Platform: "Windows", Source: "Path", Shell: "cmd", Executables: [], Args: ["/K", "<cmderPath>"], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:139-146" },
	{ Name: "WSL", Symbol: "Wsl", Platform: "Windows", Source: "Wsl", Shell: "wsl", Executables: [], Args: ["-d", "<distro>"], Environment: [], AutoDetected: false, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:357-399" },
	{ Name: "bash", Symbol: "Bash", Platform: "Unix", Source: "UnixShells", Shell: "bash", Executables: ["bash"], Args: [], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:411-451 (/etc/shells detection)" },
	{ Name: "zsh", Symbol: "Zsh", Platform: "Unix", Source: "UnixShells", Shell: "zsh", Executables: ["zsh"], Args: [], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:411-451 (/etc/shells detection)" },
	{ Name: "fish", Symbol: "Fish", Platform: "Unix", Source: "UnixShells", Shell: "fish", Executables: ["fish"], Args: [], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:411-451 (/etc/shells detection)" },
	{ Name: "sh", Symbol: "Sh", Platform: "Unix", Source: "UnixShells", Shell: "sh", Executables: ["sh"], Args: [], Environment: [], AutoDetected: true, Upstream: "vs/platform/terminal/node/terminalProfiles.ts:411-451 (/etc/shells detection)" },
];

export type TerminalDefaultStepKind =
	| "Environment"
	| "Path"
	| "Absolute"
	| "Fallback";

export interface TerminalDefaultStepRow {
	readonly Platform: TerminalPlatform;

	readonly Order: number;

	readonly Kind: TerminalDefaultStepKind;

	readonly Value: string;

	readonly Profile: string;

	readonly Name: string;

	readonly Upstream: string;
}

export const TerminalDefaultSteps: readonly TerminalDefaultStepRow[] = [
	{ Platform: "Windows", Order: 0, Kind: "Path", Value: "pwsh", Profile: "PowerShell", Name: "PowerShell", Upstream: "vs/platform/terminal/node/terminalProfiles.ts:101-105; Land Terminal/Profiles/PlatformDefaultProfile.rs order" },
	{ Platform: "Windows", Order: 1, Kind: "Path", Value: "powershell", Profile: "Windows PowerShell", Name: "Windows PowerShell", Upstream: "vs/platform/terminal/node/terminalProfiles.ts:106-110; Land Terminal/Profiles/PlatformDefaultProfile.rs order" },
	{ Platform: "Windows", Order: 2, Kind: "Path", Value: "cmd", Profile: "Command Prompt", Name: "Command Prompt", Upstream: "vs/platform/terminal/node/terminalProfiles.ts:116-120; Land Terminal/Profiles/PlatformDefaultProfile.rs order" },
	{ Platform: "Windows", Order: 3, Kind: "Environment", Value: "COMSPEC", Profile: "Command Prompt", Name: "Command Prompt", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs COMSPEC fallback" },
	{ Platform: "Windows", Order: 4, Kind: "Fallback", Value: "cmd.exe", Profile: "Command Prompt", Name: "Command Prompt", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs cmd.exe fallback" },
	{ Platform: "Unix", Order: 0, Kind: "Environment", Value: "SHELL", Profile: "", Name: "", Upstream: "vs/platform/terminal/node/terminalProfiles.ts:457-465 (getLoginShells); Land Terminal/Profiles/PlatformDefaultProfile.rs SHELL" },
	{ Platform: "Unix", Order: 1, Kind: "Path", Value: "bash", Profile: "bash", Name: "bash", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs PATH order" },
	{ Platform: "Unix", Order: 2, Kind: "Path", Value: "zsh", Profile: "zsh", Name: "zsh", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs PATH order" },
	{ Platform: "Unix", Order: 3, Kind: "Path", Value: "fish", Profile: "fish", Name: "fish", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs PATH order" },
	{ Platform: "Unix", Order: 4, Kind: "Path", Value: "sh", Profile: "sh", Name: "sh", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs PATH order" },
	{ Platform: "Unix", Order: 5, Kind: "Absolute", Value: "/bin/bash", Profile: "bash", Name: "bash", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs absolute candidates" },
	{ Platform: "Unix", Order: 6, Kind: "Absolute", Value: "/bin/zsh", Profile: "zsh", Name: "zsh", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs absolute candidates" },
	{ Platform: "Unix", Order: 7, Kind: "Absolute", Value: "/usr/bin/fish", Profile: "fish", Name: "fish", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs absolute candidates" },
	{ Platform: "Unix", Order: 8, Kind: "Absolute", Value: "/bin/sh", Profile: "sh", Name: "sh", Upstream: "Land Terminal/Profiles/PlatformDefaultProfile.rs absolute candidates" },
	{ Platform: "Unix", Order: 9, Kind: "Fallback", Value: "sh", Profile: "sh", Name: "sh", Upstream: "Land Terminal/Profiles/ResolveDefaultProfile.rs sh fallback" },
];

export type TerminalEnvironmentKind = "StripPrefix" | "Set" | "Dynamic" | "Gate";

export type TerminalEnvironmentLayer =
	| "Inherited"
	| "Identity"
	| "Collection"
	| "Normalize"
	| "TerminalType"
	| "ShellIntegration"
	| "Nonce"
	| "Launch";

export interface TerminalEnvironmentRow {
	readonly Key: string;

	readonly Symbol: string;

	readonly Value: string;

	readonly Kind: TerminalEnvironmentKind;

	readonly Layer: TerminalEnvironmentLayer;

	readonly Platform: TerminalPlatform;

	readonly Implemented: boolean;

	readonly Upstream: string;
}

export const TerminalEnvironmentRows: readonly TerminalEnvironmentRow[] = [
	{ Key: "VSCODE_", Symbol: "VSCodePrefix", Value: "", Kind: "StripPrefix", Layer: "Inherited", Platform: "Any", Implemented: true, Upstream: "vs/base/common/processes.ts:123-136 (sanitizeProcessEnvironment); Land TerminalProvider/Contract/ImplTerminalProvider.rs strips VSCODE_*" },
	{ Key: "ELECTRON_", Symbol: "ElectronPrefix", Value: "", Kind: "StripPrefix", Layer: "Inherited", Platform: "Any", Implemented: true, Upstream: "vs/base/common/processes.ts:123-136 (sanitizeProcessEnvironment); Land TerminalProvider/Contract/ImplTerminalProvider.rs strips ELECTRON_*" },
	{ Key: "TERM_PROGRAM", Symbol: "TermProgram", Value: "vscode", Kind: "Set", Layer: "Identity", Platform: "Any", Implemented: true, Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)" },
	{ Key: "TERM_PROGRAM_VERSION", Symbol: "TermProgramVersion", Value: "<version>", Kind: "Dynamic", Layer: "Identity", Platform: "Any", Implemented: false, Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)" },
	{ Key: "COLORTERM", Symbol: "Colorterm", Value: "truecolor", Kind: "Set", Layer: "Identity", Platform: "Any", Implemented: true, Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)" },
	{ Key: "LANG", Symbol: "Lang", Value: "<locale>", Kind: "Dynamic", Layer: "Identity", Platform: "Any", Implemented: false, Upstream: "vs/workbench/contrib/terminal/common/terminalEnvironment.ts:64-73 (addTerminalEnvironmentKeys)" },
	{ Key: "TERM", Symbol: "Term", Value: "xterm-256color", Kind: "Set", Layer: "TerminalType", Platform: "Unix", Implemented: true, Upstream: "vs/platform/terminal/node/ptyService.ts (node-pty xterm-256color); Land TerminalProvider/Contract/ImplTerminalProvider.rs" },
	{ Key: "VSCODE_NONCE", Symbol: "VSCodeNonce", Value: "<nonce>", Kind: "Dynamic", Layer: "Nonce", Platform: "Any", Implemented: true, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:91-93 (envMixin VSCODE_NONCE)" },
	{ Key: "VSCODE_INJECTION", Symbol: "VSCodeInjection", Value: "1", Kind: "Set", Layer: "ShellIntegration", Platform: "Any", Implemented: false, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:87-89 (envMixin VSCODE_INJECTION)" },
	{ Key: "VSCODE_SHELL_ENV_REPORTING", Symbol: "VSCodeShellEnvReporting", Value: "PATH,VIRTUAL_ENV,HOME,SHELL,PWD", Kind: "Set", Layer: "ShellIntegration", Platform: "Any", Implemented: false, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:94-105 (scopedDownShellEnvs)" },
	{ Key: "VSCODE_STABLE", Symbol: "VSCodeStable", Value: "<1|0>", Kind: "Dynamic", Layer: "ShellIntegration", Platform: "Any", Implemented: false, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:122,137,159,193" },
	{ Key: "VSCODE_SHELL_LOGIN", Symbol: "VSCodeShellLogin", Value: "1", Kind: "Set", Layer: "ShellIntegration", Platform: "Any", Implemented: false, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:128,150,199" },
	{ Key: "VSCODE_A11Y_MODE", Symbol: "VSCodeA11yMode", Value: "<0|1>", Kind: "Dynamic", Layer: "ShellIntegration", Platform: "Windows", Implemented: false, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:110" },
	{ Key: "VSCODE_PATH_PREFIX", Symbol: "VSCodePathPrefix", Value: "<prepends>", Kind: "Dynamic", Layer: "ShellIntegration", Platform: "Any", Implemented: false, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:291-313 (addEnvMixinPathPrefix)" },
	{ Key: "ZDOTDIR", Symbol: "ZdotDir", Value: "<temp>", Kind: "Dynamic", Layer: "ShellIntegration", Platform: "Unix", Implemented: true, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:252; Land Terminal/Computation/Compute.rs zsh ZDOTDIR" },
	{ Key: "USER_ZDOTDIR", Symbol: "UserZdotDir", Value: "<original>", Kind: "Dynamic", Layer: "ShellIntegration", Platform: "Unix", Implemented: false, Upstream: "vs/platform/terminal/node/terminalEnvironment.ts:253-254" },
	{ Key: "VSCODE_SHELL_INTEGRATION", Symbol: "VSCodeShellIntegration", Value: "1", Kind: "Set", Layer: "ShellIntegration", Platform: "Any", Implemented: true, Upstream: "Land Mountain/scripts/shell-integration/*.sh|*.fish|*.ps1 read VSCODE_SHELL_INTEGRATION; Land Terminal/Computation/Compute.rs" },
	{ Key: "LAND_SHELL_INTEGRATION", Symbol: "LandShellIntegrationGate", Value: "0", Kind: "Gate", Layer: "ShellIntegration", Platform: "Any", Implemented: true, Upstream: "Land Terminal/Computation/Compute.rs:9-16 (LAND_SHELL_INTEGRATION=0 disables injection)" },
];

export type TerminalOscProtocol =
	| "FinalTerm"
	| "VSCode"
	| "ITerm"
	| "SetCwd"
	| "SetWindowsFriendlyCwd";

export type TerminalOscAction =
	| "PromptStart"
	| "CommandStart"
	| "CommandExecuted"
	| "CommandFinished"
	| "CommandLine"
	| "ContinuationStart"
	| "ContinuationEnd"
	| "RightPromptStart"
	| "RightPromptEnd"
	| "Property"
	| "SetMark"
	| "EnvironmentJSON"
	| "EnvironmentDelete"
	| "EnvironmentStart"
	| "EnvironmentEntry"
	| "EnvironmentEnd"
	| "CurrentDirectory"
	| "SetWindowsFriendlyCwd";

export type TerminalOscNonce = "None" | "Optional" | "Required";

export interface TerminalOscRow {
	readonly Protocol: TerminalOscProtocol;

	readonly Ps: number;

	readonly Code: string;

	readonly LandCode: string;

	readonly Symbol: string;

	readonly Action: TerminalOscAction;

	readonly Format: string;

	readonly LandFormat: string;

	readonly Nonce: TerminalOscNonce;

	readonly Handled: boolean;

	readonly Upstream: string;
}

export const TerminalOscRows: readonly TerminalOscRow[] = [
	{ Protocol: "FinalTerm", Ps: 133, Code: "A", LandCode: "A", Symbol: "FinalTerm_PromptStart", Action: "PromptStart", Format: "OSC 133 ; A ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:60-66" },
	{ Protocol: "FinalTerm", Ps: 133, Code: "B", LandCode: "B", Symbol: "FinalTerm_CommandStart", Action: "CommandStart", Format: "OSC 133 ; B ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:68-73" },
	{ Protocol: "FinalTerm", Ps: 133, Code: "C", LandCode: "C", Symbol: "FinalTerm_CommandExecuted", Action: "CommandExecuted", Format: "OSC 133 ; C ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:75-80" },
	{ Protocol: "FinalTerm", Ps: 133, Code: "D", LandCode: "D", Symbol: "FinalTerm_CommandFinished", Action: "CommandFinished", Format: "OSC 133 ; D [; <ExitCode>] ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:82-88" },
	{ Protocol: "VSCode", Ps: 633, Code: "A", LandCode: "A", Symbol: "VSCode_PromptStart", Action: "PromptStart", Format: "OSC 633 ; A ST", LandFormat: "", Nonce: "None", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:103-111" },
	{ Protocol: "VSCode", Ps: 633, Code: "B", LandCode: "B", Symbol: "VSCode_CommandStart", Action: "CommandStart", Format: "OSC 633 ; B ST", LandFormat: "", Nonce: "None", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:113-120" },
	{ Protocol: "VSCode", Ps: 633, Code: "C", LandCode: "C", Symbol: "VSCode_CommandExecuted", Action: "CommandExecuted", Format: "OSC 633 ; C ST", LandFormat: "", Nonce: "None", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:122-129" },
	{ Protocol: "VSCode", Ps: 633, Code: "D", LandCode: "D", Symbol: "VSCode_CommandFinished", Action: "CommandFinished", Format: "OSC 633 ; D [; <ExitCode>] ST", LandFormat: "", Nonce: "None", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:131-141" },
	{ Protocol: "VSCode", Ps: 633, Code: "E", LandCode: "E", Symbol: "VSCode_CommandLine", Action: "CommandLine", Format: "OSC 633 ; E [; <CommandLine> [; <Nonce>]] ST", LandFormat: "", Nonce: "Optional", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:143-169" },
	{ Protocol: "VSCode", Ps: 633, Code: "F", LandCode: "F", Symbol: "VSCode_ContinuationStart", Action: "ContinuationStart", Format: "OSC 633 ; F ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:171-178" },
	{ Protocol: "VSCode", Ps: 633, Code: "G", LandCode: "G", Symbol: "VSCode_ContinuationEnd", Action: "ContinuationEnd", Format: "OSC 633 ; G ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:180-187" },
	{ Protocol: "VSCode", Ps: 633, Code: "H", LandCode: "H", Symbol: "VSCode_RightPromptStart", Action: "RightPromptStart", Format: "OSC 633 ; H ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:189-196" },
	{ Protocol: "VSCode", Ps: 633, Code: "I", LandCode: "I", Symbol: "VSCode_RightPromptEnd", Action: "RightPromptEnd", Format: "OSC 633 ; I ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:198-205" },
	{ Protocol: "VSCode", Ps: 633, Code: "P", LandCode: "P", Symbol: "VSCode_Property", Action: "Property", Format: "OSC 633 ; P ; <Property>=<Value> ST", LandFormat: "OSC 633 ; P ; cwd=<path> ST", Nonce: "None", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:207-227" },
	{ Protocol: "VSCode", Ps: 633, Code: "SetMark", LandCode: "SetMark", Symbol: "VSCode_SetMark", Action: "SetMark", Format: "OSC 633 ; SetMark [; Id=<string>] [; Hidden] ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:229-239" },
	{ Protocol: "VSCode", Ps: 633, Code: "EnvJson", LandCode: "EnvJSON", Symbol: "VSCode_EnvironmentJSON", Action: "EnvironmentJSON", Format: "OSC 633 ; EnvJson ; <Environment> ; <Nonce> ST", LandFormat: "OSC 633 ; EnvJSON ; <Environment> ; <Nonce> ST", Nonce: "Required", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:241-253; Land Sky InstallProgressTerminalWorkSpace.ts:2406-2408 (EnvJSON compatibility)" },
	{ Protocol: "VSCode", Ps: 633, Code: "EnvSingleDelete", LandCode: "EnvSingleDelete", Symbol: "VSCode_EnvironmentDelete", Action: "EnvironmentDelete", Format: "OSC 633 ; EnvSingleDelete ; <EnvironmentKey> ; <EnvironmentValue> [; <Nonce>] ST", LandFormat: "", Nonce: "Optional", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:255-265" },
	{ Protocol: "VSCode", Ps: 633, Code: "EnvSingleStart", LandCode: "EnvSingleStart", Symbol: "VSCode_EnvironmentStart", Action: "EnvironmentStart", Format: "OSC 633 ; EnvSingleStart ; <Clear> [; <Nonce>] ST", LandFormat: "", Nonce: "Optional", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:267-278" },
	{ Protocol: "VSCode", Ps: 633, Code: "EnvSingleEntry", LandCode: "EnvSingleEntry", Symbol: "VSCode_EnvironmentEntry", Action: "EnvironmentEntry", Format: "OSC 633 ; EnvSingleEntry ; <EnvironmentKey> ; <EnvironmentValue> [; <Nonce>] ST", LandFormat: "", Nonce: "Optional", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:280-290" },
	{ Protocol: "VSCode", Ps: 633, Code: "EnvSingleEnd", LandCode: "EnvSingleEnd", Symbol: "VSCode_EnvironmentEnd", Action: "EnvironmentEnd", Format: "OSC 633 ; EnvSingleEnd [; <Nonce>] ST", LandFormat: "", Nonce: "Optional", Handled: true, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:292-303" },
	{ Protocol: "ITerm", Ps: 1337, Code: "SetMark", LandCode: "SetMark", Symbol: "ITerm_SetMark", Action: "SetMark", Format: "OSC 1337 ; SetMark ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:309-315" },
	{ Protocol: "ITerm", Ps: 1337, Code: "CurrentDir", LandCode: "CurrentDir", Symbol: "ITerm_CurrentDir", Action: "CurrentDirectory", Format: "OSC 1337 ; CurrentDir=<Cwd> ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:317-322" },
	{ Protocol: "SetCwd", Ps: 7, Code: "", LandCode: "", Symbol: "SetCwd", Action: "CurrentDirectory", Format: "OSC 7 ; scheme://cwd ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:717-730" },
	{ Protocol: "SetWindowsFriendlyCwd", Ps: 9, Code: "9", LandCode: "9", Symbol: "SetWindowsFriendlyCwd", Action: "SetWindowsFriendlyCwd", Format: "OSC 9 ; 9 ; <cwd> ST", LandFormat: "", Nonce: "None", Handled: false, Upstream: "vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:704" },
];

export type TerminalPtyStatus = "Implemented" | "UpstreamOnly" | "Removed";

export interface TerminalPtyBackendRow {
	readonly ID: string;

	readonly Symbol: string;

	readonly Status: TerminalPtyStatus;

	readonly Platforms: TerminalPlatform;

	readonly Owner: string;

	readonly Spawn: string;

	readonly Upstream: string;
}

export const TerminalPtyBackends: readonly TerminalPtyBackendRow[] = [
	{ ID: "portable-pty", Symbol: "PortablePty", Status: "Implemented", Platforms: "Any", Owner: "Mountain/TerminalProvider::CreateTerminal", Spawn: "portable_pty::NativePtySystem::openpty + CommandBuilder::spawn_command", Upstream: "Land TerminalProvider/Contract/ImplTerminalProvider.rs:272-289" },
	{ ID: "node-pty", Symbol: "NodePty", Status: "UpstreamOnly", Platforms: "Any", Owner: "VS Code ptyHost (vs/platform/terminal/node/terminalProcess.ts)", Spawn: "node-pty spawn(executable, args, options)", Upstream: "vs/platform/terminal/node/terminalProcess.ts:23,322" },
	{ ID: "conpty", Symbol: "ConPty", Status: "UpstreamOnly", Platforms: "Windows", Owner: "node-pty Windows backend", Spawn: "node-pty useConpty (Windows build >= 18309)", Upstream: "vs/platform/terminal/node/terminalProcess.ts:161-162" },
	{ ID: "winpty", Symbol: "WinPty", Status: "Removed", Platforms: "Windows", Owner: "removed upstream", Spawn: "", Upstream: "vs/platform/terminal/node/terminalProcess.ts:257 (Winpty has been removed)" },
];

export type TerminalPersistenceKind =
	| "Setting"
	| "PlatformSetting"
	| "LegacySetting"
	| "StorageKey";

export type TerminalPersistenceValueType =
	| "Boolean"
	| "String"
	| "Integer"
	| "Number"
	| "Object"
	| "Array"
	| "Dynamic";

export interface TerminalPersistenceRow {
	readonly ID: string;

	readonly Symbol: string;

	readonly Key: string;

	readonly Kind: TerminalPersistenceKind;

	readonly ValueType: TerminalPersistenceValueType;

	readonly Default: string;

	readonly EnumValues: readonly string[];

	readonly Scope: string;

	readonly Implemented: boolean;

	readonly Owner: string;

	readonly Upstream: string;
}

export const TerminalPersistenceRows: readonly TerminalPersistenceRow[] = [
	{ ID: "EnablePersistentSessions", Symbol: "EnablePersistentSessions", Key: "terminal.integrated.enablePersistentSessions", Kind: "Setting", ValueType: "Boolean", Default: "true", EnumValues: [], Scope: "window", Implemented: false, Owner: "Mountain/TerminalProvider (layout storage)", Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:567-571" },
	{ ID: "PersistentSessionReviveProcess", Symbol: "PersistentSessionReviveProcess", Key: "terminal.integrated.persistentSessionReviveProcess", Kind: "Setting", ValueType: "String", Default: "onExit", EnumValues: ["onExit", "onExitAndWindowClose", "never"], Scope: "window", Implemented: false, Owner: "Mountain/TerminalProvider (layout storage)", Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:572-582" },
	{ ID: "PersistentSessionScrollback", Symbol: "PersistentSessionScrollback", Key: "terminal.integrated.persistentSessionScrollback", Kind: "Setting", ValueType: "Number", Default: "100", EnumValues: [], Scope: "application", Implemented: false, Owner: "Mountain/TerminalProvider (layout storage)", Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:401-406" },
	{ ID: "InheritEnv", Symbol: "InheritEnv", Key: "terminal.integrated.inheritEnv", Kind: "Setting", ValueType: "Boolean", Default: "true", EnumValues: [], Scope: "application", Implemented: false, Owner: "Mountain/TerminalProvider", Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:395-400" },
	{ ID: "EnvironmentChangesRelaunch", Symbol: "EnvironmentChangesRelaunch", Key: "terminal.integrated.environmentChangesRelaunch", Kind: "Setting", ValueType: "Boolean", Default: "true", EnumValues: [], Scope: "window", Implemented: false, Owner: "Mountain/TerminalProvider", Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:487-491" },
	{ ID: "UseWslProfiles", Symbol: "UseWslProfiles", Key: "terminal.integrated.useWslProfiles", Kind: "Setting", ValueType: "Boolean", Default: "true", EnumValues: [], Scope: "window", Implemented: false, Owner: "Mountain/TerminalProvider (WSL profiles not implemented)", Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:390-394" },
	{ ID: "WindowsUseConptyDll", Symbol: "WindowsUseConptyDll", Key: "terminal.integrated.windowsUseConptyDll", Kind: "Setting", ValueType: "Boolean", Default: "true", EnumValues: [], Scope: "window", Implemented: false, Owner: "Mountain/TerminalProvider (portable-pty backend)", Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:497-502" },
	{ ID: "ShellIntegrationEnabled", Symbol: "ShellIntegrationEnabled", Key: "terminal.integrated.shellIntegration.enabled", Kind: "Setting", ValueType: "Boolean", Default: "true", EnumValues: [], Scope: "window", Implemented: false, Owner: "Mountain/TerminalProvider (LAND_SHELL_INTEGRATION gate instead)", Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:634-639" },
	{ ID: "ShellIntegrationTimeout", Symbol: "ShellIntegrationTimeout", Key: "terminal.integrated.shellIntegration.timeout", Kind: "Setting", ValueType: "Integer", Default: "-1", EnumValues: [], Scope: "window", Implemented: false, Owner: "Mountain/TerminalProvider", Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:653-660" },
	{ ID: "ShellIntegrationEnvironmentReporting", Symbol: "ShellIntegrationEnvironmentReporting", Key: "terminal.integrated.shellIntegration.environmentReporting", Kind: "Setting", ValueType: "Dynamic", Default: "<product.quality != stable>", EnumValues: [], Scope: "window", Implemented: false, Owner: "Mountain/TerminalProvider", Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:667-671" },
	{ ID: "DefaultProfile", Symbol: "DefaultProfile", Key: "terminal.integrated.defaultProfile", Kind: "PlatformSetting", ValueType: "String", Default: "null", EnumValues: [], Scope: "window", Implemented: true, Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles", Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:454-477; vs/platform/terminal/common/terminal.ts:40-42" },
	{ ID: "Profiles", Symbol: "Profiles", Key: "terminal.integrated.profiles", Kind: "PlatformSetting", ValueType: "Object", Default: "{}", EnumValues: [], Scope: "window", Implemented: true, Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles", Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:228-249; vs/platform/terminal/common/terminal.ts:37-39" },
	{ ID: "AutomationProfile", Symbol: "AutomationProfile", Key: "terminal.integrated.automationProfile", Kind: "PlatformSetting", ValueType: "Object", Default: "null", EnumValues: [], Scope: "window", Implemented: true, Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles", Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:135-170; vs/platform/terminal/common/terminal.ts:31-33" },
	{ ID: "AgentHostProfile", Symbol: "AgentHostProfile", Key: "terminal.integrated.agentHostProfile", Kind: "PlatformSetting", ValueType: "Object", Default: "null", EnumValues: [], Scope: "window", Implemented: false, Owner: "not consumed", Upstream: "vs/platform/terminal/common/terminalPlatformConfiguration.ts:171-227; vs/platform/terminal/common/terminal.ts:34-36" },
	{ ID: "Env", Symbol: "Env", Key: "terminal.integrated.env", Kind: "PlatformSetting", ValueType: "Object", Default: "{}", EnumValues: [], Scope: "window", Implemented: false, Owner: "not consumed", Upstream: "vs/workbench/contrib/terminal/common/terminalConfiguration.ts:470-486; vs/platform/terminal/common/terminal.ts:95-97" },
	{ ID: "Shell", Symbol: "Shell", Key: "terminal.integrated.shell", Kind: "LegacySetting", ValueType: "String", Default: "", EnumValues: [], Scope: "window", Implemented: true, Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles", Upstream: "Land legacy support in Terminal/Profiles/ResolveDefaultProfile.rs; upstream deprecates in favor of defaultProfile" },
	{ ID: "ShellArgs", Symbol: "ShellArgs", Key: "terminal.integrated.shellArgs", Kind: "LegacySetting", ValueType: "Array", Default: "[]", EnumValues: [], Scope: "window", Implemented: true, Owner: "Mountain/EnvironmentProvider/Identity/ResolveTerminalProfiles", Upstream: "Land legacy support in Terminal/Profiles/ResolveDefaultProfile.rs; upstream deprecates in favor of defaultProfile" },
	{ ID: "TerminalLayoutInfo", Symbol: "TerminalLayoutInfo", Key: "", Kind: "StorageKey", ValueType: "Object", Default: "null", EnumValues: [], Scope: "workspace", Implemented: true, Owner: "Common::IPC::Channel::Wire::Terminal_Layout_Info", Upstream: "Land IPC/ReactorDomainCommands/Runtime/Execute.rs:788-817,962-983; Common Workbench/IPC/Channel.rs:1329" },
];

export type TerminalOperatingPlatform = "Windows" | "Unix";

export const ResolveTerminalPlatform = (
	Platform: string,
): TerminalOperatingPlatform => {
	const Normalized = Platform.trim().toLowerCase();

	return Normalized === "windows" ||
		Normalized === "win32" ||
		Normalized === "win"
		? "Windows"
		: "Unix";
};

export const TerminalPlatformMatches = (
	Required: TerminalPlatform,
	Platform: string,
): boolean =>
	Required === "Any" || Required === ResolveTerminalPlatform(Platform);

export const FindTerminalShellByID = (
	ID: string,
): TerminalShellRow | undefined =>
	TerminalShells.find((Each) => Each.ID === ID);

export const FindTerminalShell = (
	Name: string,
): TerminalShellRow | undefined => {
	const Normalized = Name.trim().toLowerCase();

	return TerminalShells.find(
		(Each) =>
			Each.ID === Normalized || Each.Aliases.includes(Normalized),
	);
};

export const FindTerminalProfile = (
	Name: string,
): TerminalProfileRow | undefined =>
	TerminalProfiles.find((Each) => Each.Name === Name);

export const TerminalDefaultStepsFor = (
	Platform: TerminalOperatingPlatform,
): readonly TerminalDefaultStepRow[] =>
	TerminalDefaultSteps
		.filter(
			(Each) => Each.Platform === Platform && Each.Kind !== "Fallback",
		)
		.sort((First, Second) => First.Order - Second.Order);

export const TerminalFallbackFor = (
	Platform: TerminalOperatingPlatform,
): TerminalDefaultStepRow | undefined =>
	TerminalDefaultSteps.find(
		(Each) => Each.Platform === Platform && Each.Kind === "Fallback",
	);

export const FindTerminalEnvironmentRow = (
	Symbol: string,
): TerminalEnvironmentRow | undefined =>
	TerminalEnvironmentRows.find((Each) => Each.Symbol === Symbol);

export const FindTerminalOscRow = (
	Ps: number,
	Code: string,
): TerminalOscRow | undefined =>
	TerminalOscRows.find(
		(Each) =>
			Each.Ps === Ps && (Each.Code === Code || Each.LandCode === Code),
	);

export const FindTerminalPtyBackend = (
	ID: string,
): TerminalPtyBackendRow | undefined =>
	TerminalPtyBackends.find((Each) => Each.ID === ID);

export const FindTerminalPersistenceRow = (
	ID: string,
): TerminalPersistenceRow | undefined =>
	TerminalPersistenceRows.find((Each) => Each.ID === ID);

export const TerminalOscPrefix = "\x1b]";

export const TerminalOscBell = "\x07";

export const TerminalOscVSCodePs = 633;

export const TerminalOscVSCodePrefix = "\x1b]633;";

export const TerminalOscVSCodeCodes = {
	PromptStart: "A",
	CommandStart: "B",
	CommandExecuted: "C",
	CommandFinished: "D",
	CommandLine: "E",
	ContinuationStart: "F",
	ContinuationEnd: "G",
	RightPromptStart: "H",
	RightPromptEnd: "I",
	Property: "P",
	SetMark: "SetMark",
	EnvironmentJSON: "EnvJSON",
	EnvironmentDelete: "EnvSingleDelete",
	EnvironmentStart: "EnvSingleStart",
	EnvironmentEntry: "EnvSingleEntry",
	EnvironmentEnd: "EnvSingleEnd",
} as const;

export const TerminalShellTypeValues: Readonly<Record<string, number>> = {
	bash: 2,
	cmd: 7,
	commandprompt: 7,
	csh: 4,
	fish: 3,
	gitbash: 8,
	julia: 11,
	ksh: 5,
	node: 13,
	nushell: 12,
	powershell: 9,
	python: 10,
	sh: 1,
	xonsh: 14,
	zsh: 6,
};
