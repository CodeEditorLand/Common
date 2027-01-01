//! # Transport::Selector: how a transport is chosen
//!
//! ## Contract
//!
//! - `Struct::New() -> Self` and `WithDetector(Detector) -> Self`: build a
//!   selector with the default detector and a priority order of `WASM`, `gRPC`
//!   on `wasm32` or `IPC`, `gRPC` elsewhere.
//! - `SelectBest(Context) -> Result<String, Error::Struct>`: admits each
//!   candidate through `Admission::Decide::Fn`, scores the eligible ones and
//!   returns the highest-scoring transport kind's name; refuses with `NotFound`
//!   when no candidate is eligible (mechanism: `Result`).
//! - `MUST` run `Admission::Decide::Fn` before scoring: a required feature is
//!   never outvoted by a preference.
//!
//! ## Limits
//!
//! - The score is a heuristic: priority position, environment and performance
//!   preference only; equal scores keep priority-order order.
//! - A latency bound is a preference, not admission; deadline enforcement
//!   belongs to the transport.
//! - Nothing at this level: `Admission` owns eligibility rules and
//!   `SelectionSelectorRow` owns ranking.

/// Hard eligibility before ranking.
pub mod Admission;

/// Construction and default priority order.
pub mod Build;

/// Selection scoring and ranking.
pub mod Rank;

/// Selection strategy for automatic transport selection.
pub struct SelectionSelectorRow {
	/// Environment detector for auto-selection
	EnvironmentDetector: Box<dyn Type::Detector::TypeDetector + Send + Sync>,

	/// Priority order for fallback chain
	pub PriorityOrder: Vec<Type::TransportMessageEnum>,
}

/// Ranking and admission order tests.
#[cfg(test)]
mod Test;

use std::{sync::Arc, time::Duration};

use crate::Transport::{
	Config,
	Context,
	Environment::{
		BrowserCapabilities,
		Constraints,
		Info,
		PerformanceLevel,
		Platform,
		ReliabilityLevel,
		Requirement,
	},
	Error,
	Strategy::{ContractStrategy as StrategyTrait, Metrics},
	Type,
};
