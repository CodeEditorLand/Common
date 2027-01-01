//! # Common::URI::Scheme::Error: URI-scheme registry refusals
//!
//! ## Contract
//!
//! - `SchemeErrorEnum`: table validation refusals (`EmptyField`, `InvalidScheme`,
//!   `DuplicateScheme`, `DuplicateSymbol`, `MissingFallback`,
//!   `DuplicateFallback`, `InvalidPattern`, `UnknownOrigin`,
//!   `ReservedNotExact`, `EmptyCapabilities`) and resolution refusals
//!   (`InvalidURI`, `AuthorityNotAllowed`, `AuthorityRequired`,
//!   `PathNotAllowed`).
//!
//! ## Limits
//!
//! - Carries the offending scheme or value for deterministic diagnostics.

/// Why a URI-scheme table or resolution was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemeErrorEnum {

	/// A required text field was empty.
	EmptyField(String),

	/// A scheme did not match the RFC 3986 scheme grammar.
	InvalidScheme(String),

	/// Two rows declared the same scheme or prefix pattern.
	DuplicateScheme(String),

	/// Two rows declared the same generated symbol.
	DuplicateSymbol(String),

	/// The table has no `Fallback` row.
	MissingFallback,

	/// The table has more than one `Fallback` row.
	DuplicateFallback,

	/// A prefix pattern is malformed.
	InvalidPattern(String),

	/// An origin name is not one of the closed `Origin` values.
	UnknownOrigin(String),

	/// A reserved scheme is not an exact row.
	ReservedNotExact(String),

	/// A row declares no capabilities.
	EmptyCapabilities(String),

	/// The URI text has no valid scheme.
	InvalidURI(String),

	/// The row forbids an authority but one was supplied.
	AuthorityNotAllowed(String),

	/// The row requires an authority but none was supplied.
	AuthorityRequired(String),

	/// The path does not satisfy the row's path rule.
	PathNotAllowed(String),
}

/// The URI-scheme registry error type.
pub type Error = SchemeErrorEnum;
