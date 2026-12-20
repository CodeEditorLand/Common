//! # Transport::Selector: how a transport is chosen
//!
//! ## Contract
//!
//! - `Struct::New() -> Self` and `WithDetector(Detector) -> Self`: build a
//!   selector with the default detector and a priority order of `WASM`, `gRPC`
//!   on `wasm32` or `IPC`, `gRPC` elsewhere.
//! - `SelectBest(Context) -> Result<String, Error::Struct>`: admits each
//!   candidate through `Admission::Fn`, scores the eligible ones and returns
//!   the highest-scoring transport kind's name; refuses with `NotFound` when no
//!   candidate is eligible (mechanism: `Result`).
//! - `MUST` run `Admission::Fn` before scoring: a required feature is never
//!   outvoted by a preference.
//!
//! ## Limits
//!
//! - The score is a heuristic: priority position, environment and performance
//!   preference only; equal scores keep priority-order order.
//! - A latency bound is a preference, not admission; deadline enforcement
//!   belongs to the transport.
//! - Nothing at this level: `Admission` owns eligibility rules and `Struct`
//!   owns ranking.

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
		Requirement,
	},
	Error,
	Strategy::{Metrics, Trait as StrategyTrait},
	Type,
};

pub mod Admission {
	//! # Transport::Selector::Admission: hard eligibility before ranking
	//!
	//! ## Contract
	//!
	//! - `Fn(TransportKind, Context) -> Enum`: returns `Eligible` or
	//!   `Refused(&'static str)` with the reason.
	//! - Refuses `Type::Enum::Unknown`, an unavailable transport, a transport
	//!   forbidden by policy, `IPC` when `StreamingRequired` is set, `WASM`
	//!   when `CrossProcess` is set, and `IPC` when `CrossNetwork` is set
	//!   (mechanism: `match`/early returns).
	//! - `MUST NOT` refuse on `MaximumLatencyMilliseconds`: a latency bound is
	//!   a preference, not admission (mechanism: no branch checks it).
	//!
	//! ## Limits
	//!
	//! - Checks only static environment/requirement flags, not live
	//!   connectivity or measured latency.
	//! - The refusal reason is a fixed `&'static str`; callers report it as-is.
	//!
	//! Because: a requirement is not a preference and cannot be traded against
	//! a score.

	use super::super::{Context, Type};

	/// The admission verdict for one candidate transport.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Enum {
		/// The transport can carry this request.
		Eligible,

		/// The transport cannot carry this request, for the stated reason.
		Refused(&'static str),
	}

	/// Decide whether one transport may carry the request described by
	/// `Context`.
	pub fn Fn(TransportKind:Type::Enum, Context:&Context::Struct) -> Enum {
		if TransportKind == Type::Enum::Unknown {
			return Enum::Refused("unknown transport kind");
		}

		if !Context.TransportAvailable(TransportKind) {
			return Enum::Refused(
				"transport is not available in this environment",
			);
		}

		if !Context.IsAllowed(TransportKind) {
			return Enum::Refused("transport is forbidden by policy");
		}

		let Requirement = Context.Requirement();

		if Requirement.StreamingRequired && TransportKind == Type::Enum::IPC {
			return Enum::Refused(
				"bidirectional streaming is required and IPC is \
				 request/response only",
			);
		}

		if Requirement.CrossProcess && TransportKind == Type::Enum::WASM {
			return Enum::Refused(
				"cross-process is required and WASM runs in the webview realm",
			);
		}

		if Requirement.CrossNetwork && TransportKind == Type::Enum::IPC {
			return Enum::Refused(
				"cross-network is required and IPC is local to the host",
			);
		}

		Enum::Eligible
	}

	#[cfg(test)]
	mod Test {
		//! # Transport::Selector::Admission::Test: eligibility rules
		//!
		//! ## Contract
		//!
		//! - Proves unknown, unavailable, forbidden, streaming, cross-network
		//!   and cross-process refusals, and that a latency bound does not
		//!   refuse.
		//!
		//! ## Limits
		//!
		//! - Test-only; it uses synthetic contexts.

		use super::{Enum, Fn};

		use crate::Transport::{
			Context,
			Environment::{Constraints, Info, Platform, Requirement},
			Type,
		};

		/// One native context with the given requirements and available kinds.
		fn Native(
			Requirement:Requirement::Struct,

			Constraints:Constraints::Struct,

			Available:Vec<Type::Enum>,
		) -> Context::Struct {
			Context::Struct::New(
				Info::Struct::New(Platform::Enum::MacOS, false, true, None),

				Requirement,

				Constraints,
			)
			.WithAvailableTransports(Available)
		}

		/// An unknown transport kind is refused.
		#[test]
		fn UnknownIsRefused() {
			let Context = Native(
				Requirement::Struct::default(),

				Constraints::Struct::default(),

				vec![Type::Enum::IPC],
			);

			assert!(matches!(
				Fn(Type::Enum::Unknown, &Context),

				Enum::Refused(_)
			));
		}

		/// A transport absent from the context's available set is refused.
		#[test]
		fn UnavailableIsRefused() {
			let Context = Native(
				Requirement::Struct::default(),

				Constraints::Struct::default(),

				vec![Type::Enum::gRPC],
			);

			assert!(matches!(Fn(Type::Enum::IPC, &Context), Enum::Refused(_)));

			assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
		}

		/// A transport forbidden by policy is refused.
		#[test]
		fn ForbiddenIsRefused() {
			let mut Constraints = Constraints::Struct::default();

			Constraints.ForbiddenTransports.push(Type::Enum::IPC);

			let Context = Native(
				Requirement::Struct::default(),

				Constraints,

				vec![Type::Enum::IPC, Type::Enum::gRPC],
			);

			assert!(matches!(Fn(Type::Enum::IPC, &Context), Enum::Refused(_)));
		}

		/// The witness case: a required feature cannot be traded against a
		/// score.
		#[test]
		fn StreamingExcludesRequestResponseTransports() {
			let mut Requirement = Requirement::Struct::default();

			Requirement.StreamingRequired = true;

			let Context = Native(
				Requirement,

				Constraints::Struct::default(),

				vec![Type::Enum::IPC, Type::Enum::gRPC],
			);

			assert!(matches!(Fn(Type::Enum::IPC, &Context), Enum::Refused(_)));

			assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
		}

		/// Cross-network requirement excludes local-only IPC.
		#[test]
		fn CrossNetworkExcludesIPC() {
			let mut Requirement = Requirement::Struct::default();

			Requirement.CrossNetwork = true;

			let Context = Native(
				Requirement,

				Constraints::Struct::default(),

				vec![Type::Enum::IPC, Type::Enum::gRPC],
			);

			assert!(matches!(Fn(Type::Enum::IPC, &Context), Enum::Refused(_)));

			assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
		}

		/// Cross-process requirement excludes in-realm WASM.
		#[test]
		fn CrossProcessExcludesWASM() {
			let mut Requirement = Requirement::Struct::default();

			Requirement.CrossProcess = true;

			let Context = Context::Struct::New(
				Info::Struct::New(Platform::Enum::Browser, true, false, None),

				Requirement,

				Constraints::Struct::default(),
			)
			.WithAvailableTransports(vec![Type::Enum::WASM, Type::Enum::gRPC]);

			assert!(matches!(Fn(Type::Enum::WASM, &Context), Enum::Refused(_)));

			assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
		}

		/// A latency bound is a preference, not an admission rule: a static
		/// estimate cannot prove a deadline.
		#[test]
		fn LatencyPreferenceDoesNotRefuse() {
			let mut Requirement = Requirement::Struct::default();

			Requirement.MaximumLatencyMilliseconds = Some(1);

			let Context = Native(
				Requirement,

				Constraints::Struct::default(),

				vec![Type::Enum::IPC, Type::Enum::gRPC],
			);

			assert_eq!(Fn(Type::Enum::IPC, &Context), Enum::Eligible);

			assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
		}
	}
}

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
	///
	/// # Errors
	///
	/// Returns `Error::Struct::NotFound` when every candidate is refused.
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
	//! # Transport::Selector::Test: ranking and admission order
	//!
	//! ## Contract
	//!
	//! - Proves admission excludes IPC when streaming is required, native
	//!   default selection prefers IPC, and all-refused candidates are an
	//!   error.
	//!
	//! ## Limits
	//!
	//! - Test-only; scores are not pinned, only the selected kind.

	use super::Struct;

	use crate::Transport::{
		Context,
		Environment::{Constraints, Info, Platform, Requirement},
		Type,
	};

	/// A native context with IPC and gRPC available.
	fn Native(Requirement:Requirement::Struct) -> Context::Struct {
		Context::Struct::New(
			Info::Struct::New(Platform::Enum::MacOS, false, true, None),

			Requirement,

			Constraints::Struct::default(),
		)
		.WithAvailableTransports(vec![Type::Enum::IPC, Type::Enum::gRPC])
	}

	/// With streaming required, admission excludes IPC before scoring, so the
	/// only eligible candidate is gRPC.
	#[test]
	fn StreamingRequirementSelectsgRPC() {
		let mut Requirement = Requirement::Struct::default();

		Requirement.StreamingRequired = true;

		let Selected = Struct::New()
			.SelectBest(&Native(Requirement))
			.expect("a candidate should be eligible");

		assert_eq!(Selected, "gRPC");
	}

	/// Without a required feature, the native priority order still prefers IPC.
	#[test]
	fn DefaultSelectionPrefersIPCOnNative() {
		let Selected = Struct::New()
			.SelectBest(&Native(Requirement::Struct::default()))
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

			Requirement::Struct::default(),

			Constraints,
		)
		.WithAvailableTransports(vec![Type::Enum::IPC, Type::Enum::gRPC]);

		assert!(Struct::New().SelectBest(&Context).is_err());
	}
}
