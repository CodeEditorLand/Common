//! # Transport::Selector::Admission: hard eligibility before ranking
//!
//! ## Contract
//!
//! - `Decide::Fn(TransportKind, Context) -> Enum`: returns `Eligible` or
//!   `Refused(&'static str)` with the reason.
//! - Refuses `Type::TransportMessageEnum::Unknown`, an unavailable transport, a transport
//!   forbidden by policy, `IPC` when `StreamingRequired` is set, `WASM` when
//!   `CrossProcess` is set, and `IPC` when `CrossNetwork` is set (mechanism:
//!   `match`/early returns).
//! - `MUST NOT` refuse on `MaximumLatencyMilliseconds`: a latency bound is a
//!   preference, not admission (mechanism: no branch checks it).
//! - The flat `Admission::Fn` alias keeps direct callers working.
//!
//! ## Limits
//!
//! - Checks only static environment/requirement flags, not live connectivity or
//!   measured latency.
//! - The refusal reason is a fixed `&'static str`; callers report it as-is.
//!
//! Because: a requirement is not a preference and cannot be traded against
//! a score.

/// The admission verdict for one candidate transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectorAdmission {

	/// The transport can carry this request.
	Eligible,

	/// The transport cannot carry this request, for the stated reason.
	Refused(&'static str),
}

/// Decide whether one transport may carry the request described by `Context`.
mod Decide;

/// Eligibility rules tests.
#[cfg(test)]
mod Test;

pub use Decide::Fn;
