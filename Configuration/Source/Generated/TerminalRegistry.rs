//! # TerminalRegistry: generated terminal profile, shell, environment, OSC, PTY and persistence constants
//!
//! Projected from `Common::Terminal::Table` by `Maintain Codegen TerminalRegistry`;
//! consume through `Common::Generated::TerminalRegistry`. Do not edit by hand.

/// `sh` (Sh) shell family.
pub const Shell_Sh:&str = "sh";

/// `bash` (Bash) shell family.
pub const Shell_Bash:&str = "bash";

/// `fish` (Fish) shell family.
pub const Shell_Fish:&str = "fish";

/// `csh` (Csh) shell family.
pub const Shell_Csh:&str = "csh";

/// `ksh` (Ksh) shell family.
pub const Shell_Ksh:&str = "ksh";

/// `zsh` (Zsh) shell family.
pub const Shell_Zsh:&str = "zsh";

/// `cmd` (CommandPrompt) shell family.
pub const Shell_CommandPrompt:&str = "cmd";

/// `gitbash` (GitBash) shell family.
pub const Shell_GitBash:&str = "gitbash";

/// `wsl` (Wsl) shell family.
pub const Shell_Wsl:&str = "wsl";

/// `pwsh` (PowerShell) shell family.
pub const Shell_PowerShell:&str = "pwsh";

/// `powershell` (PowerShell) shell family.
pub const Shell_WindowsPowerShell:&str = "powershell";

/// `python` (Python) shell family.
pub const Shell_Python:&str = "python";

/// `julia` (Julia) shell family.
pub const Shell_Julia:&str = "julia";

/// `nu` (NuShell) shell family.
pub const Shell_NuShell:&str = "nu";

/// `node` (Node) shell family.
pub const Shell_Node:&str = "node";

/// `xonsh` (Xonsh) shell family.
pub const Shell_Xonsh:&str = "xonsh";

/// `claude` (Claude) shell family.
pub const Shell_Claude:&str = "claude";

/// `codex` (Codex) shell family.
pub const Shell_Codex:&str = "codex";

/// `commandcode` (CommandCode) shell family.
pub const Shell_CommandCode:&str = "commandcode";

/// `copilot` (Copilot) shell family.
pub const Shell_Copilot:&str = "copilot";

/// `gemini` (Gemini) shell family.
pub const Shell_Gemini:&str = "gemini";

/// `PowerShell` profile.
pub const Profile_PowerShell:&str = "PowerShell";

/// `Windows PowerShell` profile.
pub const Profile_WindowsPowerShell:&str = "Windows PowerShell";

/// `Command Prompt` profile.
pub const Profile_CommandPrompt:&str = "Command Prompt";

/// `Git Bash` profile.
pub const Profile_GitBash:&str = "Git Bash";

/// `Cygwin` profile.
pub const Profile_Cygwin:&str = "Cygwin";

/// `bash (MSYS2)` profile.
pub const Profile_BashMSYS2:&str = "bash (MSYS2)";

/// `Cmder` profile.
pub const Profile_Cmder:&str = "Cmder";

/// `WSL` profile.
pub const Profile_Wsl:&str = "WSL";

/// `bash` profile.
pub const Profile_Bash:&str = "bash";

/// `zsh` profile.
pub const Profile_Zsh:&str = "zsh";

/// `fish` profile.
pub const Profile_Fish:&str = "fish";

/// `sh` profile.
pub const Profile_Sh:&str = "sh";

/// `OSC 133 ; A ST` (FinalTerm 133).
pub const Osc_FinalTerm_PromptStart:&str = "A";

/// `OSC 133 ; B ST` (FinalTerm 133).
pub const Osc_FinalTerm_CommandStart:&str = "B";

/// `OSC 133 ; C ST` (FinalTerm 133).
pub const Osc_FinalTerm_CommandExecuted:&str = "C";

/// `OSC 133 ; D [; <ExitCode>] ST` (FinalTerm 133).
pub const Osc_FinalTerm_CommandFinished:&str = "D";

/// `OSC 633 ; A ST` (VSCode 633).
pub const Osc_VSCode_PromptStart:&str = "A";

/// `OSC 633 ; B ST` (VSCode 633).
pub const Osc_VSCode_CommandStart:&str = "B";

/// `OSC 633 ; C ST` (VSCode 633).
pub const Osc_VSCode_CommandExecuted:&str = "C";

/// `OSC 633 ; D [; <ExitCode>] ST` (VSCode 633).
pub const Osc_VSCode_CommandFinished:&str = "D";

/// `OSC 633 ; E [; <CommandLine> [; <Nonce>]] ST` (VSCode 633).
pub const Osc_VSCode_CommandLine:&str = "E";

/// `OSC 633 ; F ST` (VSCode 633).
pub const Osc_VSCode_ContinuationStart:&str = "F";

/// `OSC 633 ; G ST` (VSCode 633).
pub const Osc_VSCode_ContinuationEnd:&str = "G";

/// `OSC 633 ; H ST` (VSCode 633).
pub const Osc_VSCode_RightPromptStart:&str = "H";

/// `OSC 633 ; I ST` (VSCode 633).
pub const Osc_VSCode_RightPromptEnd:&str = "I";

/// `OSC 633 ; P ; <Property>=<Value> ST` (VSCode 633).
pub const Osc_VSCode_Property:&str = "P";

/// `OSC 633 ; SetMark [; Id=<string>] [; Hidden] ST` (VSCode 633).
pub const Osc_VSCode_SetMark:&str = "SetMark";

/// `OSC 633 ; EnvJson ; <Environment> ; <Nonce> ST` (VSCode 633).
pub const Osc_VSCode_EnvironmentJSON:&str = "EnvJson";

/// Land parser code for `VSCode_EnvironmentJSON`.
pub const OscLand_VSCode_EnvironmentJSON:&str = "EnvJSON";

/// `OSC 633 ; EnvSingleDelete ; <EnvironmentKey> ; <EnvironmentValue> [; <Nonce>] ST` (VSCode 633).
pub const Osc_VSCode_EnvironmentDelete:&str = "EnvSingleDelete";

/// `OSC 633 ; EnvSingleStart ; <Clear> [; <Nonce>] ST` (VSCode 633).
pub const Osc_VSCode_EnvironmentStart:&str = "EnvSingleStart";

/// `OSC 633 ; EnvSingleEntry ; <EnvironmentKey> ; <EnvironmentValue> [; <Nonce>] ST` (VSCode 633).
pub const Osc_VSCode_EnvironmentEntry:&str = "EnvSingleEntry";

/// `OSC 633 ; EnvSingleEnd [; <Nonce>] ST` (VSCode 633).
pub const Osc_VSCode_EnvironmentEnd:&str = "EnvSingleEnd";

/// `OSC 1337 ; SetMark ST` (ITerm 1337).
pub const Osc_ITerm_SetMark:&str = "SetMark";

/// `OSC 1337 ; CurrentDir=<Cwd> ST` (ITerm 1337).
pub const Osc_ITerm_CurrentDir:&str = "CurrentDir";

/// `OSC 7 ; scheme://cwd ST` (SetCwd 7).
pub const Osc_SetCwd:&str = "";

/// `OSC 9 ; 9 ; <cwd> ST` (SetWindowsFriendlyCwd 9).
pub const Osc_SetWindowsFriendlyCwd:&str = "9";

/// `VSCODE_` environment key (StripPrefix).
pub const Env_VSCodePrefix:&str = "VSCODE_";

/// `ELECTRON_` environment key (StripPrefix).
pub const Env_ElectronPrefix:&str = "ELECTRON_";

/// `TERM_PROGRAM` environment key (Set).
pub const Env_TermProgram:&str = "TERM_PROGRAM";

/// Fixed value for `TermProgram`.
pub const EnvValue_TermProgram:&str = "vscode";

/// `TERM_PROGRAM_VERSION` environment key (Dynamic).
pub const Env_TermProgramVersion:&str = "TERM_PROGRAM_VERSION";

/// `COLORTERM` environment key (Set).
pub const Env_Colorterm:&str = "COLORTERM";

/// Fixed value for `Colorterm`.
pub const EnvValue_Colorterm:&str = "truecolor";

/// `LANG` environment key (Dynamic).
pub const Env_Lang:&str = "LANG";

/// `TERM` environment key (Set).
pub const Env_Term:&str = "TERM";

/// Fixed value for `Term`.
pub const EnvValue_Term:&str = "xterm-256color";

/// `VSCODE_NONCE` environment key (Dynamic).
pub const Env_VSCodeNonce:&str = "VSCODE_NONCE";

/// `VSCODE_INJECTION` environment key (Set).
pub const Env_VSCodeInjection:&str = "VSCODE_INJECTION";

/// Fixed value for `VSCodeInjection`.
pub const EnvValue_VSCodeInjection:&str = "1";

/// `VSCODE_SHELL_ENV_REPORTING` environment key (Set).
pub const Env_VSCodeShellEnvReporting:&str = "VSCODE_SHELL_ENV_REPORTING";

/// Fixed value for `VSCodeShellEnvReporting`.
pub const EnvValue_VSCodeShellEnvReporting:&str = "PATH,VIRTUAL_ENV,HOME,SHELL,PWD";

/// `VSCODE_STABLE` environment key (Dynamic).
pub const Env_VSCodeStable:&str = "VSCODE_STABLE";

/// `VSCODE_SHELL_LOGIN` environment key (Set).
pub const Env_VSCodeShellLogin:&str = "VSCODE_SHELL_LOGIN";

/// Fixed value for `VSCodeShellLogin`.
pub const EnvValue_VSCodeShellLogin:&str = "1";

/// `VSCODE_A11Y_MODE` environment key (Dynamic).
pub const Env_VSCodeA11yMode:&str = "VSCODE_A11Y_MODE";

/// `VSCODE_PATH_PREFIX` environment key (Dynamic).
pub const Env_VSCodePathPrefix:&str = "VSCODE_PATH_PREFIX";

/// `ZDOTDIR` environment key (Dynamic).
pub const Env_ZdotDir:&str = "ZDOTDIR";

/// `USER_ZDOTDIR` environment key (Dynamic).
pub const Env_UserZdotDir:&str = "USER_ZDOTDIR";

/// `VSCODE_SHELL_INTEGRATION` environment key (Set).
pub const Env_VSCodeShellIntegration:&str = "VSCODE_SHELL_INTEGRATION";

/// Fixed value for `VSCodeShellIntegration`.
pub const EnvValue_VSCodeShellIntegration:&str = "1";

/// `LAND_SHELL_INTEGRATION` environment key (Gate).
pub const Env_LandShellIntegrationGate:&str = "LAND_SHELL_INTEGRATION";

/// `portable-pty` PTY backend (Implemented).
pub const Pty_PortablePty:&str = "portable-pty";

/// `node-pty` PTY backend (UpstreamOnly).
pub const Pty_NodePty:&str = "node-pty";

/// `conpty` PTY backend (UpstreamOnly).
pub const Pty_ConPty:&str = "conpty";

/// `winpty` PTY backend (Removed).
pub const Pty_WinPty:&str = "winpty";

/// `terminal.integrated.enablePersistentSessions` persistence key (Setting).
pub const Setting_EnablePersistentSessions:&str = "terminal.integrated.enablePersistentSessions";

/// `terminal.integrated.persistentSessionReviveProcess` persistence key (Setting).
pub const Setting_PersistentSessionReviveProcess:&str = "terminal.integrated.persistentSessionReviveProcess";

/// `terminal.integrated.persistentSessionScrollback` persistence key (Setting).
pub const Setting_PersistentSessionScrollback:&str = "terminal.integrated.persistentSessionScrollback";

/// `terminal.integrated.inheritEnv` persistence key (Setting).
pub const Setting_InheritEnv:&str = "terminal.integrated.inheritEnv";

/// `terminal.integrated.environmentChangesRelaunch` persistence key (Setting).
pub const Setting_EnvironmentChangesRelaunch:&str = "terminal.integrated.environmentChangesRelaunch";

/// `terminal.integrated.useWslProfiles` persistence key (Setting).
pub const Setting_UseWslProfiles:&str = "terminal.integrated.useWslProfiles";

/// `terminal.integrated.windowsUseConptyDll` persistence key (Setting).
pub const Setting_WindowsUseConptyDll:&str = "terminal.integrated.windowsUseConptyDll";

/// `terminal.integrated.shellIntegration.enabled` persistence key (Setting).
pub const Setting_ShellIntegrationEnabled:&str = "terminal.integrated.shellIntegration.enabled";

/// `terminal.integrated.shellIntegration.timeout` persistence key (Setting).
pub const Setting_ShellIntegrationTimeout:&str = "terminal.integrated.shellIntegration.timeout";

/// `terminal.integrated.shellIntegration.environmentReporting` persistence key (Setting).
pub const Setting_ShellIntegrationEnvironmentReporting:&str = "terminal.integrated.shellIntegration.environmentReporting";

/// `terminal.integrated.defaultProfile` persistence key (PlatformSetting).
pub const Setting_DefaultProfile:&str = "terminal.integrated.defaultProfile";

/// `terminal.integrated.profiles` persistence key (PlatformSetting).
pub const Setting_Profiles:&str = "terminal.integrated.profiles";

/// `terminal.integrated.automationProfile` persistence key (PlatformSetting).
pub const Setting_AutomationProfile:&str = "terminal.integrated.automationProfile";

/// `terminal.integrated.agentHostProfile` persistence key (PlatformSetting).
pub const Setting_AgentHostProfile:&str = "terminal.integrated.agentHostProfile";

/// `terminal.integrated.env` persistence key (PlatformSetting).
pub const Setting_Env:&str = "terminal.integrated.env";

/// `terminal.integrated.shell` persistence key (LegacySetting).
pub const Setting_Shell:&str = "terminal.integrated.shell";

/// `terminal.integrated.shellArgs` persistence key (LegacySetting).
pub const Setting_ShellArgs:&str = "terminal.integrated.shellArgs";

/// Number of shell rows.
pub const ShellCount:usize = 21;

/// Number of profile rows.
pub const ProfileCount:usize = 12;

/// Number of default-step rows.
pub const DefaultStepCount:usize = 15;

/// Number of environment rows.
pub const EnvironmentCount:usize = 18;

/// Number of OSC rows.
pub const OscCount:usize = 24;

/// Number of PTY backend rows.
pub const PtyCount:usize = 4;

/// Number of persistence rows.
pub const PersistenceCount:usize = 18;
