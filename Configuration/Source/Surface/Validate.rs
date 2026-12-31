//! # Surface::Validate: descriptor, uniqueness and coverage checks for the Surface framework
//!
//! The one row/descriptor validator owner over canonical `Notice<SurfaceKind>`
//! rows (`Body = Descriptor::Struct`): `Schema::Validate`, `Runtime::Surface`
//! and `SurfaceTaxonomy::Validate` all delegate their row checks here.

use std::collections::BTreeSet;

/// The canonical typed address `<SurfaceKind>:<Shape>.<Member>`.
pub fn Key(Kind:super::Kind::Enum, Shape:&str, Member:&str) -> String {
	format!("{}:{}.{}", Kind.As_Str(), Shape, Member)
}

/// Validates one canonical `Notice<SurfaceKind>` row (the typed
/// `SurfaceDescriptor`) through its descriptor body.
pub fn Notice_Row(Row:&crate::Notice::SurfaceDescriptor) -> Result<(), String> {
	Descriptor(&Row.Body)
}

/// Validates one descriptor row.
pub fn Descriptor(Row:&super::Descriptor::Struct) -> Result<(), String> {
	for (Name, Value) in [
		("Shape", &Row.Shape),
		("Member", &Row.Member),
		("TypeSignature", &Row.TypeSignature),
		("Owner", &Row.Owner),
		("Family", &Row.Family),
		("Provenance", &Row.Provenance),
		("Source", &Row.Source),
	] {
		if Value.trim().is_empty() {
			return Err(format!("surface-descriptor `{}`: {Name} must not be empty", Row.ID));
		}
	}

	let Expected = Key(Row.Kind, &Row.Shape, &Row.Member);

	if Row.ID != Expected {
		return Err(format!(
			"surface-descriptor `{}`: id must be the canonical address `{Expected}`",
			Row.ID
		));
	}

	if Row.Weight == 0 {
		return Err(format!("surface-descriptor `{}`: weight must be positive", Row.ID));
	}

	if Row.Kind.Is_Local_Only() || Row.Pattern == super::Pattern::Enum::LocalOnly {
		if Row.Codec != "None" {
			return Err(format!(
				"surface-descriptor `{}`: local-only surface must declare codec `None`",
				Row.ID
			));
		}

		if Row.ReplyPolicy != "None" {
			return Err(format!(
				"surface-descriptor `{}`: local-only surface must declare reply policy `None`",
				Row.ID
			));
		}
	} else if Row.Pattern.Has_Transport() && Row.Codec.trim().is_empty() {
		return Err(format!(
			"surface-descriptor `{}`: communication surface must declare a codec",
			Row.ID
		));
	}

	if Row.State == super::State::Lifecycle::Enum::Verified
		&& Row.Verification == super::State::Verification::Enum::None
	{
		return Err(format!(
			"surface-descriptor `{}`: Verified state requires non-None verification",
			Row.ID
		));
	}

	if Row.State >= super::State::Lifecycle::Enum::Implemented
		&& Row.Implementation.Is_Missing_Or_Stub()
	{
		return Err(format!(
			"surface-descriptor `{}`: state `{}` is impossible with implementation `{}`",
			Row.ID,
			Row.State.As_Str(),
			Row.Implementation.As_Str()
		));
	}

	if Row.Implementation.Is_Disabled()
		&& Row.State >= super::State::Lifecycle::Enum::Reachable
	{
		return Err(format!(
			"surface-descriptor `{}`: disabled implementation cannot be `{}`",
			Row.ID,
			Row.State.As_Str()
		));
	}

	Ok(())
}

/// Validates every row and refuses duplicate ids.
pub fn Rows(Rows:&[super::Descriptor::Struct]) -> Result<(), String> {
	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Row in Rows {
		Descriptor(Row)?;

		if !Seen.insert(Row.ID.clone()) {
			return Err(format!("surface-descriptor `{}` is duplicated", Row.ID));
		}
	}

	Ok(())
}

/// Verifies that every required `(Kind, Shape, Member)` boundary member has exactly one row.
pub fn Coverage(
	Rows:&[super::Descriptor::Struct],
	Required:&[(super::Kind::Enum, &str, &str)],
) -> Result<(), String> {
	let mut Counts:std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();

	for Row in Rows {
		*Counts.entry(Row.ID.clone()).or_insert(0) += 1;
	}

	for (Kind, Shape, Member) in Required {
		let Address = Key(*Kind, Shape, Member);

		match Counts.get(&Address).copied().unwrap_or(0) {
			1 => {},

			0 => {
				return Err(format!(
					"surface-descriptor coverage: missing row `{Address}`"
				));
			}

			Other => {
				return Err(format!(
					"surface-descriptor coverage: `{Address}` has {Other} rows, expected exactly 1"
				));
			}
		}
	}

	Ok(())
}
