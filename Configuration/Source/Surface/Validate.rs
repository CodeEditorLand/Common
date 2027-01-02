//! # Surface::Validate: descriptor, uniqueness, coverage and conformance checks for the Surface framework
//!
//! The one row/descriptor validator owner over canonical `Notice<SurfaceKind>`
//! rows (`Body = Descriptor::Struct`): `Runtime::Surface`, `Surface::Gap`,
//! `Surface::Report` and the taxonomy label checks all delegate their row
//! checks here.
//!
//! ## Contract
//!
//! - `Key`, `Notice_Row`, `Descriptor`, `Rows`, `Coverage` validate descriptor
//!   rows and typed `Notice<SurfaceKind>` rows.
//! - `Conform::{Is_Derived_Source, Descriptor, Rows, Coverage}` enforce
//!   upstream-derived `Source`, concrete `Tests`/`Certificate` anchors,
//!   explicit disable decisions and exactly-one-row boundary coverage.
//! - `Families`, `Descriptor_Rows`, `Required_Shape_Categories`, `Catalog`,
//!   `Version_Overlay` prove the closed taxonomy families round-trip and map
//!   into closed NodeKind/RelationKind/Pattern/SurfaceKind values.
//!
//! ## Limits
//!
//! - Pure checks; no file or store reads.

/// The canonical typed address `<SurfaceKind>:<Shape>.<Member>`.
pub fn Key(Kind: super::Kind::Enum, Shape: &str, Member: &str) -> String {
	format!("{}:{}.{}", Kind.As_Str(), Shape, Member)
}

/// Validates one canonical `Notice<SurfaceKind>` row (the typed
/// `SurfaceDescriptor`) through its descriptor body.
pub fn Notice_Row(
	Row: &crate::Notice::SurfaceDescriptor,
) -> Result<(), String> {
	Descriptor(&Row.Body)
}

/// Validates every canonical `Notice<SurfaceKind>` row and refuses duplicate
/// identities.
pub fn Notice_Rows(
	Rows: &[crate::Notice::SurfaceDescriptor],
) -> Result<(), String> {
	let mut Seen: BTreeSet<String> = BTreeSet::new();

	for Row in Rows {
		Notice_Row(Row)?;

		if !Seen.insert(Row.NoticeID.clone()) {
			return Err(format!(
				"notice-surface `{}` is duplicated",
				Row.NoticeID
			));
		}
	}

	Ok(())
}

/// Validates one descriptor row.
pub fn Descriptor(Row: &super::Descriptor::Struct) -> Result<(), String> {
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
			return Err(format!(
				"notice-surface `{}`: {Name} must not be empty",
				Row.ID
			));
		}
	}

	let Expected = Key(Row.Kind, &Row.Shape, &Row.Member);

	if Row.ID != Expected {
		return Err(format!(
			"notice-surface `{}`: id must be the canonical address `{Expected}`",
			Row.ID
		));
	}

	if Row.Weight == 0 {
		return Err(format!(
			"notice-surface `{}`: weight must be positive",
			Row.ID
		));
	}

	if Row.Kind.Is_Local_Only()
		|| Row.Pattern == super::Pattern::Enum::LocalOnly
	{
		if Row.Codec != "None" {
			return Err(format!(
				"notice-surface `{}`: local-only surface must declare codec `None`",
				Row.ID
			));
		}

		if Row.ReplyPolicy != "None" {
			return Err(format!(
				"notice-surface `{}`: local-only surface must declare reply policy `None`",
				Row.ID
			));
		}
	} else if Row.Pattern.Has_Transport() && Row.Codec.trim().is_empty() {
		return Err(format!(
			"notice-surface `{}`: communication surface must declare a codec",
			Row.ID
		));
	}

	if Row.State == super::State::Lifecycle::Enum::Verified
		&& Row.Verification == super::State::Verification::Enum::None
	{
		return Err(format!(
			"notice-surface `{}`: Verified state requires non-None verification",
			Row.ID
		));
	}

	if Row.State >= super::State::Lifecycle::Enum::Implemented
		&& Row.Implementation.Is_Missing_Or_Stub()
	{
		return Err(format!(
			"notice-surface `{}`: state `{}` is impossible with implementation `{}`",
			Row.ID,
			Row.State.As_Str(),
			Row.Implementation.As_Str()
		));
	}

	if Row.Implementation.Is_Disabled()
		&& Row.State >= super::State::Lifecycle::Enum::Reachable
	{
		return Err(format!(
			"notice-surface `{}`: disabled implementation cannot be `{}`",
			Row.ID,
			Row.State.As_Str()
		));
	}

	Ok(())
}

/// Validates every row and refuses duplicate ids.
pub fn Rows(Rows: &[super::Descriptor::Struct]) -> Result<(), String> {
	let mut Seen: BTreeSet<String> = BTreeSet::new();

	for Row in Rows {
		Descriptor(Row)?;

		if !Seen.insert(Row.ID.clone()) {
			return Err(format!("notice-surface `{}` is duplicated", Row.ID));
		}
	}

	Ok(())
}

/// Verifies that every required `(Kind, Shape, Member)` boundary member has
/// exactly one row.
pub fn Coverage(
	Rows: &[super::Descriptor::Struct],

	Required: &[(super::Kind::Enum, &str, &str)],
) -> Result<(), String> {
	let mut Counts: std::collections::BTreeMap<String, usize> =
		std::collections::BTreeMap::new();

	for Row in Rows {
		*Counts.entry(Row.ID.clone()).or_insert(0) += 1;
	}

	for (Kind, Shape, Member) in Required {
		let Address = Key(*Kind, Shape, Member);

		match Counts.get(&Address).copied().unwrap_or(0) {
			1 => {},

			0 => {
				return Err(format!(
					"notice-surface coverage: missing row `{Address}`"
				));
			},

			Other => {
				return Err(format!(
					"notice-surface coverage: `{Address}` has {Other} rows, expected exactly 1"
				));
			},
		}
	}

	Ok(())
}

/// Closure conformance and negative-control invariants over the same row.
pub mod Conform {
	/// Whether `Source` names an upstream fact table, a derived/upstream row
	/// table or a shared owner producer rather than a hand-written label.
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

	/// Conformance of one descriptor row: core validation, upstream-derived
	/// source, concrete test/certificate anchors, explicit disable decisions
	/// and a non-empty closure plan for every open gap.
	pub fn Descriptor(
		Row: &super::super::Descriptor::Struct,
	) -> Result<(), String> {
		super::Descriptor(Row)?;

		if !Is_Derived_Source(&Row.Source) {
			return Err(format!(
				"notice-conform `{}`: source `{}` is hand-defined; expected an upstream fact table (`Target/Knowledge.redb#...`) or a shared derivation owner id",
				Row.ID, Row.Source
			));
		}

		for (Name, Value) in
			[("Tests", &Row.Tests), ("Certificate", &Row.Certificate)]
		{
			if Value.trim().is_empty() || Value.as_str() == "None" {
				return Err(format!(
					"notice-conform `{}`: {Name} must name a concrete anchor",
					Row.ID
				));
			}
		}

		if Row.State == super::super::Lifecycle::Enum::Verified {
			if Row.Verification == super::super::Verification::Enum::None {
				return Err(format!(
					"notice-conform `{}`: verified row has no verification evidence",
					Row.ID
				));
			}

			if Row.Tests == "Pending" || Row.Certificate == "Pending" {
				return Err(format!(
					"notice-conform `{}`: verified row still has pending tests or certificate",
					Row.ID
				));
			}
		}

		if Row.Implementation.Is_Disabled()
			&& (Row.State >= super::super::Lifecycle::Enum::Reachable
				|| Row.Verification != super::super::Verification::Enum::None)
		{
			return Err(format!(
				"notice-conform `{}`: disabled row must stay below Reachable with verification None",
				Row.ID
			));
		}

		if let Some(Gap) = super::super::Gap::Of(Row) {
			if Gap.Steps.is_empty() {
				return Err(format!(
					"notice-conform `{}`: open gap `{}` has no closure steps",
					Row.ID,
					Gap.Kind.As_Str()
				));
			}
		}

		Ok(())
	}

	/// Conformance of every row plus uniqueness.
	pub fn Rows(
		Rows: &[super::super::Descriptor::Struct],
	) -> Result<(), String> {
		super::Rows(Rows)?;

		for Row in Rows {
			Descriptor(Row)?;
		}

		Ok(())
	}

	/// Conformance of every canonical `Notice<SurfaceKind>` row plus
	/// uniqueness.
	pub fn Notice_Rows(
		Rows: &[crate::Notice::SurfaceDescriptor],
	) -> Result<(), String> {
		super::Notice_Rows(Rows)?;

		for Row in Rows {
			Descriptor(&Row.Body)?;
		}

		Ok(())
	}

	/// Conformance plus exactly-one-row coverage of every required boundary
	/// member.
	pub fn Coverage(
		Rows: &[super::super::Descriptor::Struct],

		Required: &[(super::super::SurfaceKind, &str, &str)],
	) -> Result<(), String> {
		super::Rows(Rows)?;

		for Row in Rows {
			Descriptor(Row)?;
		}

		super::Coverage(Rows, Required)
	}
}

/// Validates every descriptor row, uniqueness and the closed label families.
pub fn Descriptor_Rows(
	Rows_To_Validate: &[super::Descriptor::Struct],
) -> Result<(), String> {
	Rows(Rows_To_Validate)?;

	for Row in Rows_To_Validate {
		super::Mapping::Validate_Descriptor_Labels(Row)?;
	}

	Ok(())
}

/// Every shape category required for a complete upstream catalog.
pub fn Required_Shape_Categories()
-> &'static [super::TypeShape::ShapeCategory::Enum] {
	super::TypeShape::ShapeCategory::Enum::ALL
}

/// Proves the closed families are exhaustive and round-trip.
pub fn Families() -> Result<(), String> {
	use super::{
		Kind,
		Mapping,
		Pattern,
		TypeShape::{
			DeclarationKind,
			MemberKind,
			Optionality,
			Samples,
			ShapeCategory,
			TypeKind,
			TypeShapeKindOf,
		},
	};
	use crate::Notice::{NodeKind, RelationKind};

	for Family in [
		(
			"NodeKind",
			NodeKind::Enum::ALL.len(),
			Unique_Count(
				NodeKind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect(),
			),
		),
		(
			"RelationKind",
			RelationKind::Enum::ALL.len(),
			Unique_Count(
				RelationKind::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"SurfaceKind",
			Kind::Enum::ALL.len(),
			Unique_Count(
				Kind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect(),
			),
		),
		(
			"PatternKind",
			Pattern::Enum::ALL.len(),
			Unique_Count(
				Pattern::Enum::ALL.iter().map(|Each| Each.As_Str()).collect(),
			),
		),
		(
			"TypeKind",
			TypeKind::Enum::ALL.len(),
			Unique_Count(
				TypeKind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect(),
			),
		),
		(
			"DeclarationKind",
			DeclarationKind::Enum::ALL.len(),
			Unique_Count(
				DeclarationKind::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"MemberKind",
			MemberKind::Enum::ALL.len(),
			Unique_Count(
				MemberKind::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"Optionality",
			Optionality::Enum::ALL.len(),
			Unique_Count(
				Optionality::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ShapeCategory",
			ShapeCategory::Enum::ALL.len(),
			Unique_Count(
				ShapeCategory::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"Owner",
			Mapping::Owner::Enum::ALL.len(),
			Unique_Count(
				Mapping::Owner::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ReplyPolicy",
			Mapping::ReplyPolicy::Enum::ALL.len(),
			Unique_Count(
				Mapping::ReplyPolicy::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"EffectPolicy",
			Mapping::EffectPolicy::Enum::ALL.len(),
			Unique_Count(
				Mapping::EffectPolicy::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"Guard",
			Mapping::Guard::Enum::ALL.len(),
			Unique_Count(
				Mapping::Guard::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"SessionScope",
			Mapping::SessionScope::Enum::ALL.len(),
			Unique_Count(
				Mapping::SessionScope::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"Direction",
			Mapping::Direction::Enum::ALL.len(),
			Unique_Count(
				Mapping::Direction::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"Tier",
			Mapping::Tier::Enum::ALL.len(),
			Unique_Count(
				Mapping::Tier::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
	] {
		if Family.1 != Family.2 {
			return Err(format!(
				"surface family {} has duplicate labels: {} values, {} unique",
				Family.0, Family.1, Family.2
			));
		}
	}

	let Surface_Rows = Mapping::Surface::Rows();

	for Pattern_Value in Pattern::Enum::ALL {
		let Count = Surface_Rows
			.iter()
			.filter(|Each| Each.Pattern == *Pattern_Value)
			.count();

		if Count != 1 {
			return Err(format!(
				"surface: pattern {} has {} specialization rows, expected exactly 1",
				Pattern_Value.As_Str(),
				Count
			));
		}
	}

	let Mapped_Kinds = Mapping::Surface::Surface_Kinds();

	for Kind_Value in Kind::Enum::ALL {
		if !Mapped_Kinds.contains(Kind_Value) {
			return Err(format!(
				"surface: SurfaceKind {} is not mapped by any pattern specialization",
				Kind_Value.As_Str()
			));
		}
	}

	for Required in [
		"Request",
		"Response",
		"Event",
		"StreamItem",
		"Handle",
		"Key",
		"Value",
		"Arguments",
		"Result",
	] {
		if !Mapping::Surface::Associated_Type_Names().contains(&Required) {
			return Err(format!(
				"surface: associated type slot {} is not covered by any pattern specialization",
				Required
			));
		}
	}

	for Sample in Samples() {
		let Actual = match Sample.Declaration {
			Some(Declaration) => {
				super::TypeShape::Parse::Declaration(
					"Sample",
					Declaration,
					Sample.Text,
				)
				.Kind()
			},

			None => super::TypeShape::Parse::Type_Ref(Sample.Text).Kind,
		};

		if Actual != Sample.Kind {
			return Err(format!(
				"surface: TypeKind {} sample normalized to {} instead",
				Sample.Kind.As_Str(),
				Actual.As_Str()
			));
		}
	}

	for Kind_Value in TypeKind::Enum::ALL {
		if !Samples().iter().any(|Each| Each.Kind == *Kind_Value) {
			return Err(format!(
				"surface: TypeKind {} has no representative sample",
				Kind_Value.As_Str()
			));
		}
	}

	for Declaration in DeclarationKind::Enum::ALL {
		if DeclarationKind::Enum::From_Str(Declaration.As_Str())
			!= Some(*Declaration)
		{
			return Err(format!(
				"surface: DeclarationKind {} does not round-trip",
				Declaration.As_Str()
			));
		}

		if !TypeKind::Enum::ALL.contains(&Declaration.Type_Kind()) {
			return Err(format!(
				"surface: DeclarationKind {} maps outside TypeKind",
				Declaration.As_Str()
			));
		}
	}

	for Category in ShapeCategory::Enum::ALL {
		if !NodeKind::Enum::ALL.contains(&Category.Node_Kind()) {
			return Err(format!(
				"surface: category {} maps outside NodeKind",
				Category.As_Str()
			));
		}

		if !RelationKind::Enum::ALL.contains(&Category.Relation_Kind()) {
			return Err(format!(
				"surface: category {} maps outside RelationKind",
				Category.As_Str()
			));
		}

		if !Pattern::Enum::ALL.contains(&Category.Pattern()) {
			return Err(format!(
				"surface: category {} maps outside Pattern",
				Category.As_Str()
			));
		}

		if !Kind::Enum::ALL.contains(&Category.Surface_Kind()) {
			return Err(format!(
				"surface: category {} maps outside SurfaceKind",
				Category.As_Str()
			));
		}
	}

	Ok(())
}

/// Validates one shape catalog: unique identities, upstream-derived source and
/// provenance, closed mapping dimensions and required category coverage.
pub fn Catalog(
	Catalog: &super::TypeShape::ShapeFactCatalog,

	Required: &[super::TypeShape::ShapeCategory::Enum],
) -> Result<(), String> {
	use super::TypeShape::{Map, ShapeCategory};

	let mut Seen: Vec<String> = Vec::new();

	for Fact in &Catalog.Facts {
		let ID = Fact.ID();

		if ID.trim().is_empty() {
			return Err(String::from(
				"surface catalog: fact id must not be empty",
			));
		}

		if Seen.contains(&ID) {
			return Err(format!("surface catalog: duplicate fact {ID}"));
		}

		Seen.push(ID);

		if Fact.Source().trim().is_empty() {
			return Err(format!(
				"surface catalog: fact {} has an empty source",
				Fact.ID()
			));
		}

		if Fact.Provenance().trim().is_empty() {
			return Err(format!(
				"surface catalog: fact {} has an empty provenance",
				Fact.ID()
			));
		}

		let Mapping = Map::Of(Fact);

		if Mapping.Owner.trim().is_empty() {
			return Err(format!(
				"surface catalog: fact {} maps to an empty owner",
				Fact.ID()
			));
		}

		if Mapping.Measurement.trim().is_empty() {
			return Err(format!(
				"surface catalog: fact {} maps to an empty measurement family",
				Fact.ID()
			));
		}

		if Mapping.Weight == 0 {
			return Err(format!(
				"surface catalog: fact {} has zero weight",
				Fact.ID()
			));
		}

		if !crate::Notice::NodeKind::Enum::ALL.contains(&Mapping.NodeKind) {
			return Err(format!(
				"surface catalog: fact {} maps outside NodeKind",
				Fact.ID()
			));
		}

		if !crate::Notice::RelationKind::Enum::ALL
			.contains(&Mapping.RelationKind)
		{
			return Err(format!(
				"surface catalog: fact {} maps outside RelationKind",
				Fact.ID()
			));
		}

		if !super::Pattern::Enum::ALL.contains(&Mapping.Pattern) {
			return Err(format!(
				"surface catalog: fact {} maps outside Pattern",
				Fact.ID()
			));
		}

		if !super::Kind::Enum::ALL.contains(&Mapping.SurfaceKind) {
			return Err(format!(
				"surface catalog: fact {} maps outside SurfaceKind",
				Fact.ID()
			));
		}

		if super::Mapping::Direction::Enum::From_Str(&Mapping.Direction)
			.is_none()
		{
			return Err(format!(
				"surface catalog: fact {} maps to direction {} outside the closed family",
				Fact.ID(),
				Mapping.Direction
			));
		}

		if super::Mapping::SessionScope::Enum::From_Str(&Mapping.SessionScope)
			.is_none()
		{
			return Err(format!(
				"surface catalog: fact {} maps to scope {} outside the closed family",
				Fact.ID(),
				Mapping.SessionScope
			));
		}
	}

	for Category in Required {
		if !Catalog.Facts.iter().any(|Each| Each.Category() == *Category) {
			return Err(format!(
				"surface catalog: required shape category {} has no fact",
				Category.As_Str()
			));
		}
	}

	Ok(())
}

/// Proves the version-diff and overlay invariants.
pub fn Version_Overlay(
	Left: &super::TypeShape::ShapeFactCatalog,

	Right: &super::TypeShape::ShapeFactCatalog,

	Overlay: &super::TypeShape::CompatibilityOverlay,
) -> Result<(), String> {
	let Diff = super::TypeShape::Diff(Left, Right);

	if Overlay.Added != Diff.Added
		|| Overlay.Removed != Diff.Removed
		|| Overlay.Changed != Diff.Changed
	{
		return Err(String::from(
			"surface overlay: overlay rows do not match the typed catalog diff",
		));
	}

	if Overlay.Compatible != Overlay.Removed.is_empty() {
		return Err(String::from(
			"surface overlay: compatible must hold exactly when no shape was removed",
		));
	}

	if Overlay.From_Version.trim().is_empty()
		|| Overlay.To_Version.trim().is_empty()
	{
		return Err(String::from(
			"surface overlay: versions must not be empty",
		));
	}

	Ok(())
}

fn Unique_Count(Labels: Vec<&'static str>) -> usize {
	let mut Seen: Vec<&str> = Vec::new();

	for Label in Labels {
		if !Seen.contains(&Label) {
			Seen.push(Label);
		}
	}

	Seen.len()
}

use std::collections::BTreeSet;
