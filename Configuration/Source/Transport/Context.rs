//! # Transport::Context: one selection's inputs
//!
//! ## Contract
//!
//! - `New(EnvironmentInfo, RequirementInfo, ConstraintsInfo)` builds a context
//!   whose `AvailableTransports` comes from
//!   `Type::Default::Struct::ListAvailable`; `Detect()` detects the current
//!   environment and uses default requirements and constraints.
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

use std::collections::HashSet;

use super::{
	Environment::{Constraints, Info, Requirement},
	Type,
};

/// Context information for transport selection.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The detected or supplied host environment.
	EnvironmentInfo:Info::Struct,

	/// What the selection requires.
	RequirementInfo:Requirement::Struct,

	/// What the selection is constrained by.
	ConstraintsInfo:Constraints::Struct,

	/// Transport kinds available in this environment.
	AvailableTransports:HashSet<Type::Enum>,
}

impl Struct {

	/// Creates a new transport selection context.
	pub fn New(
		EnvironmentInfo:Info::Struct,

		RequirementInfo:Requirement::Struct,

		ConstraintsInfo:Constraints::Struct,
	) -> Self {
		let AvailableTransports =
			Type::Default::Struct::ListAvailable().into_iter().collect();

		Self {
			AvailableTransports,

			ConstraintsInfo,

			EnvironmentInfo,

			RequirementInfo,
		}
	}

	/// Detects the current environment and creates a context with default
	/// requirements.
	pub fn Detect() -> Self {
		let EnvironmentInfo = Type::Default::Struct::DetectEnvironment();

		let RequirementInfo = Requirement::Struct::default();

		let ConstraintsInfo = Constraints::Struct::default();

		Self::New(EnvironmentInfo, RequirementInfo, ConstraintsInfo)
	}

	/// Gets the environment information.
	pub fn Environment(&self) -> &Info::Struct { &self.EnvironmentInfo }

	/// Gets the transport requirements.
	pub fn Requirement(&self) -> &Requirement::Struct { &self.RequirementInfo }

	/// Gets the transport constraints.
	pub fn Constraints(&self) -> &Constraints::Struct { &self.ConstraintsInfo }

	/// Checks if a transport type is available in this environment.
	pub fn TransportAvailable(&self, TransportKind:Type::Enum) -> bool {
		self.AvailableTransports.contains(&TransportKind)
	}

	/// Checks if a transport type is allowed by constraints.
	pub fn IsAllowed(&self, TransportKind:Type::Enum) -> bool {
		if self.ConstraintsInfo.ForbiddenTransports.contains(&TransportKind) {
			return false;
		}

		if self.ConstraintsInfo.AllowedTransports.is_empty() {
			true
		} else {
			self.ConstraintsInfo.AllowedTransports.contains(&TransportKind)
		}
	}

	/// Sets custom available transports (for testing or override).
	pub fn WithAvailableTransports(
		mut self,

		Transports:Vec<Type::Enum>,
	) -> Self {
		self.AvailableTransports = Transports.into_iter().collect();

		self
	}
}
