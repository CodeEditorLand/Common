//! # Transport::Selector::Admission::Test: eligibility rules
//!
//! ## Contract
//!
//! - Proves unknown, unavailable, forbidden, streaming, cross-network and
//!   cross-process refusals, and that a latency bound does not refuse.
//!
//! ## Limits
//!
//! - Test-only; it uses synthetic contexts.

/// One native context with the given requirements and available kinds.
mod Support;

mod UnknownIsRefused;

mod UnavailableIsRefused;

mod ForbiddenIsRefused;

mod StreamingExcludesRequestResponseTransports;

mod CrossNetworkExcludesIPC;

mod CrossProcessExcludesWASM;

mod LatencyPreferenceDoesNotRefuse;
