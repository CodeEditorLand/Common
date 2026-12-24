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

/// A native context with IPC and gRPC available.
mod Support;

mod StreamingRequirementSelectsgRPC;
mod DefaultSelectionPrefersIPCOnNative;
mod NoEligibleCandidateIsAnError;
