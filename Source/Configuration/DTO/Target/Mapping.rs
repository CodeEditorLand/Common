//! # Configuration::DTO::Target::Mapping: three contracts, three numberings
//!
//! ## What this is
//!
//! The checked translation between the target numbering Common declares and the
//! two upstream numberings that share the same name:
//!
//! - Common's own `Enum`, the value that crosses the IPC boundary.
//! - VS Code's internal `ConfigurationTarget` (`platform/configuration`).
//! - The public extension API `ConfigurationTarget` (`vscode.d.ts`).
//!
//! ## Why it exists
//!
//! The three disagree. `3` is `Workspace` in Common, `UserLocal` internally and
//! `WorkspaceFolder` in the public API. A numeric cast therefore selects a
//! different settings destination depending on which side reads it, and a
//! silent default would write to the wrong file. The translation is explicit
//! and partial: a meaning with no counterpart returns `None`, never a guess.
//!
//! ## What it refuses
//!
//! - A cast: every conversion goes through one of the functions below.
//! - A default: an unmapped value is `None`, not `User` or `Workspace`.
//! - A guessed `Global`: the public target depends on profile context, so
//!   `ToPublic` only maps the two targets whose meaning is unconditional.
//!
//! Exports: `ToInternal`, `FromInternal`, `ToPublic`.

use super::Enum;

/// VS Code's internal `ConfigurationTarget` discriminants.
pub mod Internal {
	/// `ConfigurationTarget.APPLICATION`.
	pub const Application:u8 = 1;

	/// `ConfigurationTarget.USER`.
	pub const User:u8 = 2;

	/// `ConfigurationTarget.USER_LOCAL`.
	pub const UserLocal:u8 = 3;

	/// `ConfigurationTarget.USER_REMOTE`.
	pub const UserRemote:u8 = 4;

	/// `ConfigurationTarget.WORKSPACE`.
	pub const Workspace:u8 = 5;

	/// `ConfigurationTarget.WORKSPACE_FOLDER`.
	pub const WorkspaceFolder:u8 = 6;

	/// `ConfigurationTarget.DEFAULT`.
	pub const Default:u8 = 7;

	/// `ConfigurationTarget.MEMORY`.
	pub const Memory:u8 = 8;
}

/// The public extension API `ConfigurationTarget` discriminants.
pub mod Public {
	/// `ConfigurationTarget.Global`.
	pub const Global:u8 = 1;

	/// `ConfigurationTarget.Workspace`.
	pub const Workspace:u8 = 2;

	/// `ConfigurationTarget.WorkspaceFolder`.
	pub const WorkspaceFolder:u8 = 3;
}

/// The internal target a Common target writes to, when one exists.
pub fn ToInternal(Value:Enum) -> Option<u8> {
	match Value {
		Enum::UserLocal => Some(Internal::UserLocal),

		Enum::User => Some(Internal::User),

		Enum::Workspace => Some(Internal::Workspace),

		Enum::WorkspaceFolder => Some(Internal::WorkspaceFolder),

		Enum::Default => Some(Internal::Default),

		Enum::Memory => Some(Internal::Memory),

		// A policy-enforced value is read-only and has no internal write
		// target; the caller must refuse rather than pick a settings file.
		Enum::Policy => None,
	}
}

/// The Common target for an internal value, when one exists.
pub fn FromInternal(Value:u8) -> Option<Enum> {
	match Value {
		// `Application` and `UserRemote` have no Common counterpart.
		Internal::User => Some(Enum::User),

		Internal::UserLocal => Some(Enum::UserLocal),

		Internal::Workspace => Some(Enum::Workspace),

		Internal::WorkspaceFolder => Some(Enum::WorkspaceFolder),

		Internal::Default => Some(Enum::Default),

		Internal::Memory => Some(Enum::Memory),

		_ => None,
	}
}

/// The public target a Common target maps to, when the mapping is
/// unconditional.
///
/// `Global` is deliberately absent: whether a user-scoped write means the
/// local, remote or profile-scoped store depends on context the caller has and
/// this function does not.
pub fn ToPublic(Value:Enum) -> Option<u8> {
	match Value {
		Enum::Workspace => Some(Public::Workspace),

		Enum::WorkspaceFolder => Some(Public::WorkspaceFolder),

		_ => None,
	}
}

#[cfg(test)]
mod Tests {

	use super::{FromInternal, Internal, Public, ToInternal, ToPublic};
	use crate::Configuration::DTO::Target::Enum;

	/// The whole table, including the two dangerous coincidences: `3` is
	/// `UserLocal` here but `Workspace` in Common's own numbering.
	#[test]
	fn CommonToInternalIsExplicit() {
		assert_eq!(ToInternal(Enum::UserLocal), Some(Internal::UserLocal));

		assert_eq!(ToInternal(Enum::User), Some(Internal::User));

		assert_eq!(ToInternal(Enum::Workspace), Some(Internal::Workspace));

		assert_eq!(
			ToInternal(Enum::WorkspaceFolder),
			Some(Internal::WorkspaceFolder)
		);

		assert_eq!(ToInternal(Enum::Default), Some(Internal::Default));

		assert_eq!(ToInternal(Enum::Memory), Some(Internal::Memory));

		assert_eq!(ToInternal(Enum::Policy), None);
	}

	/// A raw `3` read from the internal side is `UserLocal`, not `Workspace`.
	#[test]
	fn ThreeMeansUserLocalOnTheInternalSide() {
		assert_eq!(FromInternal(3), Some(Enum::UserLocal));

		assert_eq!(ToInternal(Enum::Workspace), Some(5));

		assert_ne!(FromInternal(3), Some(Enum::Workspace));
	}

	#[test]
	fn MissingCounterpartsAreRefused() {
		// Application and UserRemote exist internally only.
		assert_eq!(FromInternal(Internal::Application), None);

		assert_eq!(FromInternal(Internal::UserRemote), None);

		assert_eq!(FromInternal(0), None);

		assert_eq!(FromInternal(9), None);
	}

	/// Only the two unconditional targets map to the public API. `Global` is a
	/// context-dependent decision, so it is not inferred here.
	#[test]
	fn PublicMappingIsPartial() {
		assert_eq!(ToPublic(Enum::Workspace), Some(Public::Workspace));

		assert_eq!(
			ToPublic(Enum::WorkspaceFolder),
			Some(Public::WorkspaceFolder)
		);

		assert_eq!(ToPublic(Enum::User), None);

		assert_eq!(ToPublic(Enum::UserLocal), None);

		assert_eq!(ToPublic(Enum::Policy), None);
	}
}
