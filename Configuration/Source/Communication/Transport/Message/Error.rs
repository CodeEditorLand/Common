//! # Transport::Error: the unified transport error
//!
//! ## Contract
//!
//! - `Struct::New(Code, Message) -> Self`: builds an error with no source,
//!   method, correlation id, transport kind, retry count or context.
//! - `WithTransportKind`/`WithMethod`/`WithCorrelationID`/
//!   `WithRetryAttempt`/`WithContext`/`WithSource`: chainable setters for the
//!   matching field.
//! - `IsRetryable() -> bool` and `RetryDelayMilliseconds() -> u64` delegate to
//!   `Strategy::Code::StrategyCodeEnum`; they do not inspect the message or
//!   source.
//! - `FullMessage() -> String`: renders the message plus every populated field;
//!   `Context` entries are ordered by key.
//! - `MUST NOT` assume `Clone` preserves `Source`: cloning drops the boxed
//!   cause (`Source` becomes `None`).
//! - `MUST NOT` assume equality compares `Source`: `PartialEq`/`Eq` compare
//!   every field except the boxed cause.
//!
//! ## Limits
//!
//! - `TransportKind` is empty after `New` and `"unknown"` in the convenience
//!   constructors; nothing ties it to the transport that failed.
//! - Nothing at this level: it is the error value itself; `Display`/`Error`
//!   expose it and transports return it from every fallible operation.

/// Unified transport error.
#[derive(Debug)]
pub struct MessageErrorRow {
	/// Error code indicating the type of failure.
	pub Code: Code::StrategyCodeEnum,

	/// Human-readable error message.
	pub Message: String,

	/// Optional underlying/boxed error.
	pub Source: Option<Box<dyn std::error::Error + Send + Sync>>,

	/// The transport type that generated this error.
	pub TransportKind: String,

	/// The method being invoked when the error occurred (if applicable).
	pub Method: Option<String>,

	/// The correlation/request ID for tracing.
	pub CorrelationID: Option<String>,

	/// Number of retry attempts before this failure.
	pub RetryAttempt: u32,

	/// Additional error context as key-value pairs.
	pub Context: BBTreeMap<String, String>,
}

/// Error construction: `New`, `Connection` and `Internal`.
pub mod Construct;

/// Convenience failure constructors.
pub mod Failure;

/// Error reads: `FullMessage`, `IsRetryable` and `RetryDelayMilliseconds`.
pub mod Read;

/// Trait implementations: `Clone`, `Display`, `Eq`, `Error` and `PartialEq`.
pub mod Impl;

/// Chainable setters.
pub mod With;

/// Error construction, context and rendering tests.
#[cfg(test)]
mod Test;

use std::fmt;

use bbtree::unsync::BBTreeMap;

use crate::Transport::Strategy::Code;
