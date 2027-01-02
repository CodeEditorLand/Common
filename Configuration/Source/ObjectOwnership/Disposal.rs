//! # Common::ObjectOwnership::Disposal: when a family's objects are disposed
//!
//! ## Contract
//!
//! - `ObjectOwnershipDisposalEnum`: `Explicit` (the owner disposes each object
//!   by id, for example a disposed webview or terminal exit), `OwnerScope`
//!   (every object of one owner is disposed together, for example an extension
//!   deactivation or language provider unregister) and `SessionScope` (objects
//!   live for the extension-host session and are cleared when the session
//!   resets).
//! - Every family has exactly one disposal policy;
//!   `Hosted::Object::Registry::Registry` provides `Dispose`, `Dispose_Owner`
//!   and `Clear` for the three policies.
//!
//! ## Limits
//!
//! - Disposal policy is static contract data; session generation fencing stays
//!   with `Hosted::SessionScope::SessionScope`.

/// When a family's objects are disposed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectOwnershipDisposalEnum {
	/// The owner disposes each object by id.
	Explicit,

	/// Every object of one owner is disposed together.
	OwnerScope,

	/// Objects live for the extension-host session.
	SessionScope,
}

impl ObjectOwnershipDisposalEnum {
	/// Every disposal policy in declaration order.
	pub const ALL: [Self; 3] =
		[Self::Explicit, Self::OwnerScope, Self::SessionScope];

	/// Stable name used by generated projections and diagnostics.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::Explicit => "Explicit",

			Self::OwnerScope => "OwnerScope",

			Self::SessionScope => "SessionScope",
		}
	}
}
