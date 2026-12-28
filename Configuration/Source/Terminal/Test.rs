//! # Common::Terminal::Test: terminal registry, resolution and environment-merge tests
//!
//! ## Contract
//!
//! - Pins the table counts and uniqueness, the 15 upstream
//!   `TerminalShellTypeValues` entries, the `EnvJson`/`EnvJSON` compatibility
//!   row, the ordered profile-resolution behavior for Windows and Unix, and the
//!   ordered environment merge (including Windows case folding and launch
//!   overrides).
//!
//! ## Limits
//!
//! - Test-only module (`#[cfg(test)]`); uses a fake `Probe` so no host
//!   filesystem, environment or process is touched.

#[test]
fn Table_Is_Valid_And_Pinned() {

	super::Validate::Table().unwrap();

	assert_eq!(super::Table::ShellRows.len(), 21);

	assert_eq!(super::Table::ProfileRows.len(), 12);

	assert_eq!(super::Table::DefaultStepRows.len(), 15);

	assert_eq!(super::Table::EnvironmentRows.len(), 18);

	assert_eq!(super::Table::OscRows.len(), 24);

	assert_eq!(super::Table::PtyRows.len(), 4);

	assert_eq!(super::Table::PersistenceRows.len(), 18);
}

#[test]
fn ShellType_Values_Match_ExtHostTypes() {

	let mut Values:BTreeMap<&str, u8> = BTreeMap::new();

	for Each in super::Table::ShellRows {
		if let Some(Value) = Each.VanillaValue {
			for Key in Each.VanillaKeys {
				Values.insert(*Key, Value);
			}
		}
	}

	assert_eq!(Values.len(), 15);

	assert_eq!(Values.get("sh"), Some(&1));

	assert_eq!(Values.get("bash"), Some(&2));

	assert_eq!(Values.get("fish"), Some(&3));

	assert_eq!(Values.get("csh"), Some(&4));

	assert_eq!(Values.get("ksh"), Some(&5));

	assert_eq!(Values.get("zsh"), Some(&6));

	assert_eq!(Values.get("cmd"), Some(&7));

	assert_eq!(Values.get("commandprompt"), Some(&7));

	assert_eq!(Values.get("gitbash"), Some(&8));

	assert_eq!(Values.get("powershell"), Some(&9));

	assert_eq!(Values.get("python"), Some(&10));

	assert_eq!(Values.get("julia"), Some(&11));

	assert_eq!(Values.get("nushell"), Some(&12));

	assert_eq!(Values.get("node"), Some(&13));

	assert_eq!(Values.get("xonsh"), Some(&14));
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

			super::Platform::Enum::Windows,

			"PowerShell"
		),

		Some("C:/pwsh.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,

			super::Platform::Enum::Windows,

			"Windows PowerShell"
		),

		Some("C:/powershell.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,

			super::Platform::Enum::Windows,

			"Git Bash"
		),

		Some("C:/Git/bin/bash.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,

			super::Platform::Enum::Windows,

			"Command Prompt"
		),

		Some("C:/cmd.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,

			super::Platform::Enum::Windows,

			"my-shell"
		),

		Some("C:/my-shell.exe".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Windows,

			super::Platform::Enum::Windows,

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

			super::Platform::Enum::Unix,

			"PowerShell"
		),

		Some("/usr/bin/pwsh".to_string())
	);

	assert_eq!(
		super::Resolve::ResolveNamedShell(
			&Unix,

			super::Platform::Enum::Unix,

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

		super::Platform::Enum::Unix,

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

		super::Platform::Enum::Unix,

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

		super::Platform::Enum::Unix,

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

		super::Platform::Enum::Windows,
	)
	.unwrap();

	assert_eq!(Default.Name, "PowerShell");

	assert_eq!(Default.Path, "C:/pwsh.exe");

	let Powershell =
		FakeProbe::New().WithExecutable("powershell", "C:/powershell.exe");

	let Default = super::Resolve::PlatformDefaultProfile(
		&Powershell,

		super::Platform::Enum::Windows,
	)
	.unwrap();

	assert_eq!(Default.Name, "Windows PowerShell");

	assert_eq!(Default.Path, "C:/powershell.exe");

	let Comspec =
		FakeProbe::New().WithEnvironment("COMSPEC", "C:/Windows/cmd.exe");

	let Default = super::Resolve::PlatformDefaultProfile(
		&Comspec,

		super::Platform::Enum::Windows,
	)
	.unwrap();

	assert_eq!(Default.Name, "Command Prompt");

	assert_eq!(Default.Path, "C:/Windows/cmd.exe");

	let Empty = FakeProbe::New();

	let Default = super::Resolve::PlatformDefaultProfile(
		&Empty,

		super::Platform::Enum::Windows,
	)
	.unwrap();

	assert_eq!(Default.Name, "Command Prompt");

	assert_eq!(Default.Path, "cmd.exe");

	let ShellEnv = FakeProbe::New().WithEnvironment("SHELL", "/bin/zsh");

	let Default = super::Resolve::PlatformDefaultProfile(
		&ShellEnv,

		super::Platform::Enum::Unix,
	)
	.unwrap();

	assert_eq!(Default.Name, "zsh");

	assert_eq!(Default.Path, "/bin/zsh");

	let Absolute = FakeProbe::New().WithFile("/bin/zsh");

	let Default = super::Resolve::PlatformDefaultProfile(
		&Absolute,

		super::Platform::Enum::Unix,
	)
	.unwrap();

	assert_eq!(Default.Name, "zsh");

	assert_eq!(Default.Path, "/bin/zsh");

	assert_eq!(
		super::Resolve::PlatformDefaultProfile(
			&Empty,

			super::Platform::Enum::Unix
		),

		None
	);

	let Fallback = super::Resolve::ResolveDefaultProfile(
		&Empty,

		super::Platform::Enum::Unix,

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
		Name:"bash".to_string(),

		Path:"/bin/bash".to_string(),

		Args:Vec::new(),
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

	let mut Overrides:HashMap<String, Option<String>> = HashMap::new();

	Overrides.insert("KEEP".to_string(), Some("2".to_string()));

	Overrides.insert("REMOVE".to_string(), None);

	let Merged = super::Environment::Merge(
		super::Platform::Enum::Windows,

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

	let Inherited = vec![
		("VSCODE_PID".to_string(), "1".to_string()),

		("Path".to_string(), "/bin".to_string()),

		("PATH".to_string(), "/usr/bin".to_string()),
	];

	let Merged = super::Environment::Merge(
		super::Platform::Enum::Unix,

		Inherited,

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

	let mut Environment:HashMap<String, String> = HashMap::new();

	super::Environment::Set(
		super::Platform::Enum::Windows,

		&mut Environment,

		"Path",

		"full",
	);

	super::Environment::Set(
		super::Platform::Enum::Windows,

		&mut Environment,

		"PATH",

		"reduced",
	);

	assert_eq!(Environment.len(), 1);

	assert_eq!(Environment.get("PATH").map(String::as_str), Some("reduced"));

	super::Environment::Remove(
		super::Platform::Enum::Windows,

		&mut Environment,

		"path",
	);

	assert!(Environment.is_empty());

	let mut Unix:HashMap<String, String> = HashMap::new();

	super::Environment::Set(
		super::Platform::Enum::Unix,

		&mut Unix,

		"Path",

		"full",
	);

	super::Environment::Set(
		super::Platform::Enum::Unix,

		&mut Unix,

		"PATH",

		"reduced",
	);

	assert_eq!(Unix.len(), 2);
}

#[test]
fn Osc_Rows_Keep_EnvJson_And_EnvJSON_Compatibility() {

	let Upstream = super::Table::OscOf(633, "EnvJson").unwrap();

	let Land = super::Table::OscOf(633, "EnvJSON").unwrap();

	assert_eq!(Upstream.Symbol, "VSCode_EnvironmentJSON");

	assert_eq!(Land.Symbol, "VSCode_EnvironmentJSON");

	assert_eq!(Upstream.Code, "EnvJson");

	assert_eq!(Land.LandCode, "EnvJSON");

	assert!(Upstream.Handled);

	assert!(Upstream.Nonce == super::Osc::Nonce::Required);

	assert!(super::Table::OscOf(633, "A").unwrap().Handled);

	assert!(!super::Table::OscOf(133, "A").unwrap().Handled);

	assert!(super::Table::OscOf(633, "P").unwrap().LandFormat.contains("cwd="));
}

#[test]
fn Persistence_Rows_Own_Keys_And_Delegate_Storage_Key() {

	assert_eq!(
		super::Table::PersistenceOfID("DefaultProfile").unwrap().Key,

		"terminal.integrated.defaultProfile"
	);

	assert_eq!(
		super::Table::PersistenceOfKey("terminal.integrated.profiles")
			.unwrap()
			.ID,

		"Profiles"
	);

	let Storage = super::Table::PersistenceOfID("TerminalLayoutInfo").unwrap();

	assert!(Storage.Key.is_empty());

	assert!(Storage.Owner.contains("Common::IPC::Channel"));
}

struct FakeProbe {

	Executables:BTreeMap<String, String>,

	Environment:BTreeMap<String, String>,

	Files:BTreeSet<String>,

	GitBash:Option<String>,
}

impl FakeProbe {

	fn New() -> Self {
		Self {
			Executables:BTreeMap::new(),

			Environment:BTreeMap::new(),

			Files:BTreeSet::new(),

			GitBash:None,
		}
	}

	fn WithExecutable(mut self, Name:&str, Path:&str) -> Self {
		self.Executables.insert(Name.to_string(), Path.to_string());

		self
	}

	fn WithEnvironment(mut self, Key:&str, Value:&str) -> Self {
		self.Environment.insert(Key.to_string(), Value.to_string());

		self
	}

	fn WithFile(mut self, Path:&str) -> Self {
		self.Files.insert(Path.to_string());

		self
	}

	fn WithGitBash(mut self, Path:&str) -> Self {
		self.GitBash = Some(Path.to_string());

		self
	}
}

impl super::Resolve::Probe for FakeProbe {

	fn FindExecutable(&self, Name:&str) -> Option<String> {
		self.Executables.get(Name).cloned()
	}

	fn GitBashPath(&self) -> Option<String> { self.GitBash.clone() }

	fn Environment(&self, Key:&str) -> Option<String> {
		self.Environment.get(Key).cloned()
	}

	fn IsFile(&self, Path:&str) -> bool { self.Files.contains(Path) }
}

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::json;
