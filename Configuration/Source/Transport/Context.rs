//! # Transport::Context: one selection's inputs
//!
//! ## What this is
//!
//! The inputs to one transport selection: environment info, requirements,
//! constraints and the set of available transports (from
//! `Type::Default::ListAvailable`), with `New` and `Detect` constructors.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain context struct; the selector owns
//!   matching requirements and constraints against available transports.

use std::collections::HashSet;

use super::{
	Environment::{Constraints, Info, Requirements},
	Type,
};

/// Context information for transport selection.
#[derive(Debug, Clone)]
pub struct Struct {
	EnvironmentInfo:Info::Struct,

	RequirementsInfo:Requirements::Struct,

	ConstraintsInfo:Constraints::Struct,

	AvailableTransports:HashSet<Type::Enum>,
}

impl Struct {
	/// Creates a new transport selection context.
	pub fn New(
		EnvironmentInfo:Info::Struct,

		RequirementsInfo:Requirements::Struct,

		ConstraintsInfo:Constraints::Struct,
	) -> Self {
		let AvailableTransports =
			Type::Default::Struct::ListAvailable().into_iter().collect();

		Self {
			EnvironmentInfo,

			RequirementsInfo,

			ConstraintsInfo,

			AvailableTransports,
		}
	}

	/// Detects the current environment and creates a context with default
	/// requirements.
	pub fn Detect() -> Self {
		let EnvironmentInfo = Type::Default::Struct::DetectEnvironment();

		let RequirementsInfo = Requirements::Struct::default();

		let ConstraintsInfo = Constraints::Struct::default();

		Self::New(EnvironmentInfo, RequirementsInfo, ConstraintsInfo)
	}

	/// Gets the environment information.
	pub fn Environment(&self) -> &Info::Struct { &self.EnvironmentInfo }

	/// Gets the transport requirements.
	pub fn Requirements(&self) -> &Requirements::Struct {
		&self.RequirementsInfo
	}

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
