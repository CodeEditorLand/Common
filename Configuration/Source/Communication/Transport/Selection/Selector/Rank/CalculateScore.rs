//! # Transport::Selector::Rank::CalculateScore: calculates a suitability score for a transport given the context

impl super::super::SelectionSelectorRow {

	/// Calculates a suitability score for a transport given the context.
	pub(super) fn CalculateScore(
		&self,

		TransportKind:Type::TransportMessageEnum,

		Context:&Context::MessageContextRow,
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
			(true, Type::TransportMessageEnum::WASM) => Score += 50.0,

			(false, Type::TransportMessageEnum::IPC) => Score += 40.0,

			_ => {},
		}

		let Requirement = Context.Requirement();

		// Streaming and cross-network requirements are admission rules, not
		// score terms: a candidate that cannot meet one never reaches this
		// function. Only preferences are ranked here.

		Score += match Requirement.Performance {
			PerformanceLevel::EnvironmentPerformanceLevel::Critical => {
				match TransportKind {
					Type::TransportMessageEnum::IPC => 40.0,

					Type::TransportMessageEnum::gRPC => 20.0,

					Type::TransportMessageEnum::WASM => 0.0,

					Type::TransportMessageEnum::Unknown => 0.0,
				}
			},

			PerformanceLevel::EnvironmentPerformanceLevel::High => {
				match TransportKind {
					Type::TransportMessageEnum::IPC => 30.0,

					Type::TransportMessageEnum::gRPC => 20.0,

					Type::TransportMessageEnum::WASM => 10.0,

					Type::TransportMessageEnum::Unknown => 0.0,
				}
			},

			PerformanceLevel::EnvironmentPerformanceLevel::Medium => 10.0,

			PerformanceLevel::EnvironmentPerformanceLevel::Low => 0.0,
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

use crate::Transport::{Context, Environment::PerformanceLevel, Type};
