//! # Transport::Selector: how a transport is chosen
//!
//! Exports: `Struct`.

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
	pub fn SelectBest(
		&self,

		Context:&Context::Struct,
	) -> Result<String, Error::Struct> {
		let mut Candidates = Vec::new();

		for TransportKind in self.PriorityOrder.iter() {
			if !Context.TransportAvailable(*TransportKind) {
				continue;
			}

			if !Context.IsAllowed(*TransportKind) {
				continue;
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

		if Requirements.StreamingRequired {
			match TransportKind {
				Type::Enum::gRPC => Score += 30.0,

				Type::Enum::WASM => Score += 20.0,

				Type::Enum::IPC => Score -= 20.0,

				Type::Enum::Unknown => {},
			}
		}

		if Requirements.CrossNetwork {
			match TransportKind {
				Type::Enum::gRPC => Score += 50.0,

				Type::Enum::IPC => Score -= 50.0,

				Type::Enum::WASM => Score += 10.0,

				Type::Enum::Unknown => {},
			}
		}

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
