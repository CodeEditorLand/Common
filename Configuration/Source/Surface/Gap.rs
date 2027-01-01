//! # Surface::Gap: derive the closure plan of a gap from its descriptor row
//!
//! ## Contract
//!
//! - `GapKind` classifies why a row is still a gap from its `State`,
//!   `Implementation` and `Verification` only: `Unowned`, `Unimplemented`,
//!   `Stub`, `FallbackOnly`, `Unreachable` or `Unverified`.
//! - `Step` is the closed ordered closure sequence `Describe -> Own ->
//!   Implement -> Reach -> Verify`; `Reaches` names the lifecycle state each
//!   step lands.
//! - `Is_Disabled(Row)` is the explicit owned-disable decision (never a gap);
//!   `Classify`/`Of`/`Collect` never report a closed (`Verified`) or disabled
//!   row.
//! - `MUST` derive every gap kind and step from row fields; there is no
//!   hand-maintained gap list or per-gap plan.
//!
//! ## Limits
//!
//! - Pure classification and planning; it does not mutate rows or run steps.

// Why a descriptor row is still a capability gap.
Carrier::Define_Closed_Enum!(
	GapKind,
	Unowned,
	Unimplemented,
	Stub,
	FallbackOnly,
	Unreachable,
	Unverified
);

// One ordered closure step; a new capability gap is closed by the same steps
// for every kind and pattern.
Carrier::Define_Closed_Enum!(Step, Describe, Own, Implement, Reach, Verify);

impl Step {
	/// The lifecycle state a row reaches when this step is complete.
	pub const fn Reaches(self) -> Lifecycle::Enum {
		match self {
			Step::Describe => Lifecycle::Enum::Described,

			Step::Own => Lifecycle::Enum::Owned,

			Step::Implement => Lifecycle::Enum::Implemented,

			Step::Reach => Lifecycle::Enum::Reachable,

			Step::Verify => Lifecycle::Enum::Verified,
		}
	}
}

/// One open capability gap row: the descriptor row address, its derived gap
/// kind and the ordered steps that close it. This is the canonical `GapKind`
/// body row (`crate::Notice::Gap` = `Notice<GapKind>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
	/// Descriptor row address (`<Kind>:<Shape>.<Member>`).
	pub ID: String,

	/// Derived gap kind.
	pub Kind: GapKind,

	/// Ordered closure steps.
	pub Steps: Vec<Step>,
}

/// Whether a row is an explicit owned disable decision, never a gap.
pub fn Is_Disabled(Row: &Descriptor::Struct) -> bool {
	Row.Implementation == Implementation::Enum::Disabled
}

/// Whether a row is an open capability gap (closed rows and explicit disables
/// are not gaps).
pub fn Is_Gap(Row: &Descriptor::Struct) -> bool { Classify(Row).is_some() }

/// Derives the gap kind from the row's verified-contract state; `None` when the
/// row is closed (`Verified`) or explicitly disabled.
pub fn Classify(Row: &Descriptor::Struct) -> Option<GapKind> {
	if Is_Disabled(Row) {
		return None;
	}

	if Row.Implementation == Implementation::Enum::Missing {
		return Some(match Row.State < Lifecycle::Enum::Owned {
			true => GapKind::Unowned,

			false => GapKind::Unimplemented,
		});
	}

	if Row.Implementation == Implementation::Enum::Stub {
		return Some(GapKind::Stub);
	}

	if Row.Implementation == Implementation::Enum::FallbackOnly {
		return Some(GapKind::FallbackOnly);
	}

	if Row.State < Lifecycle::Enum::Reachable {
		return Some(GapKind::Unreachable);
	}

	if Row.Verification == Verification::Enum::None
		|| Row.State < Lifecycle::Enum::Verified
	{
		return Some(GapKind::Unverified);
	}

	None
}

/// Derives the ordered closure steps for one row from its state fields.
pub fn Steps(Row: &Descriptor::Struct) -> Vec<Step> {
	let mut Out: Vec<Step> = Vec::new();

	if Row.State < Lifecycle::Enum::Described {
		Out.push(Step::Describe);
	}

	if Row.State < Lifecycle::Enum::Owned || Row.Owner.trim().is_empty() {
		Out.push(Step::Own);
	}

	if Row.State < Lifecycle::Enum::Implemented
		|| Row.Implementation.Is_Missing_Or_Stub()
		|| Row.Implementation == Implementation::Enum::FallbackOnly
	{
		Out.push(Step::Implement);
	}

	if Row.State < Lifecycle::Enum::Reachable {
		Out.push(Step::Reach);
	}

	if Row.Verification == Verification::Enum::None
		|| Row.State < Lifecycle::Enum::Verified
	{
		Out.push(Step::Verify);
	}

	Out
}

/// The open gap of one row, or `None` when the row is closed or explicitly
/// disabled.
pub fn Of(Row: &Descriptor::Struct) -> Option<Row> {
	let Kind = Classify(Row)?;

	let Plan = Steps(Row);

	Some(Row { ID: Row.ID.clone(), Kind, Steps: Plan })
}

/// Canonical gap body row for `GapKind` (the full Notice row is
/// `crate::Notice::Gap = Notice<GapKind>`).

/// Every open gap in row order.
pub fn Collect(Rows: &[Descriptor::Struct]) -> Vec<Row> {
	Rows.iter().filter_map(Of).collect()
}

use crate::Surface::{Descriptor, Implementation, Lifecycle, Verification};

/// Gap graph over canonical Notice rows and Link relations.
pub mod Graph;
