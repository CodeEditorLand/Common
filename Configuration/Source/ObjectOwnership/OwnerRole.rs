//! # Common::ObjectOwnership::OwnerRole: the owner class of an object family
//!
//! ## Contract
//!
//! - `ObjectOwnershipOwnerRoleEnum`: `Extension` (an extension owns the object;
//!   runtime owner text is `extension:<id>`), `StockRenderer` (the stock
//!   renderer owns the object; runtime owner text is `stock:renderer`),
//!   `Mountain` (a Mountain subsystem owns the object; runtime owner text is
//!   `mountain:<subsystem>`), `Core` (a core owner; runtime owner text is
//!   `core:<subsystem>`) and `Test` (a test fixture owns the object; runtime
//!   owner text is `test:<name>`).
//! - The runtime owner string is supplied per registration; this row records
//!   the family's default owner class only.
//!
//! ## Limits
//!
//! - Owner text is opaque; the ledger does not parse the `kind:name` prefix.

/// The owner class of one family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectOwnershipOwnerRoleEnum {
	/// An extension owns the object.
	Extension,

	/// The stock renderer owns the object.
	StockRenderer,

	/// A Mountain subsystem owns the object.
	Mountain,

	/// A core owner owns the object.
	Core,

	/// A test fixture owns the object.
	Test,
}

impl ObjectOwnershipOwnerRoleEnum {
	/// Every owner class in declaration order.
	pub const ALL: [Self; 5] = [
		Self::Extension,
		Self::StockRenderer,
		Self::Mountain,
		Self::Core,
		Self::Test,
	];

	/// Stable name used by generated projections and diagnostics.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::Extension => "Extension",

			Self::StockRenderer => "StockRenderer",

			Self::Mountain => "Mountain",

			Self::Core => "Core",

			Self::Test => "Test",
		}
	}
}
