//! # Surface::Closure::Plan: derive the closure plan of a gap from its descriptor row
//!
//! ## Contract
//!
//! - `GapKind` classifies why a row is still a gap from its `State`,
//!   `Implementation` and `Verification` only: `Unowned`, `Unimplemented`,
//!   `Stub`, `FallbackOnly`, `Unreachable` or `Unverified`.
//! - `Step` is the closed ordered closure sequence `Describe -> Own -> Implement
//!   -> Reach -> Verify`; `Reaches` names the lifecycle state each step lands.
//! - `Is_Disabled(Row)` is the explicit owned-disable decision (never a gap);
//!   `Classify`/`Of`/`Collect` never report a closed (`Verified`) or disabled row.
//! - `MUST` derive every gap kind and step from row fields; there is no
//!   hand-maintained gap list or per-gap plan.
//!
//! ## Limits
//!
//! - Pure classification and planning; it does not mutate rows or run steps.

/// Why a descriptor row is still a capability gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GapKind {
	/// No owner has taken the row yet (`State < Owned` with `Missing` implementation).
	Unowned,

	/// Owned but no implementation exists (`Missing`).
	Unimplemented,

	/// Only a stub implementation exists (`Stub`).
	Stub,

	/// Only a fallback path exists (`FallbackOnly`).
	FallbackOnly,

	/// Implemented but not reachable from the runtime path (`State < Reachable`).
	Unreachable,

	/// Reachable but without verification evidence (`State < Verified` or `Verification == None`).
	Unverified,
}

impl GapKind {
	/// Every gap kind in lifecycle order.
	pub const ALL: &[GapKind] = &[
		GapKind::Unowned,
		GapKind::Unimplemented,
		GapKind::Stub,
		GapKind::FallbackOnly,
		GapKind::Unreachable,
		GapKind::Unverified,
	];

	/// Canonical gap-kind label.
	pub const fn As_Str(self) -> &'static str {
		match self {
			GapKind::Unowned => "Unowned",
			GapKind::Unimplemented => "Unimplemented",
			GapKind::Stub => "Stub",
			GapKind::FallbackOnly => "FallbackOnly",
			GapKind::Unreachable => "Unreachable",
			GapKind::Unverified => "Unverified",
		}
	}
}

/// One ordered closure step; a new capability gap is closed by the same steps
/// for every kind and pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Step {
	/// Descriptor row described with type signature, owner, policy and provenance.
	Describe,

	/// Owner assigned (`State >= Owned`).
	Own,

	/// Implementation lands (`Implementation` not `Missing`/`Stub`/`FallbackOnly`,
	/// `State >= Implemented`).
	Implement,

	/// Implementation becomes reachable from the runtime path (`State >= Reachable`).
	Reach,

	/// Verification evidence recorded (`Verification != None`, `State == Verified`).
	Verify,
}

impl Step {
	/// Every step in closure order.
	pub const ALL: &[Step] = &[
		Step::Describe,
		Step::Own,
		Step::Implement,
		Step::Reach,
		Step::Verify,
	];

	/// Canonical step label.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Step::Describe => "Describe",
			Step::Own => "Own",
			Step::Implement => "Implement",
			Step::Reach => "Reach",
			Step::Verify => "Verify",
		}
	}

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

/// One open capability gap: the descriptor row address, its derived gap kind and
/// the ordered steps that close it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
	/// Descriptor row address (`<Kind>:<Shape>.<Member>`).
	pub ID: String,

	/// Derived gap kind.
	pub Kind: GapKind,

	/// Ordered closure steps.
	pub Steps: Vec<Step>,
}

/// Whether a row is an explicit owned disable decision, never a gap.
pub fn Is_Disabled(Row: &SurfaceDescriptorRow) -> bool {
	Row.Implementation == Implementation::Enum::Disabled
}

/// Whether a row is an open capability gap (closed rows and explicit disables are not gaps).
pub fn Is_Gap(Row: &SurfaceDescriptorRow) -> bool {
	Classify(Row).is_some()
}

/// Derives the gap kind from the row's verified-contract state; `None` when the
/// row is closed (`Verified`) or explicitly disabled.
pub fn Classify(Row: &SurfaceDescriptorRow) -> Option<GapKind> {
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

	if Row.Verification == Verification::Enum::None || Row.State < Lifecycle::Enum::Verified {
		return Some(GapKind::Unverified);
	}

	None
}

/// Derives the ordered closure steps for one row from its state fields.
pub fn Steps(Row: &SurfaceDescriptorRow) -> Vec<Step> {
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

	if Row.Verification == Verification::Enum::None || Row.State < Lifecycle::Enum::Verified {
		Out.push(Step::Verify);
	}

	Out
}

/// The open gap of one row, or `None` when the row is closed or explicitly disabled.
pub fn Of(Row: &SurfaceDescriptorRow) -> Option<Gap> {
	let Kind = Classify(Row)?;

	let Plan = Steps(Row);

	Some(Gap { ID: Row.ID.clone(), Kind, Steps: Plan })
}

/// Every open gap in row order.
pub fn Collect(Rows: &[SurfaceDescriptorRow]) -> Vec<Gap> {
	Rows.iter().filter_map(Of).collect()
}

use super::super::{Implementation, Lifecycle, SurfaceDescriptorRow, Verification};

