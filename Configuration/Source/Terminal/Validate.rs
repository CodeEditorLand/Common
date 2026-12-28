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

	let mut ShellIDs:BTreeSet<&'static str> = BTreeSet::new();

	let mut ShellSymbols:BTreeSet<&'static str> = BTreeSet::new();

	let mut ShellAliases:BTreeSet<&'static str> = BTreeSet::new();

	let mut ShellKeys:BTreeSet<&'static str> = BTreeSet::new();

	for Each in super::Table::ShellRows {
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

	let mut ProfileNames:BTreeSet<&'static str> = BTreeSet::new();

	let mut ProfileSymbols:BTreeSet<&'static str> = BTreeSet::new();

	for Each in super::Table::ProfileRows {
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

		if super::Table::ShellOfID(Each.Shell).is_none() {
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

	let mut DefaultKeys:BTreeSet<(super::Platform::Enum, u8)> = BTreeSet::new();

	let mut Fallbacks:BTreeSet<super::Platform::Enum> = BTreeSet::new();

	let mut UnixShellSteps:usize = 0;

	for Each in super::Table::DefaultStepRows {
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

			&& super::Table::ProfileOfName(Each.Profile).is_none()

		{
			return Err(Error::Unknown(
				"DefaultStep.Profile",

				Each.Profile.to_string(),
			));
		}

		match Each.Kind {
			super::DefaultStep::Kind::Environment => {
				if Each.Profile.is_empty() {
					if Each.Platform != super::Platform::Enum::Unix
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
				let Some(Profile) = super::Table::ProfileOfName(Each.Profile)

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

	for Platform in
		[super::Platform::Enum::Windows, super::Platform::Enum::Unix]
	{
		if !Fallbacks.contains(&Platform) {
			return Err(Error::Missing(format!("{Platform:?} fallback")));
		}
	}

	let mut EnvironmentSymbols:BTreeSet<&'static str> = BTreeSet::new();

	for Each in super::Table::EnvironmentRows {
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

	let mut OscSymbols:BTreeSet<&'static str> = BTreeSet::new();

	let mut OscKeys:BTreeSet<(u16, &'static str)> = BTreeSet::new();

	for Each in super::Table::OscRows {
		if !OscSymbols.insert(Each.Symbol) {
			return Err(Error::Duplicate(
				"Osc.Symbol",

				Each.Symbol.to_string(),
			));
		}

		if !OscKeys.insert((Each.Ps, Each.Code)) {
			return Err(Error::Duplicate(
				"Osc.Key",

				format!("{}:{}", Each.Ps, Each.Code),
			));
		}

		let ExpectedPs = match Each.Protocol {
			super::Osc::Protocol::FinalTerm => 133,

			super::Osc::Protocol::VSCode => 633,

			super::Osc::Protocol::ITerm => 1337,

			super::Osc::Protocol::SetCwd => 7,

			super::Osc::Protocol::SetWindowsFriendlyCwd => 9,
		};

		if Each.Ps != ExpectedPs {
			return Err(Error::Invalid("Osc.Ps", Each.Symbol.to_string()));
		}

		if Each.LandCode.is_empty()

			&& Each.Protocol != super::Osc::Protocol::SetCwd
		{
			return Err(Error::Empty("Osc.LandCode", Each.Symbol.to_string()));
		}

		if Each.Handled && Each.Protocol != super::Osc::Protocol::VSCode {
			return Err(Error::Invalid("Osc.Handled", Each.Symbol.to_string()));
		}

		if Each.Format.trim().is_empty() || Each.Upstream.trim().is_empty() {
			return Err(Error::Empty("Osc.Format", Each.Symbol.to_string()));
		}
	}

	let mut PtyIDs:BTreeSet<&'static str> = BTreeSet::new();

	let mut PtySymbols:BTreeSet<&'static str> = BTreeSet::new();

	for Each in super::Table::PtyRows {
		if Each.ID.is_empty() {
			return Err(Error::Empty("Pty.ID", Each.Symbol.to_string()));
		}

		if !PtyIDs.insert(Each.ID) {
			return Err(Error::Duplicate("Pty.ID", Each.ID.to_string()));
		}

		if !PtySymbols.insert(Each.Symbol) {
			return Err(Error::Duplicate(
				"Pty.Symbol",

				Each.Symbol.to_string(),
			));
		}

		if Each.Owner.trim().is_empty() || Each.Upstream.trim().is_empty() {
			return Err(Error::Empty("Pty.Owner", Each.ID.to_string()));
		}
	}

	let mut PersistenceIDs:BTreeSet<&'static str> = BTreeSet::new();

	let mut PersistenceSymbols:BTreeSet<&'static str> = BTreeSet::new();

	let mut PersistenceKeys:BTreeSet<&'static str> = BTreeSet::new();

	for Each in super::Table::PersistenceRows {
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

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

use std::collections::BTreeSet;
