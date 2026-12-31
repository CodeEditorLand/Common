//! # Surface::Closure::Conform: closure conformance and negative-control invariants
//!
//! ## Contract
//!
//! - `Is_Derived_Source` accepts only a producer grammar: an upstream fact table
//!   (`Target/Knowledge.redb#...`), a derived/upstream row table (`Store::...`,
//!   `Upstream.`, `Derived.`), a shared owner producer id (`Maintain.`, `Rest.`,
//!   `Common::...`) or a generated artifact path (`Element/...`); a hand-defined
//!   label (`Hand`, `Manual`, `Authored`, `Test`, `None`, ...) is refused.
//! - `Descriptor(Row)` runs the core `Surface::Validate::Descriptor`, then requires
//!   an upstream-derived `Source`, concrete `Tests`/`Certificate` anchors (never
//!   empty, `None` or `Pending` on a `Verified` row), explicit disable decisions
//!   (`Implementation::Disabled` stays below `Reachable` with `Verification::None`)
//!   and a non-empty closure plan for every open gap.
//! - `Rows(Rows)` validates every row and refuses duplicate addresses;
//!   `Coverage(Rows, Required)` additionally requires exactly one row per
//!   required `(Kind, Shape, Member)` boundary member.
//! - `MUST` stay pure and reuse the core `Validate` checks; no second validator
//!   vocabulary lives here.
//!
//! ## Limits
//!
//! - Policy and provenance grammar only; it does not read facts, files or the
//!   store.

/// Whether `Source` names an upstream fact table, a derived/upstream row table or
/// a shared owner producer rather than a hand-written label.
///
/// The check is structural: a bare hand label (`Hand`, `Manual`, `Authored`,
/// `Test`, `None`, ...) has no producer path, owner namespace or derived table
/// prefix, so it is refused without a maintained deny list.
pub fn Is_Derived_Source(Source: &str) -> bool {
	let Text = Source.trim();

	if Text.is_empty() {
		return false;
	}

	Text.starts_with("Target/Knowledge.redb#")
		|| Text.starts_with("Store::")
		|| Text.starts_with("Upstream.")
		|| Text.starts_with("Derived.")
		|| Text.starts_with("Maintain.")
		|| Text.starts_with("Rest.")
		|| Text.starts_with("Common::")
		|| Text.starts_with("Element/")
		|| Text.contains("::")
}

/// Conformance of one descriptor row: core validation, upstream-derived source,
/// concrete test/certificate anchors, explicit disable decisions and a non-empty
/// closure plan for every open gap.
pub fn Descriptor(Row: &SurfaceDescriptorRow) -> Result<(), String> {
	CoreValidate::Descriptor(Row)?;

	if !Is_Derived_Source(&Row.Source) {
		return Err(format!(
			"surface-closure `{}`: source `{}` is hand-defined; expected an upstream fact table (`Target/Knowledge.redb#...`) or a shared derivation owner id",
			Row.ID, Row.Source
		));
	}

	for (Name, Value) in [("Tests", &Row.Tests), ("Certificate", &Row.Certificate)] {
		if Value.trim().is_empty() || Value.as_str() == "None" {
			return Err(format!(
				"surface-closure `{}`: {Name} must name a concrete anchor",
				Row.ID
			));
		}
	}

	if Row.State == Lifecycle::Enum::Verified {
		if Row.Verification == Verification::Enum::None {
			return Err(format!(
				"surface-closure `{}`: verified row has no verification evidence",
				Row.ID
			));
		}

		if Row.Tests == "Pending" || Row.Certificate == "Pending" {
			return Err(format!(
				"surface-closure `{}`: verified row still has pending tests or certificate",
				Row.ID
			));
		}
	}

	if Row.Implementation.Is_Disabled()
		&& (Row.State >= Lifecycle::Enum::Reachable
			|| Row.Verification != Verification::Enum::None)
	{
		return Err(format!(
			"surface-closure `{}`: disabled row must stay below Reachable with verification None",
			Row.ID
		));
	}

	if let Some(Gap) = Plan::Of(Row) {
		if Gap.Steps.is_empty() {
			return Err(format!(
				"surface-closure `{}`: open gap `{}` has no closure steps",
				Row.ID,
				Gap.Kind.As_Str()
			));
		}
	}

	Ok(())
}

/// Conformance of every row plus uniqueness.
pub fn Rows(Rows: &[SurfaceDescriptorRow]) -> Result<(), String> {
	CoreValidate::Rows(Rows)?;

	for Row in Rows {
		Descriptor(Row)?;
	}

	Ok(())
}

/// Conformance plus exactly-one-row coverage of every required boundary member.
pub fn Coverage(
	Rows: &[SurfaceDescriptorRow],
	Required: &[(SurfaceKind, &str, &str)],
) -> Result<(), String> {
	CoreValidate::Rows(Rows)?;

	for Row in Rows {
		Descriptor(Row)?;
	}

	CoreValidate::Coverage(Rows, Required)
}

use super::super::Validate as CoreValidate;
use super::super::{Implementation, Lifecycle, SurfaceDescriptorRow, SurfaceKind, Verification};
use super::Plan;

