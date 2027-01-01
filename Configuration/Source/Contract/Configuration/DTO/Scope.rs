//! # Configuration::DTO::Scope: the scope a value is read from
//!
//! ## Contract
//!
//! - `DTOScopeEnum` declares the six configuration scopes Common carries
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

pub mod Mapping {
	//! # Configuration::DTO::Scope::Mapping: one missing member shifts every value
	//!
	//! ## Contract
	//!
	//! - `ToInternal(Value) -> u8` maps each Common scope to its VS Code
	//!   internal `ConfigurationScope` discriminant.
	//! - `FromInternal(Value) -> Option<Enum>` maps an internal discriminant
	//!   back, and returns `None` for one with no Common member.
	//! - `Internal` declares VS Code's seven discriminants; Common's
	//!   `DTOScopeEnum` omits `ApplicationMachine` (`3`), so every member after
	//!   it is one lower here: `Window` is `3` in Common and `4` internally.
	//! - Refuses a cast: every conversion goes through one of the two functions
	//!   (mechanism: `match`).
	//! - Refuses an invented member: `ApplicationMachine` has no Common
	//!   counterpart and returns `None` (mechanism: `match`).
	//!
	//! ## Limits
	//!
	//! - Does not validate a raw discriminant beyond the arms it names; an
	//!   unlisted value is `None`.

	/// VS Code's internal `ConfigurationScope` discriminants.
	pub mod Internal {
		/// `ConfigurationScope.APPLICATION`.
		pub const Application: u8 = 1;

		/// `ConfigurationScope.MACHINE`.
		pub const Machine: u8 = 2;

		/// `ConfigurationScope.APPLICATION_MACHINE`.
		pub const ApplicationMachine: u8 = 3;

		/// `ConfigurationScope.WINDOW`.
		pub const Window: u8 = 4;

		/// `ConfigurationScope.RESOURCE`.
		pub const Resource: u8 = 5;

		/// `ConfigurationScope.LANGUAGE_OVERRIDABLE`.
		pub const LanguageOverridable: u8 = 6;

		/// `ConfigurationScope.MACHINE_OVERRIDABLE`.
		pub const MachineOverridable: u8 = 7;
	}

	/// The internal scope for a Common scope.
	pub fn ToInternal(Value: DTOScopeEnum) -> u8 {
		match Value {
			DTOScopeEnum::Application => Internal::Application,

			DTOScopeEnum::Machine => Internal::Machine,

			DTOScopeEnum::Window => Internal::Window,

			DTOScopeEnum::Resource => Internal::Resource,

			DTOScopeEnum::LanguageDefined => Internal::LanguageOverridable,

			DTOScopeEnum::MachineOverridable => Internal::MachineOverridable,
		}
	}

	/// The Common scope for an internal value, when one exists.
	pub fn FromInternal(Value: u8) -> Option<DTOScopeEnum> {
		match Value {
			Internal::Application => Some(DTOScopeEnum::Application),

			Internal::Machine => Some(DTOScopeEnum::Machine),

			Internal::Window => Some(DTOScopeEnum::Window),

			Internal::Resource => Some(DTOScopeEnum::Resource),

			Internal::LanguageOverridable => {
				Some(DTOScopeEnum::LanguageDefined)
			},

			Internal::MachineOverridable => {
				Some(DTOScopeEnum::MachineOverridable)
			},

			// `ApplicationMachine` is an internal-only member.
			_ => None,
		}
	}

	#[cfg(test)]
	/// Proves every Common scope maps to its internal number and back, and
	/// that raw `3` is refused.
	mod Test {
		/// Every Common scope shifts by one after `Machine`, because the
		/// internal enum inserts `ApplicationMachine` at `3`.
		#[test]
		fn EveryScopeAfterMachineShifts() {
			assert_eq!(ToInternal(DTOScopeEnum::Application), 1);

			assert_eq!(ToInternal(DTOScopeEnum::Machine), 2);

			assert_eq!(ToInternal(DTOScopeEnum::Window), 4);

			assert_eq!(ToInternal(DTOScopeEnum::Resource), 5);

			assert_eq!(ToInternal(DTOScopeEnum::LanguageDefined), 6);

			assert_eq!(ToInternal(DTOScopeEnum::MachineOverridable), 7);
		}

		/// A raw `3` is `ApplicationMachine` internally and has no Common
		/// member; treating it as `Window` would resolve against the wrong
		/// scope.
		#[test]
		fn ApplicationMachineIsRefused() {
			assert_eq!(FromInternal(Internal::ApplicationMachine), None);

			assert_eq!(FromInternal(3), None);

			assert_ne!(FromInternal(3), Some(DTOScopeEnum::Window));
		}

		/// Every shared member survives `ToInternal` then `FromInternal`.
		#[test]
		fn RoundTripForSharedMembers() {
			for Value in [
				DTOScopeEnum::Application,
				DTOScopeEnum::Machine,
				DTOScopeEnum::Window,
				DTOScopeEnum::Resource,
				DTOScopeEnum::LanguageDefined,
				DTOScopeEnum::MachineOverridable,
			] {
				assert_eq!(FromInternal(ToInternal(Value)), Some(Value));
			}
		}

		use super::{FromInternal, Internal, ToInternal};
		use crate::Configuration::DTO::Scope::DTOScopeEnum;
	}

	use super::DTOScopeEnum;
}

/// An enum that describes the scope of a configuration value, as typically
/// defined in an extension's `package.json` manifest.
///
/// This determines where the setting can be configured by a user (e.g., in User
/// settings, Workspace settings, or both). The discriminants are one lower than
/// VS Code's internal `ConfigurationScope` from `Window` on, because Common
/// does not declare `APPLICATION_MACHINE`; `Mapping` owns the translation.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DTOScopeEnum {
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

use serde::{Deserialize, Serialize};
