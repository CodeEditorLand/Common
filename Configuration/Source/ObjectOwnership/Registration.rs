//! # Common::ObjectOwnership::Registration: how a family accepts a registration
//!
//! ## Contract
//!
//! - `ObjectOwnershipRegistrationEnum`: `Exclusive` (a second registration for
//!   an owned id is refused) and `Upsert` (the same owner may replace the value
//!   of an already-owned id; a different owner is still refused).
//! - Every family has exactly one registration policy; duplicate attempts are
//!   reported through `Hosted::Object::Rejection::Rejection::Duplicate` and
//!   counted in `Hosted::Object::Entry::Counters::Duplicates_Refused`.
//!
//! ## Limits
//!
//! - Registration policy is static contract data; the runtime ledger enforces
//!   it through `Register` (exclusive) and `Upsert` (same-owner replace).

/// How a family accepts a registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectOwnershipRegistrationEnum {
	/// A second registration for an owned id is refused.
	Exclusive,

	/// The same owner may replace the value of an owned id.
	Upsert,
}

impl ObjectOwnershipRegistrationEnum {
	/// Every registration policy in declaration order.
	pub const ALL: [Self; 2] = [Self::Exclusive, Self::Upsert];

	/// Stable name used by generated projections and diagnostics.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::Exclusive => "Exclusive",

			Self::Upsert => "Upsert",
		}
	}
}
