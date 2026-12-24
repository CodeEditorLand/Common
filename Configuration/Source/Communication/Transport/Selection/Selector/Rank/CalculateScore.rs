//! # Transport::Selector::Rank::CalculateScore: calculates a suitability score for a transport given the context

use crate::Transport::{
	Context,
	Environment::PerformanceLevel,
	Type,
};

impl super::super::Struct {
	/// Calculates a suitability score for a transport given the context.
	pub(super) fn CalculateScore(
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

		let Requirement = Context.Requirement();

		// Streaming and cross-network requirements are admission rules, not
		// score terms: a candidate that cannot meet one never reaches this
		// function. Only preferences are ranked here.

		Score += match Requirement.Performance {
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

		match Requirement.MaximumLatencyMilliseconds {
			Some(MaximumLatency) => {
				match self.EstimateLatencyMilliseconds(TransportKind)
					<= MaximumLatency
				{
					true => Score += 20.0,

					false => Score -= 30.0,
				}
			},

			None => {},
		}

		Score
	}
}
