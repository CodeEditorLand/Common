//! # Transport::Selector: how a transport is chosen
//!
//! ## What this is
//!
//! The transport selection strategy: an environment detector, a priority order
//! for the fallback chain, hard eligibility in `Admission`, and scoring over
//! requirements, constraints and capabilities.
//!
//! ## What it refuses
//!
//! - An ineligible transport: `Admission` rejects transports that cannot carry
//!   the request; when no candidate qualifies the selector returns its own
//!   `Error::Struct`.

use std::{collections::HashSet, sync::Arc, time::Duration};

use super::{
	Config,
	Context,
	Environment::{
		BrowserCapabilities,
		Constraints,
		Info,
		PerformanceLevel,
		Platform,
		ReliabilityLevel,
		Requirements,
	},
	Error,
	Strategy::{Metrics, Trait as StrategyTrait},
	Type,
};

/// Hard eligibility: whether a transport can carry the request at all.
pub mod Admission;

/// Selection strategy for automatic transport selection.
pub struct Struct {
	/// Environment detector for auto-selection
	EnvironmentDetector:Box<dyn Type::Detector::Trait + Send + Sync>,

	/// Priority order for fallback chain
	pub PriorityOrder:Vec<Type::Enum>,
}

impl Struct {
	/// Creates a new `TransportSelector` with default settings.
	pub fn New() -> Self {
		Self {
			EnvironmentDetector:Box::new(Type::Default::Struct),

			PriorityOrder:Self::DefaultPriorityOrder(),
		}
	}

	/// Creates a new `TransportSelector` with custom environment detector.
	pub fn WithDetector(
		Detector:Box<dyn Type::Detector::Trait + Send + Sync>,
	) -> Self {
		Self {
			EnvironmentDetector:Detector,

			PriorityOrder:Self::DefaultPriorityOrder(),
		}
	}

	/// Gets the default priority order based on environment.
	fn DefaultPriorityOrder() -> Vec<Type::Enum> {
		let mut Order = Vec::new();

		#[cfg(target_arch = "wasm32")]
		{
			Order.push(Type::Enum::WASM);

			Order.push(Type::Enum::gRPC);
		}

		#[cfg(not(target_arch = "wasm32"))]
		{
			Order.push(Type::Enum::IPC);

			Order.push(Type::Enum::gRPC);
		}

		Order
	}

	/// Selects the best transport based on context and capabilities.
	///
	/// Admission runs first: a transport that cannot meet a required feature is
	/// excluded before any score is computed, so a required capability can
	/// never be outvoted by a preference.
	pub fn SelectBest(
		&self,

		Context:&Context::Struct,
	) -> Result<String, Error::Struct> {
		let mut Candidates = Vec::new();

		for TransportKind in self.PriorityOrder.iter() {
			match Admission::Fn(*TransportKind, Context) {
				Admission::Enum::Refused(_) => continue,

				Admission::Enum::Eligible => {},
			}

			let Score = self.CalculateScore(*TransportKind, Context);

			Candidates.push((*TransportKind, Score));
		}

		Candidates.sort_by(|Left, Right| Right.1.total_cmp(&Left.1));

		Candidates
			.first()
			.map(|(TransportKind, _)| TransportKind.AsString().to_string())
			.ok_or_else(|| {
				Error::Struct::NotFound(
					"No suitable transport available for current context",
				)
			})
	}

	/// Calculates a suitability score for a transport given the context.
	fn CalculateScore(
		&self,

		TransportKind:Type::Enum,

		Context:&Context::Struct,
	) -> f64 {
		let mut Score = 0.0;

		match self.PriorityOrder.iter().position(|Kind| *Kind == TransportKind)
		{
			Some(Position) => {
				Score += (self.PriorityOrder.len() - Position) as f64 * 10.0;
			},

			None => {},
		}

		let Environment = Context.Environment();

		match (Environment.IsWeb, TransportKind) {
			(true, Type::Enum::WASM) => Score += 50.0,

			(false, Type::Enum::IPC) => Score += 40.0,

			_ => {},
		}

		let Requirements = Context.Requirements();

		// Streaming and cross-network requirements are admission rules, not
		// score terms: a candidate that cannot meet one never reaches this
		// function. Only preferences are ranked here.

		Score += match Requirements.Performance {
			PerformanceLevel::Enum::Critical => {
				match TransportKind {
					Type::Enum::IPC => 40.0,

					Type::Enum::gRPC => 20.0,

					Type::Enum::WASM => 0.0,

					Type::Enum::Unknown => 0.0,
				}
			},

			PerformanceLevel::Enum::High => {
				match TransportKind {
					Type::Enum::IPC => 30.0,

					Type::Enum::gRPC => 20.0,

					Type::Enum::WASM => 10.0,

					Type::Enum::Unknown => 0.0,
				}
			},

			PerformanceLevel::Enum::Medium => 10.0,

			PerformanceLevel::Enum::Low => 0.0,
		};

		match Requirements.MaximumLatencyMilliseconds {
			Some(MaximumLatency) => {
				let EstimatedLatency =
					self.EstimateLatencyMilliseconds(TransportKind);

				match EstimatedLatency <= MaximumLatency {
					true => Score += 20.0,

					false => Score -= 30.0,
				}
			},

			None => {},
		}

		Score
	}

	/// Estimates typical latency for a transport type in milliseconds.
	fn EstimateLatencyMilliseconds(&self, TransportKind:Type::Enum) -> u64 {
		match TransportKind {
			Type::Enum::IPC => 1,

			Type::Enum::gRPC => 5,

			Type::Enum::WASM => 20,

			Type::Enum::Unknown => u64::MAX,
		}
	}
}

impl Default for Struct {
	fn default() -> Self { Self::New() }
}

#[cfg(test)]
mod Test {

	use super::Struct;
	use crate::Transport::{
		Context,
		Environment::{Constraints, Info, Platform, Requirements},
		Type,
	};

	fn Native(Requirements:Requirements::Struct) -> Context::Struct {
		Context::Struct::New(
			Info::Struct::New(Platform::Enum::MacOS, false, true, None),
			Requirements,
			Constraints::Struct::default(),
		)
		.WithAvailableTransports(vec![Type::Enum::IPC, Type::Enum::gRPC])
	}

	/// The witness from the work order: with streaming required, IPC used to
	/// win on score (80 against 60). Admission now excludes it first, so the
	/// only eligible candidate is gRPC.
	#[test]
	fn StreamingRequirementSelectsgRPC() {
		let mut Requirements = Requirements::Struct::default();

		Requirements.StreamingRequired = true;

		let Selected = Struct::New()
			.SelectBest(&Native(Requirements))
			.expect("a candidate should be eligible");

		assert_eq!(Selected, "gRPC");
	}

	/// Without a required feature, the native priority order still prefers IPC.
	#[test]
	fn DefaultSelectionPrefersIPCOnNative() {
		let Selected = Struct::New()
			.SelectBest(&Native(Requirements::Struct::default()))
			.expect("a candidate should be eligible");

		assert_eq!(Selected, "IPC");
	}

	/// Every candidate refused is an error, not a silent default.
	#[test]
	fn NoEligibleCandidateIsAnError() {
		let mut Constraints = Constraints::Struct::default();

		Constraints
			.ForbiddenTransports
			.extend([Type::Enum::IPC, Type::Enum::gRPC]);

		let Context = Context::Struct::New(
			Info::Struct::New(Platform::Enum::MacOS, false, true, None),
			Requirements::Struct::default(),
			Constraints,
		)
		.WithAvailableTransports(vec![Type::Enum::IPC, Type::Enum::gRPC]);

		assert!(Struct::New().SelectBest(&Context).is_err());
	}
}
