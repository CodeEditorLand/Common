//! # Common::Terminal::Test: terminal registry, resolution and environment-merge tests
//!
//! ## Contract
//!
//! - Proves table validity and uniqueness (no count pins), the upstream
//!   `TerminalShellTypeValues` mapping derived from the shell rows, the
//!   `EnvJson`/`EnvJSON` compatibility row, the ordered profile-resolution
//!   behavior for Windows and Unix, and the ordered environment merge
//!   (including Windows case folding and launch overrides).
//!
//! ## Limits
//!
//! - Test-only module (`#[cfg(test)]`); uses a fake `Probe` so no host
//!   filesystem, environment or process is touched.

#[test]
fn Table_Is_Valid_And_Unique() {
	super::Validate::Table().unwrap();

	assert!(!super::Table::Shell::Rows::Const.is_empty());

	assert!(!super::Table::Profile::Rows::Const.is_empty());

	assert!(!super::Table::DefaultStep::Rows::Const.is_empty());

	assert!(!super::Table::Environment::Rows::Const.is_empty());

	assert!(!super::Table::OSC::Rows::Const.is_empty());

	assert!(!super::Table::PTY::Rows::Const.is_empty());

	assert!(!super::Table::Persistence::Rows::Const.is_empty());
}

#[test]
fn ShellType_Values_Match_ExtHostTypes() {
	let mut Values: BBTreeMap<&str, u8> = BBTreeMap::new();

	for Each in super::Table::Shell::Rows::Const {
		if let Some(Value) = Each.VanillaValue {
			for Key in Each.VanillaKeys {
				if let Some(Existing) = Values.insert(*Key, Value) {
					assert_eq!(
						Existing, Value,
						"shell key {Key} maps to one value"
					);
				}
			}
		}
	}

	// Upstream ext-host contract: the VanillaValue mapping is externally
	// observable, so representative values stay pinned.
	for (Key, Expected) in [
		("sh", 1),
		("bash", 2),
		("fish", 3),
		("csh", 4),
		("ksh", 5),
		("zsh", 6),
		("cmd", 7),
		("commandprompt", 7),
		("gitbash", 8),
		("powershell", 9),
		("python", 10),
		("julia", 11),
		("nushell", 12),
		("node", 13),
		("xonsh", 14),
	] {
		assert_eq!(Values.get(Key), Some(&Expected), "{Key}");
	}

	for Each in super::Table::Shell::Rows::Const {
		if let Some(Value) = Each.VanillaValue {
			for Key in Each.VanillaKeys {
				assert_eq!(Values.get(Key), Some(&Value), "{Key}");
			}
		}
	}
}

#[test]
fn ShellName_Strips_Exe_And_Lowercases() {
	assert_eq!(super::Resolve::ShellName("C:\\Git\\bin\\BASH.EXE"), "bash");

	assert_eq!(
		super::Resolve::ShellName(
			"C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\PowerShell.exe"
		),
		"powershell"
	);

	assert_eq!(super::Resolve::ShellName("/usr/bin/pwsh"), "pwsh");

	assert_eq!(super::Resolve::ShellName(""), "");
}

#[test]
fn ResolveNamedShell_Resolves_Table_Aliases() {
	let Windows = FakeProbe::New()
		.WithExecutable("pwsh", "C:/pwsh.exe")
		.WithExecutable("powershell", "C:/powershell.exe")
		.WithExecutable("cmd", "C:/cmd.exe")
		.WithExecutable("bash", "C:/bash.exe")
		.WithExecutable("my-shell", "C:/my-shell.exe")
		.WithGitBash("C:/Git/bin/bash.exe");

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,
			super::Platform::TerminalPlatformEnumType::Windows,
			"PowerShell"
		),
		Some("C:/pwsh.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,
			super::Platform::TerminalPlatformEnumType::Windows,
			"Windows PowerShell"
		),
		Some("C:/powershell.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,
			super::Platform::TerminalPlatformEnumType::Windows,
			"Git Bash"
		),
		Some("C:/Git/bin/bash.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,
			super::Platform::TerminalPlatformEnumType::Windows,
			"Command Prompt"
		),
		Some("C:/cmd.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,
			super::Platform::TerminalPlatformEnumType::Windows,
			"my-shell"
		),
		Some("C:/my-shell.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,
			super::Platform::TerminalPlatformEnumType::Windows,
			"missing-shell"
		),
		None
	);

	let Unix = FakeProbe::New()
		.WithExecutable("pwsh", "/usr/bin/pwsh")
		.WithExecutable("bash", "/usr/bin/bash");

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Unix,
			super::Platform::TerminalPlatformEnumType::Unix,
			"PowerShell"
		),
		Some("/usr/bin/pwsh".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Unix,
			super::Platform::TerminalPlatformEnumType::Unix,
			"Git Bash"
		),
		Some("/usr/bin/bash".to_string())
	);
}

#[test]
fn ResolveDefaultProfile_Preserves_Precedence() {
	let Probe = FakeProbe::New()
		.WithExecutable("bash", "/usr/bin/bash")
		.WithExecutable("zsh", "/usr/bin/zsh");

	let Legacy = super::Resolve::ResolveDefaultProfile(
		&Probe,
		super::Platform::TerminalPlatformEnumType::Unix,
		Some("/custom/bash"),
		Some(&["-x".to_string()]),
		Some("zsh"),
		None,
	);

	assert_eq!(Legacy.Name, "bash");

	assert_eq!(Legacy.Path, "/custom/bash");

	assert_eq!(Legacy.Args, vec!["-x".to_string()]);

	let Profiles = json!({ "Mine": { "args": ["-l"], "path": "/opt/mine" } });

	let Configured = super::Resolve::ResolveDefaultProfile(
		&Probe,
		super::Platform::TerminalPlatformEnumType::Unix,
		None,
		None,
		Some("Mine"),
		Some(&Profiles),
	);

	assert_eq!(Configured.Name, "Mine");

	assert_eq!(Configured.Path, "/opt/mine");

	assert_eq!(Configured.Args, vec!["-l".to_string()]);

	let Named = super::Resolve::ResolveDefaultProfile(
		&Probe,
		super::Platform::TerminalPlatformEnumType::Unix,
		None,
		None,
		Some("bash"),
		None,
	);

	assert_eq!(Named.Name, "bash");

	assert_eq!(Named.Path, "/usr/bin/bash");

	assert!(Named.Args.is_empty());
}

#[test]
fn Platform_Default_Order_Is_Table_Driven() {
	let Pwsh = FakeProbe::New()
		.WithExecutable("pwsh", "C:/pwsh.exe")
		.WithExecutable("powershell", "C:/powershell.exe");

	let Default = super::Resolve::PlatformDefaultProfile(
		&Pwsh,
		super::Platform::TerminalPlatformEnumType::Windows,
	)
	.unwrap();

	assert_eq!(Default.Name, "PowerShell");

	assert_eq!(Default.Path, "C:/pwsh.exe");

	let Powershell =
		FakeProbe::New().WithExecutable("powershell", "C:/powershell.exe");

	let Default = super::Resolve::PlatformDefaultProfile(
		&Powershell,
		super::Platform::TerminalPlatformEnumType::Windows,
	)
	.unwrap();

	assert_eq!(Default.Name, "Windows PowerShell");

	assert_eq!(Default.Path, "C:/powershell.exe");

	let Comspec =
		FakeProbe::New().WithEnvironment("COMSPEC", "C:/Windows/cmd.exe");

	let Default = super::Resolve::PlatformDefaultProfile(
		&Comspec,
		super::Platform::TerminalPlatformEnumType::Windows,
	)
	.unwrap();

	assert_eq!(Default.Name, "Command Prompt");

	assert_eq!(Default.Path, "C:/Windows/cmd.exe");

	let Empty = FakeProbe::New();

	let Default = super::Resolve::PlatformDefaultProfile(
		&Empty,
		super::Platform::TerminalPlatformEnumType::Windows,
	)
	.unwrap();

	assert_eq!(Default.Name, "Command Prompt");

	assert_eq!(Default.Path, "cmd.exe");

	let ShellEnv = FakeProbe::New().WithEnvironment("SHELL", "/bin/zsh");

	let Default = super::Resolve::PlatformDefaultProfile(
		&ShellEnv,
		super::Platform::TerminalPlatformEnumType::Unix,
	)
	.unwrap();

	assert_eq!(Default.Name, "zsh");

	assert_eq!(Default.Path, "/bin/zsh");

	let Absolute = FakeProbe::New().WithFile("/bin/zsh");

	let Default = super::Resolve::PlatformDefaultProfile(
		&Absolute,
		super::Platform::TerminalPlatformEnumType::Unix,
	)
	.unwrap();

	assert_eq!(Default.Name, "zsh");

	assert_eq!(Default.Path, "/bin/zsh");

	assert_eq!(
		super::Resolve::PlatformDefaultProfile(
			&Empty,
			super::Platform::TerminalPlatformEnumType::Unix
		),
		None
	);

	let Fallback = super::Resolve::ResolveDefaultProfile(
		&Empty,
		super::Platform::TerminalPlatformEnumType::Unix,
		None,
		None,
		None,
		None,
	);

	assert_eq!(Fallback.Name, "sh");

	assert_eq!(Fallback.Path, "sh");
}

#[test]
fn ResolveAutomationProfile_Prefers_Configured_Path() {
	let Default = super::Resolve::Resolved {
		Name: "bash".to_string(),

		Path: "/bin/bash".to_string(),

		Args: Vec::new(),
	};

	let Automation =
		json!({ "args": ["-NoProfile"], "name": "Task", "path": "/opt/pwsh" });

	let Resolved =
		super::Resolve::ResolveAutomationProfile(Some(&Automation), &Default);

	assert_eq!(Resolved.Name, "Task");

	assert_eq!(Resolved.Path, "/opt/pwsh");

	assert_eq!(Resolved.Args, vec!["-NoProfile".to_string()]);

	assert_eq!(
		super::Resolve::ResolveAutomationProfile(None, &Default),
		Default
	);
}

#[test]
fn Environment_Merge_Orders_Layers_On_Windows() {
	let Inherited = vec![
		("VSCODE_PID".to_string(), "1".to_string()),
		("ELECTRON_RUN_AS_NODE".to_string(), "1".to_string()),
		("Path".to_string(), "C:/bin".to_string()),
		("KEEP".to_string(), "1".to_string()),
	];

	let Integration = vec![("ZDOTDIR".to_string(), "C:/tmp/z".to_string())];

	let mut Overrides: BBTreeMap<String, Option<String>> = BBTreeMap::new();

	Overrides.insert("KEEP".to_string(), Some("2".to_string()));

	Overrides.insert("REMOVE".to_string(), None);

	let Merged = super::Environment::Merge(
		super::Platform::TerminalPlatformEnumType::Windows,
		Inherited,
		|Map| {
			Map.insert("PATH".to_string(), "C:/ext;C:/bin".to_string());

			Map.insert("EXTENSION_ONLY".to_string(), "yes".to_string());
		},
		&Integration,
		"abc",
		Some(&Overrides),
	);

	assert_eq!(Merged.Environment.get("VSCODE_PID"), None);

	assert_eq!(Merged.Environment.get("ELECTRON_RUN_AS_NODE"), None);

	assert_eq!(
		Merged.Environment.get("TERM_PROGRAM").map(String::as_str),
		Some("vscode")
	);

	assert_eq!(
		Merged.Environment.get("COLORTERM").map(String::as_str),
		Some("truecolor")
	);

	assert_eq!(Merged.Environment.get("TERM"), None);

	assert_eq!(
		Merged.Environment.get("Path").map(String::as_str),
		Some("C:/bin")
	);

	assert_eq!(Merged.Environment.get("PATH"), None);

	assert_eq!(
		Merged.Environment.get("EXTENSION_ONLY").map(String::as_str),
		Some("yes")
	);

	assert_eq!(
		Merged.Environment.get("ZDOTDIR").map(String::as_str),
		Some("C:/tmp/z")
	);

	assert_eq!(
		Merged.Environment.get("VSCODE_NONCE").map(String::as_str),
		Some("abc")
	);

	assert_eq!(Merged.Environment.get("KEEP").map(String::as_str), Some("2"));

	assert_eq!(Merged.Environment.get("REMOVE"), None);

	assert_eq!(Merged.Removed, vec!["REMOVE".to_string()]);
}

#[test]
fn Environment_Merge_Keeps_Case_Variants_On_Unix() {
	let Merged = super::Environment::Merge(
		super::Platform::TerminalPlatformEnumType::Unix,
		vec![
			("VSCODE_PID".to_string(), "1".to_string()),
			("Path".to_string(), "/bin".to_string()),
			("PATH".to_string(), "/usr/bin".to_string()),
		],
		|_| {},
		&[],
		"nonce",
		None,
	);

	assert_eq!(Merged.Environment.get("VSCODE_PID"), None);

	assert_eq!(
		Merged.Environment.get("Path").map(String::as_str),
		Some("/bin")
	);

	assert_eq!(
		Merged.Environment.get("PATH").map(String::as_str),
		Some("/usr/bin")
	);

	assert_eq!(
		Merged.Environment.get("TERM").map(String::as_str),
		Some("xterm-256color")
	);

	assert_eq!(
		Merged.Environment.get("VSCODE_NONCE").map(String::as_str),
		Some("nonce")
	);

	assert!(Merged.Removed.is_empty());
}

#[test]
fn Environment_Set_And_Remove_Fold_Case_On_Windows() {
	let mut Environment: BBTreeMap<String, String> = BBTreeMap::new();

	super::Environment::Set(
		super::Platform::TerminalPlatformEnumType::Windows,
		&mut Environment,
		"Path",
		"full",
	);

	super::Environment::Set(
		super::Platform::TerminalPlatformEnumType::Windows,
		&mut Environment,
		"PATH",
		"reduced",
	);

	assert_eq!(Environment.len(), 1);

	assert_eq!(Environment.get("PATH").map(String::as_str), Some("reduced"));

	super::Environment::Remove(
		super::Platform::TerminalPlatformEnumType::Windows,
		&mut Environment,
		"path",
	);

	assert!(Environment.is_empty());

	let mut Unix: BBTreeMap<String, String> = BBTreeMap::new();

	super::Environment::Set(
		super::Platform::TerminalPlatformEnumType::Unix,
		&mut Unix,
		"Path",
		"full",
	);

	super::Environment::Set(
		super::Platform::TerminalPlatformEnumType::Unix,
		&mut Unix,
		"PATH",
		"reduced",
	);

	assert_eq!(Unix.len(), 2);
}

#[test]
fn OSC_Rows_Keep_Upstream_EnvironmentJSON_Compatibility() {
	let Upstream = super::Table::OSC::OSCOf::Fn(633, "EnvJson").unwrap();

	let Land = super::Table::OSC::OSCOf::Fn(633, "EnvJSON").unwrap();

	assert_eq!(Upstream.Symbol, "VSCode_EnvironmentJSON");

	assert_eq!(Land.Symbol, "VSCode_EnvironmentJSON");

	assert_eq!(Upstream.Code, "EnvJson");

	assert_eq!(Land.LandCode, "EnvJSON");

	assert!(Upstream.Handled);

	assert!(Upstream.Nonce == super::OSC::Nonce::Required);

	assert!(super::Table::OSC::OSCOf::Fn(633, "A").unwrap().Handled);

	assert!(!super::Table::OSC::OSCOf::Fn(133, "A").unwrap().Handled);

	assert!(
		super::Table::OSC::OSCOf::Fn(633, "P")
			.unwrap()
			.LandFormat
			.contains("cwd=")
	);
}

#[test]
fn Persistence_Rows_Own_Keys_And_Delegate_Storage_Key() {
	assert_eq!(
		super::Table::Persistence::PersistenceOfID::Fn("DefaultProfile")
			.unwrap()
			.Key,
		"terminal.integrated.defaultProfile"
	);

	assert_eq!(
		super::Table::Persistence::PersistenceOfKey::Fn(
			"terminal.integrated.profiles",
		)
		.unwrap()
		.ID,
		"Profiles"
	);

	let Storage =
		super::Table::Persistence::PersistenceOfID::Fn("TerminalLayoutInfo")
			.unwrap();

	assert!(Storage.Key.is_empty());

	assert!(Storage.Owner.contains("Common::IPC::Channel"));
}

struct FakeProbe {
	Executables: BBTreeMap<String, String>,

	Environment: BBTreeMap<String, String>,

	Files: BBTreeSet<String>,

	GitBash: Option<String>,
}

impl FakeProbe {
	fn New() -> Self {
		Self {
			Executables: BBTreeMap::new(),

			Environment: BBTreeMap::new(),

			Files: BBTreeSet::new(),

			GitBash: None,
		}
	}

	fn WithExecutable(mut self, Name: &str, Path: &str) -> Self {
		self.Executables.insert(Name.to_string(), Path.to_string());

		self
	}

	fn WithEnvironment(mut self, Key: &str, Value: &str) -> Self {
		self.Environment.insert(Key.to_string(), Value.to_string());

		self
	}

	fn WithFile(mut self, Path: &str) -> Self {
		self.Files.insert(Path.to_string());

		self
	}

	fn WithGitBash(mut self, Path: &str) -> Self {
		self.GitBash = Some(Path.to_string());

		self
	}
}

impl super::Resolve::Probe for FakeProbe {
	fn FindExecutable(&self, Name: &str) -> Option<String> {
		self.Executables.get(Name).cloned()
	}

	fn GitBashPath(&self) -> Option<String> { self.GitBash.clone() }

	fn Environment(&self, Key: &str) -> Option<String> {
		self.Environment.get(Key).cloned()
	}

	fn IsFile(&self, Path: &str) -> bool { self.Files.contains(Path) }
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::json;
