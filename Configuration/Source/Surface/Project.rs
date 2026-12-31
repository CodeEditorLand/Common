//! # Surface::Project: profile-parameterized deterministic projection of descriptor rows
//!
//! ## Contract
//!
//! - `Selector` filters descriptor rows by `Kind`, `Pattern`, `Owner`, `Family`,
//!   `Tier` or `Capability`; every field is optional (`None` keeps all) and
//!   `Include_Disabled` decides whether explicit disable rows are projected.
//! - `Rows(Rows, Selector)` validates the full row set through the core
//!   `Surface::Validate::Rows`, filters, and returns rows in canonical address
//!   order; no hand-maintained per-profile table exists.
//! - Profile/variant callers populate `Tier`/`Capability` from
//!   `Build::Resolution::Plan` and `FeatureCore`, so the same selector shape
//!   covers Full/RustOnly/NodeFirst/Embedded/Minimal and Node/Browser packages.
//!
//! ## Limits
//!
//! - Pure filtering/sorting; typed Rust/TS source emission and redb publish stay
//!   with `CodegenTransport`/`Store::Derived`.

/// Profile/variant selector over descriptor rows; every field is optional.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selector {
	/// Keep only rows of this surface kind.
	pub Kind: Option<crate::Surface::Kind::Enum>,

	/// Keep only rows of this pattern.
	pub Pattern: Option<crate::Surface::Pattern::Enum>,

	/// Keep only rows owned by this plane.
	pub Owner: Option<String>,

	/// Keep only rows in this measurement family.
	pub Family: Option<String>,

	/// Keep only rows in this build tier.
	pub Tier: Option<String>,

	/// Keep only rows of this capability.
	pub Capability: Option<String>,

	/// Whether explicit `Disabled` rows are included in the projection.
	pub Include_Disabled: bool,
}

impl Selector {
	/// Whether one row matches this selector.
	pub fn Matches(&self, Row: &SurfaceDescriptorRow) -> bool {
		if !self.Include_Disabled && Row.Implementation.Is_Disabled() {
			return false;
		}

		if let Some(Kind) = &self.Kind {
			if Row.Kind != *Kind {
				return false;
			}
		}

		if let Some(Pattern) = &self.Pattern {
			if Row.Pattern != *Pattern {
				return false;
			}
		}

		if let Some(Owner) = &self.Owner {
			if &Row.Owner != Owner {
				return false;
			}
		}

		if let Some(Family) = &self.Family {
			if &Row.Family != Family {
				return false;
			}
		}

		if let Some(Tier) = &self.Tier {
			if &Row.Tier != Tier {
				return false;
			}
		}

		if let Some(Capability) = &self.Capability {
			if &Row.Capability != Capability {
				return false;
			}
		}

		true
	}
}

/// Projects the rows matching `Selector` in canonical address order.
///
/// # Errors
///
/// Returns the shared row validation refusal when the input rows are invalid or
/// duplicated.
pub fn Rows(
	Rows: &[SurfaceDescriptorRow],
	Selector: &Selector,
) -> Result<Vec<SurfaceDescriptorRow>, String> {
	CoreValidate::Rows(Rows)?;

	let mut Out: Vec<SurfaceDescriptorRow> = Rows
		.iter()
		.filter(|Row| Selector.Matches(Row))
		.cloned()
		.collect();

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Ok(Out)
}

/// Projects the canonical `Notice<SurfaceKind>` rows matching `Selector` in canonical address order without cloning bodies.
///
/// # Errors
///
/// Returns the shared row validation refusal when the input rows are invalid or duplicated.
pub fn Notice_Rows(
	Rows: &[crate::Notice::SurfaceDescriptor],
	Selector: &Selector,
) -> Result<Vec<crate::Notice::SurfaceDescriptor>, String> {
	CoreValidate::Notice_Rows(Rows)?;

	let mut Out: Vec<crate::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Selector.Matches(&Row.Body))
		.cloned()
		.collect();

	Out.sort_by(|Left, Right| Left.Body.ID.cmp(&Right.Body.ID));

	Ok(Out)
}

/// Projects one surface's descriptor row as projection data.
pub fn Surface<P: crate::Surface::Pattern::SurfacePattern>(
	Surface: &crate::Surface::Runtime::Surface<P>,
) -> SurfaceDescriptorRow {
	Surface.Project()
}

use crate::Surface::Validate as CoreValidate;
use crate::Surface::SurfaceDescriptorRow;
