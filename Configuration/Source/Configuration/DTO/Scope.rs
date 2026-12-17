//! # Configuration::DTO::Scope: the scope a value is read from
//!
//! ## What this is
//!
//! The configuration scope enum (`Application`=1 through
//! `MachineOverridable`=6) matching VS Code's internal numbering, with the
//! `Mapping` child for the checked translation.
//!
//! ## What it refuses
//!
//! - Nothing at this level: serde rejects unknown discriminants; `Mapping` owns
//!   the checked translation.

use serde::{Deserialize, Serialize};

pub mod Mapping {

	//! # Configuration::DTO::Scope::Mapping: one missing member shifts every value
	//!
	//! ## What this is
	//!
	//! The checked translation between Common's configuration scope numbering
	//! and VS Code's internal `ConfigurationScope` numbering.
	//!
	//! ## Why it exists
	//!
	//! The internal enum has an `APPLICATION_MACHINE` member at `3` that Common
	//! does not declare. Every member after it is therefore one lower here:
	//! `Window` is `3` in Common and `4` internally, and so on. Reading one as
	//! the other silently changes which scope a value is resolved against.
	//!
	//! ## What it refuses
	//!
	//! - A cast: every conversion goes through one of the functions below.
	//! - An invented member: `ApplicationMachine` has no Common counterpart and
	//!   returns `None` rather than reusing a neighbour's number.
	//!
	//! Exports: `ToInternal`, `FromInternal`.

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
/// This determines where the setting can be configured by a user (e.g., in
/// User settings, Workspace settings, or both). The integer values are chosen
/// for direct compatibility with VS Code's internal API.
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
