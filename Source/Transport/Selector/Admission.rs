//! # Transport::Selector::Admission: hard eligibility before ranking
//!
//! ## What this is
//!
//! The first stage of transport selection: whether a mechanism *can* carry the
//! request at all. Ranking is the second stage and only sees admitted
//! candidates.
//!
//! ## Why it exists
//!
//! The previous selector folded every requirement into a weighted score, so a
//! transport that could not satisfy a required feature could still win on
//! points: with `StreamingRequired`, IPC scored `80` and gRPC `60`, and IPC was
//! selected even though it has no streaming channel. A requirement is not a
//! preference and cannot be traded against one.
//!
//! ## What it refuses
//!
//! - An unknown kind: it names no mechanism.
//! - A transport that is unavailable or forbidden by policy.
//! - A transport that cannot meet a required feature. The reason is returned so
//!   a caller can report why every candidate was excluded.
//!
//! A latency bound stays a preference here: a static estimate is not a
//! guarantee, so it must not refuse a candidate. Deadline enforcement belongs
//! to the transport, not to selection.
//!
//! Exports: `Enum`, `Fn`.

use super::super::{Context, Type};

/// The admission verdict for one candidate transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// The transport can carry this request.
	Eligible,

	/// The transport cannot carry this request, for the stated reason.
	Refused(&'static str),
}

/// Decide whether one transport may carry the request described by `Context`.
pub fn Fn(TransportKind:Type::Enum, Context:&Context::Struct) -> Enum {
	if TransportKind == Type::Enum::Unknown {
		return Enum::Refused("unknown transport kind");
	}

	if !Context.TransportAvailable(TransportKind) {
		return Enum::Refused("transport is not available in this environment");
	}

	if !Context.IsAllowed(TransportKind) {
		return Enum::Refused("transport is forbidden by policy");
	}

	let Requirements = Context.Requirements();

	if Requirements.StreamingRequired && TransportKind == Type::Enum::IPC {
		return Enum::Refused(
			"bidirectional streaming is required and IPC is request/response \
			 only",
		);
	}

	if Requirements.CrossProcess && TransportKind == Type::Enum::WASM {
		return Enum::Refused(
			"cross-process is required and WASM runs in the webview realm",
		);
	}

	if Requirements.CrossNetwork && TransportKind == Type::Enum::IPC {
		return Enum::Refused(
			"cross-network is required and IPC is local to the host",
		);
	}

	Enum::Eligible
}

#[cfg(test)]
mod Tests {

	use super::{Enum, Fn};
	use crate::Transport::{
		Context,
		Environment::{Constraints, Info, Platform, Requirements},
		Type,
	};

	/// One native context with the given requirements and available kinds.
	fn Native(
		Requirements:Requirements::Struct,

		Constraints:Constraints::Struct,

		Available:Vec<Type::Enum>,
	) -> Context::Struct {
		Context::Struct::New(
			Info::Struct::New(Platform::Enum::MacOS, false, true, None),
			Requirements,
			Constraints,
		)
		.WithAvailableTransports(Available)
	}

	#[test]
	fn UnknownIsRefused() {
		let Context = Native(
			Requirements::Struct::default(),
			Constraints::Struct::default(),
			vec![Type::Enum::IPC],
		);

		assert!(matches!(Fn(Type::Enum::Unknown, &Context), Enum::Refused(_)));
	}

	#[test]
	fn UnavailableIsRefused() {
		let Context = Native(
			Requirements::Struct::default(),
			Constraints::Struct::default(),
			vec![Type::Enum::gRPC],
		);

		assert!(matches!(Fn(Type::Enum::IPC, &Context), Enum::Refused(_)));

		assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
	}

	#[test]
	fn ForbiddenIsRefused() {
		let mut Constraints = Constraints::Struct::default();

		Constraints.ForbiddenTransports.push(Type::Enum::IPC);

		let Context = Native(
			Requirements::Struct::default(),
			Constraints,
			vec![Type::Enum::IPC, Type::Enum::gRPC],
		);

		assert!(matches!(Fn(Type::Enum::IPC, &Context), Enum::Refused(_)));
	}

	/// The witness case: a required feature cannot be traded against a score.
	#[test]
	fn StreamingExcludesRequestResponseTransports() {
		let mut Requirements = Requirements::Struct::default();

		Requirements.StreamingRequired = true;

		let Context = Native(
			Requirements,
			Constraints::Struct::default(),
			vec![Type::Enum::IPC, Type::Enum::gRPC],
		);

		assert!(matches!(Fn(Type::Enum::IPC, &Context), Enum::Refused(_)));

		assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
	}

	#[test]
	fn CrossNetworkExcludesIpc() {
		let mut Requirements = Requirements::Struct::default();

		Requirements.CrossNetwork = true;

		let Context = Native(
			Requirements,
			Constraints::Struct::default(),
			vec![Type::Enum::IPC, Type::Enum::gRPC],
		);

		assert!(matches!(Fn(Type::Enum::IPC, &Context), Enum::Refused(_)));

		assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
	}

	#[test]
	fn CrossProcessExcludesWasm() {
		let mut Requirements = Requirements::Struct::default();

		Requirements.CrossProcess = true;

		let Context = Context::Struct::New(
			Info::Struct::New(Platform::Enum::Browser, true, false, None),
			Requirements,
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
		let mut Requirements = Requirements::Struct::default();

		Requirements.MaximumLatencyMilliseconds = Some(1);

		let Context = Native(
			Requirements,
			Constraints::Struct::default(),
			vec![Type::Enum::IPC, Type::Enum::gRPC],
		);

		assert_eq!(Fn(Type::Enum::IPC, &Context), Enum::Eligible);

		assert_eq!(Fn(Type::Enum::gRPC, &Context), Enum::Eligible);
	}
}
