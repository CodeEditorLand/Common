//! # Common::Terminal::Validate: terminal registry table validation
//!
//! ## Contract
//!
//! - `Table() -> Result<(), Error>`: validates every `Common::Terminal::Table`
//!   row group:
//!   - shells have unique ids, symbols, aliases and vanilla keys; every
//!     integration script is non-empty; an alias-bearing shell names PATH
//!     candidates; `VanillaValue` stays in `1..=14`;
//!   - profiles have unique names and symbols and name an existing shell;
//!   - default steps have unique order per platform, reference existing
//!     profiles, and keep `Environment`/`Path`/`Absolute`/`Fallback` values
//!     non-empty (one fallback per platform, one Unix `SHELL` step);
//!   - environment rows have unique symbols and non-empty keys; `Set` rows have
//!     values; only `StripPrefix` rows live in the `Inherited` layer;
//!   - OSC rows have unique symbols and unique `(Ps, Code)`; `Ps` matches the
//!     protocol; `LandCode` is non-empty; only `VSCode` 633 rows are `Handled`;
//!   - PTY rows have unique ids and symbols;
//!   - persistence rows have unique ids and symbols; settings carry a
//!     `terminal.integrated.*` key without a platform suffix; `StorageKey` rows
//!     carry an empty key and a non-empty owner.
//! - `Error`: `Empty`, `Duplicate`, `Unknown` or `Invalid` with the row group
//!   and offending value.
//!
//! ## Limits
//!
//! - Validates the authored rows only; it does not probe the host or read
//!   configuration.

/// Validates every terminal registry row group.
pub fn Table() -> Result<(), Error> {
	let mut ShellIDs: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut ShellSymbols: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut ShellAliases: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut ShellKeys: BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in super::Table::Shell::Rows::Const {
		if Each.ID.is_empty() {
			return Err(Error::Empty("Shell.ID", Each.Symbol.to_string()));
		}

		for (Field, Value) in [
			("Shell.Symbol", Each.Symbol),
			("Shell.UpstreamName", Each.UpstreamName),
			("Shell.ProfileName", Each.ProfileName),
			("Shell.Upstream", Each.Upstream),
		] {
			if Value.trim().is_empty() {
				return Err(Error::Empty(Field, Each.ID.to_string()));
			}
		}

		if !ShellIDs.insert(Each.ID) {
			return Err(Error::Duplicate("Shell.ID", Each.ID.to_string()));
		}

		if !ShellSymbols.insert(Each.Symbol) {
			return Err(Error::Duplicate(
				"Shell.Symbol",
				Each.Symbol.to_string(),
			));
		}

		for Alias in Each.Aliases {
			if !ShellAliases.insert(Alias) {
				return Err(Error::Duplicate(
					"Shell.Aliases",
					(*Alias).to_string(),
				));
			}
		}

		for Key in Each.VanillaKeys {
			if !ShellKeys.insert(Key) {
				return Err(Error::Duplicate(
					"Shell.VanillaKeys",
					(*Key).to_string(),
				));
			}
		}

		if let Some(Value) = Each.VanillaValue {
			if !(1..=14).contains(&Value) {
				return Err(Error::Invalid(
					"Shell.VanillaValue",
					Each.ID.to_string(),
				));
			}

			if Each.VanillaKeys.is_empty() && Each.ID != "powershell" {
				return Err(Error::Invalid(
					"Shell.VanillaKeys",
					Each.ID.to_string(),
				));
			}
		}

		if !Each.Aliases.is_empty()
			&& Each.Executables.is_empty()
			&& Each.WindowsExecutables.is_empty()
		{
			return Err(Error::Invalid(
				"Shell.Executables",
				Each.ID.to_string(),
			));
		}

		if let Some(Integration) = Each.Integration {
			if Integration.Script.trim().is_empty() {
				return Err(Error::Empty(
					"Shell.Integration.Script",
					Each.ID.to_string(),
				));
			}
		}
	}

	let mut ProfileNames: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut ProfileSymbols: BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in super::Table::Profile::Rows::Const {
		if Each.Name.is_empty() {
			return Err(Error::Empty("Profile.Name", Each.Symbol.to_string()));
		}

		if !ProfileNames.insert(Each.Name) {
			return Err(Error::Duplicate(
				"Profile.Name",
				Each.Name.to_string(),
			));
		}

		if !ProfileSymbols.insert(Each.Symbol) {
			return Err(Error::Duplicate(
				"Profile.Symbol",
				Each.Symbol.to_string(),
			));
		}

		if super::Table::Shell::ShellOfID::Fn(Each.Shell).is_none() {
			return Err(Error::Unknown(
				"Profile.Shell",
				Each.Shell.to_string(),
			));
		}

		if Each.Upstream.trim().is_empty() {
			return Err(Error::Empty(
				"Profile.Upstream",
				Each.Name.to_string(),
			));
		}
	}

	let mut DefaultKeys: BBTreeSet<(
		super::Platform::TerminalPlatformEnumType,
		u8,
	)> = BBTreeSet::new();

	let mut Fallbacks: BBTreeSet<super::Platform::TerminalPlatformEnumType> =
		BBTreeSet::new();

	let mut UnixShellSteps: usize = 0;

	for Each in super::Table::DefaultStep::Rows::Const {
		if !DefaultKeys.insert((Each.Platform, Each.Order)) {
			return Err(Error::Duplicate(
				"DefaultStep.Order",
				format!("{:?}:{}", Each.Platform, Each.Order),
			));
		}

		if Each.Value.trim().is_empty() {
			return Err(Error::Empty(
				"DefaultStep.Value",
				format!("{:?}:{}", Each.Platform, Each.Order),
			));
		}

		if !Each.Profile.is_empty()
			&& super::Table::Profile::ProfileOfName::Fn(Each.Profile).is_none()
		{
			return Err(Error::Unknown(
				"DefaultStep.Profile",
				Each.Profile.to_string(),
			));
		}

		match Each.Kind {
			super::DefaultStep::Kind::Environment => {
				if Each.Profile.is_empty() {
					if Each.Platform
						!= super::Platform::TerminalPlatformEnumType::Unix
						|| Each.Value != "SHELL"
					{
						return Err(Error::Invalid(
							"DefaultStep.Environment",
							Each.Value.to_string(),
						));
					}

					UnixShellSteps += 1;
				}
			},

			super::DefaultStep::Kind::Path => {
				let Some(Profile) =
					super::Table::Profile::ProfileOfName::Fn(Each.Profile)
				else {
					return Err(Error::Unknown(
						"DefaultStep.Path",
						Each.Profile.to_string(),
					));
				};

				if !Profile.Executables.contains(&Each.Value) {
					return Err(Error::Invalid(
						"DefaultStep.Path",
						Each.Value.to_string(),
					));
				}
			},

			super::DefaultStep::Kind::Absolute => {
				if !Each.Value.starts_with('/') {
					return Err(Error::Invalid(
						"DefaultStep.Absolute",
						Each.Value.to_string(),
					));
				}
			},

			super::DefaultStep::Kind::Fallback => {
				if !Fallbacks.insert(Each.Platform) {
					return Err(Error::Duplicate(
						"DefaultStep.Fallback",
						format!("{:?}", Each.Platform),
					));
				}

				if Each.Name.is_empty() {
					return Err(Error::Empty(
						"DefaultStep.Fallback.Name",
						Each.Value.to_string(),
					));
				}
			},
		}
	}

	if UnixShellSteps != 1 {
		return Err(Error::Invalid(
			"DefaultStep.SHELL",
			UnixShellSteps.to_string(),
		));
	}

	for Platform in [
		super::Platform::TerminalPlatformEnumType::Windows,
		super::Platform::TerminalPlatformEnumType::Unix,
	] {
		if !Fallbacks.contains(&Platform) {
			return Err(Error::Missing(format!("{Platform:?} fallback")));
		}
	}

	let mut EnvironmentSymbols: BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in super::Table::Environment::Rows::Const {
		if Each.Key.is_empty() {
			return Err(Error::Empty(
				"Environment.Key",
				Each.Symbol.to_string(),
			));
		}

		if !EnvironmentSymbols.insert(Each.Symbol) {
			return Err(Error::Duplicate(
				"Environment.Symbol",
				Each.Symbol.to_string(),
			));
		}

		if Each.Kind == super::Environment::Kind::Set && Each.Value.is_empty() {
			return Err(Error::Empty(
				"Environment.Value",
				Each.Symbol.to_string(),
			));
		}

		if Each.Layer == super::Environment::Layer::Inherited
			&& Each.Kind != super::Environment::Kind::StripPrefix
		{
			return Err(Error::Invalid(
				"Environment.Layer",
				Each.Symbol.to_string(),
			));
		}

		if Each.Upstream.trim().is_empty() {
			return Err(Error::Empty(
				"Environment.Upstream",
				Each.Symbol.to_string(),
			));
		}
	}

	let mut OSCSymbols: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut OSCKeys: BBTreeSet<(u16, &'static str)> = BBTreeSet::new();

	for Each in super::Table::OSC::Rows::Const {
		if !OSCSymbols.insert(Each.Symbol) {
			return Err(Error::Duplicate(
				"OSC.Symbol",
				Each.Symbol.to_string(),
			));
		}

		if !OSCKeys.insert((Each.Ps, Each.Code)) {
			return Err(Error::Duplicate(
				"OSC.Key",
				format!("{}:{}", Each.Ps, Each.Code),
			));
		}

		if Each.Ps
			!= (match Each.Protocol {
				super::OSC::Protocol::FinalTerm => 133,

				super::OSC::Protocol::VSCode => 633,

				super::OSC::Protocol::ITerm => 1337,

				super::OSC::Protocol::SetCWD => 7,

				super::OSC::Protocol::SetWindowsFriendlyCWD => 9,
			}) {
			return Err(Error::Invalid("OSC.Ps", Each.Symbol.to_string()));
		}

		if Each.LandCode.is_empty()
			&& Each.Protocol != super::OSC::Protocol::SetCWD
		{
			return Err(Error::Empty("OSC.LandCode", Each.Symbol.to_string()));
		}

		if Each.Handled && Each.Protocol != super::OSC::Protocol::VSCode {
			return Err(Error::Invalid("OSC.Handled", Each.Symbol.to_string()));
		}

		if Each.Format.trim().is_empty() || Each.Upstream.trim().is_empty() {
			return Err(Error::Empty("OSC.Format", Each.Symbol.to_string()));
		}
	}

	let mut PTYIDs: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut PTYSymbols: BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in super::Table::PTY::Rows::Const {
		if Each.ID.is_empty() {
			return Err(Error::Empty("PTY.ID", Each.Symbol.to_string()));
		}

		if !PTYIDs.insert(Each.ID) {
			return Err(Error::Duplicate("PTY.ID", Each.ID.to_string()));
		}

		if !PTYSymbols.insert(Each.Symbol) {
			return Err(Error::Duplicate(
				"PTY.Symbol",
				Each.Symbol.to_string(),
			));
		}

		if Each.Owner.trim().is_empty() || Each.Upstream.trim().is_empty() {
			return Err(Error::Empty("PTY.Owner", Each.ID.to_string()));
		}
	}

	let mut PersistenceIDs: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut PersistenceSymbols: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut PersistenceKeys: BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in super::Table::Persistence::Rows::Const {
		if Each.ID.is_empty() {
			return Err(Error::Empty(
				"Persistence.ID",
				Each.Symbol.to_string(),
			));
		}

		if !PersistenceIDs.insert(Each.ID) {
			return Err(Error::Duplicate(
				"Persistence.ID",
				Each.ID.to_string(),
			));
		}

		if !PersistenceSymbols.insert(Each.Symbol) {
			return Err(Error::Duplicate(
				"Persistence.Symbol",
				Each.Symbol.to_string(),
			));
		}

		if Each.Owner.trim().is_empty() || Each.Upstream.trim().is_empty() {
			return Err(Error::Empty("Persistence.Owner", Each.ID.to_string()));
		}

		if Each.Kind == super::Persistence::Kind::StorageKey {
			if !Each.Key.is_empty() {
				return Err(Error::Invalid(
					"Persistence.StorageKey",
					Each.ID.to_string(),
				));
			}

			continue;
		}

		if !Each.Key.starts_with("terminal.integrated.") {
			return Err(Error::Invalid(
				"Persistence.Key",
				Each.Key.to_string(),
			));
		}

		if Each.Kind == super::Persistence::Kind::PlatformSetting
			&& (Each.Key.ends_with(".windows")
				|| Each.Key.ends_with(".osx")
				|| Each.Key.ends_with(".linux"))
		{
			return Err(Error::Invalid(
				"Persistence.PlatformSetting",
				Each.Key.to_string(),
			));
		}

		if !PersistenceKeys.insert(Each.Key) {
			return Err(Error::Duplicate(
				"Persistence.Key",
				Each.Key.to_string(),
			));
		}
	}

	Ok(())
}

/// A terminal registry validation failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
	/// A required field is empty.
	Empty(&'static str, String),

	/// A unique field is duplicated.
	Duplicate(&'static str, String),

	/// A referenced row does not exist.
	Unknown(&'static str, String),

	/// A field violates its row contract.
	Invalid(&'static str, String),

	/// A required row is missing.
	Missing(String),
}

impl std::fmt::Display for Error {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Error::Empty(Field, Value) => {
				write!(Formatter, "{Field} is empty for `{Value}`")
			},

			Error::Duplicate(Field, Value) => {
				write!(Formatter, "{Field} duplicates `{Value}`")
			},

			Error::Unknown(Field, Value) => {
				write!(Formatter, "{Field} references unknown `{Value}`")
			},

			Error::Invalid(Field, Value) => {
				write!(Formatter, "{Field} is invalid for `{Value}`")
			},

			Error::Missing(Value) => {
				write!(Formatter, "missing required row `{Value}`")
			},
		}
	}
}

use bbtree::unsync::BBTreeSet;
