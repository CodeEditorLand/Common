//! # Transport::Context: one selection's inputs
//!
//! ## Contract
//!
//! - `New(EnvironmentInfo, RequirementInfo, ConstraintsInfo)` builds a context
//!   whose `AvailableTransports` comes from
//!   `Type::Default::TypeDefault::ListAvailable`; `Detect()` detects the
//!   current environment and uses default requirements and constraints.
//! - `Environment`, `Requirement` and `Constraints` return the stored inputs;
//!   `TransportAvailable` checks the available set; `IsAllowed` refuses
//!   forbidden transports and, when `AllowedTransports` is non-empty, any
//!   transport not listed.
//! - `WithAvailableTransports(Transports)` replaces the available set.
//!
//! ## Limits
//!
//! - Does not select a transport or match requirements against capabilities;
//!   the selector owns that.
//! - `IsAllowed` reads `Constraints` only, not the allowed/forbidden lists in
//!   `Transport::Config`.

/// Context information for transport selection.
#[derive(Debug, Clone)]
pub struct MessageContextRow {
	/// The detected or supplied host environment.
	EnvironmentInfo: Info::EnvironmentInfo,

	/// What the selection requires.
	RequirementInfo: EnvironmentRequirement::EnvironmentRequirement,

	/// What the selection is constrained by.
	ConstraintsInfo: EnvironmentConstraints::EnvironmentConstraints,

	/// Transport kinds available in this environment.
	AvailableTransports: BBTreeSet<Type::TransportMessageEnum>,
}

mod Constraints;

mod Detect;

mod Environment;

mod IsAllowed;

mod New;

mod Requirement;

mod TransportAvailable;

mod WithAvailableTransports;

use bbtree::unsync::BBTreeSet;

use crate::Transport::{
	Environment::{
		Constraints as EnvironmentConstraints,
		Info,
		Requirement as EnvironmentRequirement,
	},
	Type,
};
