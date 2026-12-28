//! # Common::ObjectOwnership::IdShape: the id/handle shape of an object family
//!
//! ## Contract
//!
//! - `Enum`: `StableIdentifier` (an arbitrary non-empty stable id, for example
//!   a command id or status entry id), `NumericHandle` (a non-empty decimal
//!   handle, for example `scm<handle>` or a language provider handle) and
//!   `Mixed` (a family whose objects carry either form, for example test
//!   controller ids and `test-run-<N>` handles).
//! - `Allows(Id)` reports whether `Id` matches the shape; base validity
//!   (non-empty printable text without path separators) is checked by
//!   `Dom::Validate_Id`.
//!
//! ## Limits
//!
//! - Shape validation is lexical; a handle's numeric range and ownership are
//!   owned by the runtime registry.

/// The id/handle shape of one family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Arbitrary stable identifier text.
	StableIdentifier,

	/// Non-empty decimal handle text.
	NumericHandle,

	/// Either stable identifier or numeric handle text.
	Mixed,
}

impl Enum {
	/// Reports whether `Id` matches this shape.
	pub fn Allows(self, Id:&str) -> bool {
		match self {
			Self::NumericHandle => {
				!Id.is_empty()
					&& Id.bytes().all(|Byte| Byte.is_ascii_digit())
			},

			Self::StableIdentifier | Self::Mixed => true,
		}
	}

	/// Stable name used by generated projections and diagnostics.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::StableIdentifier => "StableIdentifier",

			Self::NumericHandle => "NumericHandle",

			Self::Mixed => "Mixed",
		}
	}
}
