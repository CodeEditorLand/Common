//! # Common::Terminal::Resolve: the one terminal profile-resolution owner
//!
//! ## Contract
//!
//! - `Probe`: host access supplied by the caller: `FindExecutable(Name)`,
//!   `GitBashPath()`, `Environment(Key)` and `IsFile(Path)`. Mountain supplies
//!   the real probe (`Terminal::Discovery::HostProbe`); tests supply a fake.
//! - `ShellName(ShellPath) -> String`: file name with a trailing `.exe` (any
//!   case) stripped and ASCII-lowercased; empty when there is no file name.
//! - `ResolveNamedShell(Probe, Platform, Name) -> Option<String>`: resolves a
//!   profile name through `Table::Shell::Rows::Const`: `COMSPEC` first for
//!   Command Prompt, Git for Windows locations first for Git Bash on Windows,
//!   Windows candidate lists on Windows and default candidates elsewhere; an
//!   unknown name falls back to `Probe::FindExecutable(Name)`.
//! - `ProfileEntry(Profiles, Name) -> Option<Resolved>`: reads one named
//!   `terminal.integrated.profiles.<platform>` entry (string path or `{ path,
//!   args }` object).
//! - `PlatformDefaultProfile(Probe, Platform) -> Option<Resolved>`: runs the
//!   ordered `Table::DefaultStep::Rows::Const` (`Environment`, `Path`,
//!   `Absolute`) and returns the Windows fallback row at the end; returns
//!   `None` on Unix so `ResolveDefaultProfile` owns the Unix fallback.
//! - `ResolveDefaultProfile(Probe, Platform, LegacyShell, LegacyShellArgs,
//!   DefaultProfileName, Profiles) -> Resolved`: legacy shell first, then the
//!   configured profile entry or named shell, then the platform defaults, then
//!   the platform fallback row. Empty/missing values fall through.
//! - `ResolveAutomationProfile(Automation, Default) -> Resolved`: a configured
//!   automation profile with a non-empty `path` wins, otherwise `Default`.
//!
//! ## Limits
//!
//! - Never executes a candidate shell or reads configuration itself; it only
//!   probes through `Probe`. A configured profile `path` is returned as written
//!   and is not checked for existence.

/// Host access supplied to profile resolution.
pub trait Probe {
	/// Resolves `Name` as an existing path or an executable on `PATH`.
	fn FindExecutable(&self, Name: &str) -> Option<String>;

	/// Probes the common Git for Windows install locations for `bash.exe`.
	fn GitBashPath(&self) -> Option<String> { None }

	/// Reads an environment variable (empty values count as absent to callers).
	fn Environment(&self, Key: &str) -> Option<String>;

	/// Whether `Path` is an existing file.
	fn IsFile(&self, Path: &str) -> bool;
}

/// A terminal profile resolved from configuration or platform defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
	/// Human-readable profile name (for example `PowerShell` or `bash`).
	pub Name: String,

	/// Executable path or command name used to spawn the shell.
	pub Path: String,

	/// Extra arguments configured for the profile.
	pub Args: Vec<String>,
}

/// Returns the normalized shell binary name for `ShellPath`.
pub fn ShellName(ShellPath: &str) -> String {
	let Name =
		Path::new(ShellPath).file_name().and_then(|N| N.to_str()).unwrap_or("");

	let Stem = match Name.len().checked_sub(4) {
		Some(Cut)
			if Name.is_char_boundary(Cut)
				&& Name[Cut..].eq_ignore_ascii_case(".exe") =>
		{
			&Name[..Cut]
		},

		_ => Name,
	};

	Stem.to_ascii_lowercase()
}

/// Reads a JSON string array (for example a profile's `args`).
pub fn StringArrayOf(Value: Option<&Value>) -> Vec<String> {
	Value
		.and_then(Value::as_array)
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default()
}

/// Resolves a profile name to its executable through the shell table.
pub fn ResolveNamedShell(
	Probe: &dyn Probe,

	Platform: super::Platform::TerminalPlatformEnumType,

	Name: &str,
) -> Option<String> {
	if let Some(Row) =
		super::Table::Shell::ShellOfAlias::Fn(&Name.trim().to_lowercase())
	{
		if let Some(EnvKey) = Row.EnvironmentFirst {
			if let Some(Value) = Probe.Environment(EnvKey) {
				if !Value.is_empty() {
					return Some(Value);
				}
			}

			if Row.ID == "cmd" {
				return Probe.FindExecutable("cmd");
			}
		}

		if Row.GitBashProbe
			&& Platform == super::Platform::TerminalPlatformEnumType::Windows
		{
			if let Some(Found) = Probe.GitBashPath() {
				return Some(Found);
			}
		}

		let Candidates: &[&str] = if Platform
			== super::Platform::TerminalPlatformEnumType::Windows
			&& !Row.WindowsExecutables.is_empty()
		{
			Row.WindowsExecutables
		} else {
			Row.Executables
		};

		for Candidate in Candidates {
			if let Some(Found) = Probe.FindExecutable(Candidate) {
				return Some(Found);
			}
		}

		return None;
	}

	Probe.FindExecutable(Name)
}

/// Reads one named entry from `terminal.integrated.profiles.<platform>`.
pub fn ProfileEntry(Profiles: Option<&Value>, Name: &str) -> Option<Resolved> {
	let Entry = Profiles?.as_object()?.get(Name)?;

	if Entry.is_null() {
		return None;
	}

	if let Some(Path) = Entry.as_str() {
		if !Path.is_empty() {
			return Some(Resolved {
				Args: Vec::new(),

				Name: Name.to_string(),

				Path: Path.to_string(),
			});
		}
	}

	let Path = Entry.get("path").and_then(Value::as_str)?;

	if Path.is_empty() {
		return None;
	}

	Some(Resolved {
		Args: StringArrayOf(Entry.get("args")),

		Name: Name.to_string(),

		Path: Path.to_string(),
	})
}

/// Returns the platform default shell profile.
pub fn PlatformDefaultProfile(
	Probe: &dyn Probe,

	Platform: super::Platform::TerminalPlatformEnumType,
) -> Option<Resolved> {
	for Each in super::Table::DefaultStep::DefaultStepsFor::Fn(Platform) {
		match Each.Kind {
			super::DefaultStep::Kind::Environment => {
				if let Some(Value) = Probe.Environment(Each.Value) {
					if !Value.is_empty() {
						let Name = if Each.Profile.is_empty() {
							ShellName(&Value)
						} else {
							Each.Name.to_string()
						};

						return Some(Resolved {
							Args: Vec::new(),
							Name,
							Path: Value,
						});
					}
				}
			},

			super::DefaultStep::Kind::Path => {
				if let Some(Found) = Probe.FindExecutable(Each.Value) {
					return Some(Resolved {
						Args: Vec::new(),

						Name: Each.Name.to_string(),

						Path: Found,
					});
				}
			},

			super::DefaultStep::Kind::Absolute => {
				if Probe.IsFile(Each.Value) {
					return Some(Resolved {
						Args: Vec::new(),

						Name: Each.Name.to_string(),

						Path: Each.Value.to_string(),
					});
				}
			},

			super::DefaultStep::Kind::Fallback => {},
		}
	}

	if Platform == super::Platform::TerminalPlatformEnumType::Windows {
		if let Some(Fallback) =
			super::Table::DefaultStep::FallbackFor::Fn(Platform)
		{
			return Some(Resolved {
				Args: Vec::new(),

				Name: Fallback.Name.to_string(),

				Path: Fallback.Value.to_string(),
			});
		}
	}

	None
}

/// Resolves the default profile from legacy shell settings, the configured
/// default profile name and platform defaults.
pub fn ResolveDefaultProfile(
	Probe: &dyn Probe,

	Platform: super::Platform::TerminalPlatformEnumType,

	LegacyShell: Option<&str>,

	LegacyShellArgs: Option<&[String]>,

	DefaultProfileName: Option<&str>,

	Profiles: Option<&Value>,
) -> Resolved {
	if let Some(Path) = LegacyShell.filter(|Each| !Each.is_empty()) {
		return Resolved {
			Args: LegacyShellArgs.map(|Each| Each.to_vec()).unwrap_or_default(),

			Name: ShellName(Path),

			Path: Path.to_string(),
		};
	}

	if let Some(Name) = DefaultProfileName.filter(|Each| !Each.is_empty()) {
		if let Some(Profile) = ProfileEntry(Profiles, Name) {
			return Profile;
		}

		if let Some(Path) = ResolveNamedShell(Probe, Platform, Name) {
			return Resolved { Args: Vec::new(), Name: Name.to_string(), Path };
		}
	}

	if let Some(Profile) = PlatformDefaultProfile(Probe, Platform) {
		return Profile;
	}

	if let Some(Fallback) =
		super::Table::DefaultStep::FallbackFor::Fn(Platform)
	{
		return Resolved {
			Args: Vec::new(),

			Name: Fallback.Name.to_string(),

			Path: Fallback.Value.to_string(),
		};
	}

	Resolved {
		Args: Vec::new(),

		Name: "sh".to_string(),

		Path: "sh".to_string(),
	}
}

/// Resolves the automation profile, falling back to the default profile.
pub fn ResolveAutomationProfile(
	Automation: Option<&Value>,

	Default: &Resolved,
) -> Resolved {
	if let Some(Value::Object(Object)) = Automation {
		if let Some(Path) = Object
			.get("path")
			.and_then(Value::as_str)
			.filter(|Each| !Each.is_empty())
		{
			return Resolved {
				Args: StringArrayOf(Object.get("args")),

				Name: Object
					.get("name")
					.and_then(Value::as_str)
					.unwrap_or("Automation")
					.to_string(),

				Path: Path.to_string(),
			};
		}
	}

	Default.clone()
}

use std::path::Path;

use serde_json::Value;
