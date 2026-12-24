//! # Transport::Manifest::Entry::Priority: priority lane name helpers and the serde adapter
//!
//! ## Contract
//!
//! - `Name::Fn(&Priority::Enum) -> &'static str`: the scheduling lane name.
//! - `FromName::Fn(&str) -> Option<Priority::Enum>`: parse a declared lane
//!   name.
//! - `Serde::serialize` / `Serde::deserialize`: the serde adapter for
//!   `IPC::Channel::Priority::Enum`, which carries no serde derive of its own
//!   and stays owned by `IPC::Channel`.

/// The scheduling lane name of a `Priority::Enum` value.
pub mod Name;

/// Parse a `Priority::Enum` from its declared lane name.
pub mod FromName;

/// Serde adapter for `IPC::Channel::Priority::Enum`.
pub mod Serde;
