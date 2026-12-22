//! # Configuration::DTO::Scope: the scope a value is read from
//!
//! ## Contract
//!
//! - `Enum` declares the six configuration scopes Common carries
//!   (`Application`=1 through `MachineOverridable`=6).
//! - `Mapping::ToInternal(Value) -> u8` and `Mapping::FromInternal(Value) ->
//!   Option<Enum>` translate between that numbering and VS Code's internal
//!   `ConfigurationScope`, which inserts `APPLICATION_MACHINE` at `3`.
//! - `MUST` translate through `Mapping` rather than a cast: Common omits
//!   `APPLICATION_MACHINE`, so `Window` is `3` here and `4` internally.
//! - Refuses an internal-only member: `FromInternal(3)` is `None`, not a
//!   neighbouring scope (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not serialize the discriminants as integers: the derived `serde`
//!   representation is the variant name.
//! - Does not resolve a value: `Configuration::Provider` owns precedence.

use serde::{Deserialize, Serialize};

pub mod Mapping {
	//! # Configuration::DTO::Scope::Mapping: one missing member shifts every value
	//!
	//! ## Contract
	//!
	//! - `ToInternal(Value) -> u8` maps each Common scope to its VS Code
	//!   internal `ConfigurationScope` discriminant.
	//! - `FromInternal(Value) -> Option<Enum>` maps an internal discriminant
	//!   back, and returns `None` for one with no Common member.
	//! - `Internal` declares VS Code's seven discriminants; Common's `Enum`
	//!   omits `ApplicationMachine` (`3`), so every member after it is one
	//!   lower here: `Window` is `3` in Common and `4` internally.
	//! - Refuses a cast: every conversion goes through one of the two functions
	//!   (mechanism: `match`).
	//! - Refuses an invented member: `ApplicationMachine` has no Common
	//!   counterpart and returns `None` (mechanism: `match`).
	//!
	//! ## Limits
	//!
	//! - Does not validate a raw discriminant beyond the arms it names; an
	//!   unlisted value is `None`.

	use super::Enum;

	/// VS Code's internal `ConfigurationScope` discriminants.
	pub mod Internal {
		/// `ConfigurationScope.APPLICATION`.
		pub const Application:u8 = 1;

		/// `ConfigurationScope.MACHINE`.
		pub const Machine:u8 = 2;

		/// `ConfigurationScope.APPLICATION_MACHINE`.
		pub const ApplicationMachine:u8 = 3;

		/// `ConfigurationScope.WINDOW`.
		pub const Window:u8 = 4;

		/// `ConfigurationScope.RESOURCE`.
		pub const Resource:u8 = 5;

		/// `ConfigurationScope.LANGUAGE_OVERRIDABLE`.
		pub const LanguageOverridable:u8 = 6;

		/// `ConfigurationScope.MACHINE_OVERRIDABLE`.
		pub const MachineOverridable:u8 = 7;
	}

	/// The internal scope for a Common scope.
	pub fn ToInternal(Value:Enum) -> u8 {
		match Value {
			Enum::Application => Internal::Application,

			Enum::Machine => Internal::Machine,

			Enum::Window => Internal::Window,

			Enum::Resource => Internal::Resource,

			Enum::LanguageDefined => Internal::LanguageOverridable,

			Enum::MachineOverridable => Internal::MachineOverridable,
		}
	}

	/// The Common scope for an internal value, when one exists.
	pub fn FromInternal(Value:u8) -> Option<Enum> {
		match Value {
			Internal::Application => Some(Enum::Application),

			Internal::Machine => Some(Enum::Machine),

			Internal::Window => Some(Enum::Window),

			Internal::Resource => Some(Enum::Resource),

			Internal::LanguageOverridable => Some(Enum::LanguageDefined),

			Internal::MachineOverridable => Some(Enum::MachineOverridable),

			// `ApplicationMachine` is an internal-only member.
			_ => None,
		}
	}

	#[cfg(test)]
	/// Proves every Common scope maps to its internal number and back, and
	/// that raw `3` is refused.
	mod Test {
		use super::{FromInternal, Internal, ToInternal};

		use crate::Configuration::DTO::Scope::Enum;

		/// Every Common scope shifts by one after `Machine`, because the
		/// internal enum inserts `ApplicationMachine` at `3`.
		#[test]
		fn EveryScopeAfterMachineShifts() {
			assert_eq!(ToInternal(Enum::Application), 1);

			assert_eq!(ToInternal(Enum::Machine), 2);

			assert_eq!(ToInternal(Enum::Window), 4);

			assert_eq!(ToInternal(Enum::Resource), 5);

			assert_eq!(ToInternal(Enum::LanguageDefined), 6);

			assert_eq!(ToInternal(Enum::MachineOverridable), 7);
		}

		/// A raw `3` is `ApplicationMachine` internally and has no Common
		/// member; treating it as `Window` would resolve against the wrong
		/// scope.
		#[test]
		fn ApplicationMachineIsRefused() {
			assert_eq!(FromInternal(Internal::ApplicationMachine), None);

			assert_eq!(FromInternal(3), None);

			assert_ne!(FromInternal(3), Some(Enum::Window));
		}

		/// Every shared member survives `ToInternal` then `FromInternal`.
		#[test]
		fn RoundTripForSharedMembers() {
			for Value in [
				Enum::Application,

				Enum::Machine,

				Enum::Window,

				Enum::Resource,

				Enum::LanguageDefined,

				Enum::MachineOverridable,
			] {
				assert_eq!(FromInternal(ToInternal(Value)), Some(Value));
			}
		}
	}
}

/// An enum that describes the scope of a configuration value, as typically
/// defined in an extension's `package.json` manifest.
///
/// This determines where the setting can be configured by a user (e.g., in User
/// settings, Workspace settings, or both). The discriminants are one lower than
/// VS Code's internal `ConfigurationScope` from `Window` on, because Common
/// does not declare `APPLICATION_MACHINE`; `Mapping` owns the translation.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {

	/// Application-specific configuration, which can only be configured in user
	/// settings.
	Application = 1,

	/// Machine-specific configuration, which can only be configured in user
	/// settings and is not synced.
	Machine = 2,

	/// Window-specific configuration, which can be configured in user or
	/// workspace settings.
	Window = 3,

	/// Resource-specific configuration, which can be configured in all settings
	/// levels (user, workspace, folder).
	Resource = 4,

	/// Language-specific configuration, which can be configured in all settings
	/// levels and can be overridden on a per-language basis.
	LanguageDefined = 5,

	/// Machine-specific configuration that can be overridden by workspace
	/// settings.
	MachineOverridable = 6,
}
