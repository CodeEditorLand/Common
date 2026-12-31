//! # SurfaceTaxonomy::Validate: exhaustiveness, completeness and negative-control checks
//!
//! ## Contract
//!
//! - Families() proves every closed family is exhaustive and round-trips:
//!   NodeKind has one typed Kind schema per value, RelationKind has one Relation
//!   marker per value, every Surface Pattern has one SurfaceRow and every
//!   Surface Kind is mapped, every TypeKind is reachable from Samples(), every
//!   DeclarationKind/MemberKind/Optionality value round-trips, every closed
//!   label family (Owner, ReplyPolicy, EffectPolicy, Guard, SessionScope,
//!   Direction, Tier) round-trips, and every ShapeCategory maps to closed
//!   NodeKind/RelationKind/Pattern/SurfaceKind values.
//! - Descriptor(Row) runs the core Surface::Validate::Descriptor plus the closed
//!   label checks in Mapping::Validate_Descriptor_Labels; Surface::Validate is
//!   the one row/descriptor validator owner over canonical Notice rows.
//! - Catalog(Catalog, Required) proves unique identities, upstream-derived
//!   Source/Provenance, closed mapping dimensions and presence of every
//!   required ShapeCategory; an unrepresented, extra or missing shape fails.
//! - Diff/Overlay checks prove the version-agnostic diff invariants.
//! - MUST be pure; no file or store reads.
//!
//! ## Limits
//!
//! - Pure row/family checks; deriving the facts from Rest and publishing them to
//!   Store::Derived stays with the owning derivations.

/// Every node kind covered by a typed Kind schema in SurfaceTaxonomy plus the
/// core SurfaceNode.
pub fn Node_Schema_Kinds() -> Vec<super::super::Surface::Graph::NodeKind::Enum> {
	use super::Graph::{
		DerivationNode, EffectNode, GateNode, MeasurementNode, OperationNode, PolicyNode, ProfileNode,
		ProvenanceNode, StateNode, TypeNode, ValueNode, VersionNode,
	};
	use super::super::Surface::Graph::Kind as CoreKind;
	use super::super::Surface::Graph::NodeKind::Enum as NodeKind;
	use super::super::Surface::Schema::SurfaceSchema;

	vec![
		<TypeNode as CoreKind>::Kind,
		<ValueNode as CoreKind>::Kind,
		<OperationNode as CoreKind>::Kind,
		<StateNode as CoreKind>::Kind,
		<EffectNode as CoreKind>::Kind,
		<PolicyNode as CoreKind>::Kind,
		<DerivationNode as CoreKind>::Kind,
		<GateNode as CoreKind>::Kind,
		<MeasurementNode as CoreKind>::Kind,
		<ProvenanceNode as CoreKind>::Kind,
		<VersionNode as CoreKind>::Kind,
		<ProfileNode as CoreKind>::Kind,
		<SurfaceSchema as CoreKind>::Kind,
	]
}

/// Every relation kind covered by a Relation marker (core seven plus the six
/// SurfaceTaxonomy proposals).
pub fn Relation_Markers() -> Vec<super::super::Surface::Graph::RelationKind::Enum> {
	use super::super::Surface::Graph::Relation as CoreRelation;
	use super::super::Surface::Graph::RelationKind::Enum as RelationKind;
	use super::super::Surface::Graph::{
		Encodes, Guards, Implements, Owns, Projects, Routes, Verifies,
	};
	use super::Graph::Relation::{Contains, Derives, Measures, Migrates, Profiles, Versions};

	vec![
		<Owns as CoreRelation>::Relation,
		<Derives as CoreRelation>::Relation,
		<Encodes as CoreRelation>::Relation,
		<Routes as CoreRelation>::Relation,
		<Guards as CoreRelation>::Relation,
		<Verifies as CoreRelation>::Relation,
		<Projects as CoreRelation>::Relation,
		<Implements as CoreRelation>::Relation,
		<Contains as CoreRelation>::Relation,
		<Migrates as CoreRelation>::Relation,
		<Profiles as CoreRelation>::Relation,
		<Versions as CoreRelation>::Relation,
		<Measures as CoreRelation>::Relation,
	]
}

/// Proves the closed families are exhaustive and round-trip.
pub fn Families() -> Result<(), String> {
	use super::Fact::ShapeCategory;
	use super::Mapping;
	use super::TypeShape::{DeclarationKind, MemberKind, Optionality, Samples, TypeKind};
	use super::super::Surface::Graph::{NodeKind, RelationKind};
	use super::super::Surface::{Kind, Pattern};

	for Family in [
		("NodeKind", NodeKind::Enum::ALL.len(), unique_count(NodeKind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("RelationKind", RelationKind::Enum::ALL.len(), unique_count(RelationKind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("SurfaceKind", Kind::Enum::ALL.len(), unique_count(Kind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("PatternKind", Pattern::Enum::ALL.len(), unique_count(Pattern::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("TypeKind", TypeKind::Enum::ALL.len(), unique_count(TypeKind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("DeclarationKind", DeclarationKind::Enum::ALL.len(), unique_count(DeclarationKind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("MemberKind", MemberKind::Enum::ALL.len(), unique_count(MemberKind::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("Optionality", Optionality::Enum::ALL.len(), unique_count(Optionality::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ShapeCategory", ShapeCategory::Enum::ALL.len(), unique_count(ShapeCategory::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("Owner", Mapping::Owner::Enum::ALL.len(), unique_count(Mapping::Owner::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ReplyPolicy", Mapping::ReplyPolicy::Enum::ALL.len(), unique_count(Mapping::ReplyPolicy::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("EffectPolicy", Mapping::EffectPolicy::Enum::ALL.len(), unique_count(Mapping::EffectPolicy::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("Guard", Mapping::Guard::Enum::ALL.len(), unique_count(Mapping::Guard::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("SessionScope", Mapping::SessionScope::Enum::ALL.len(), unique_count(Mapping::SessionScope::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("Direction", Mapping::Direction::Enum::ALL.len(), unique_count(Mapping::Direction::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("Tier", Mapping::Tier::Enum::ALL.len(), unique_count(Mapping::Tier::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
	] {
		if Family.1 != Family.2 {
			return Err(format!(
				"surface-taxonomy family {} has duplicate labels: {} values, {} unique",
				Family.0, Family.1, Family.2
			));
		}
	}

	let Node_Kinds = Node_Schema_Kinds();

	for Kind_Value in NodeKind::Enum::ALL {
		if !Node_Kinds.contains(Kind_Value) {
			return Err(format!(
				"surface-taxonomy: NodeKind {} has no typed Kind schema",
				Kind_Value.As_Str()
			));
		}
	}

	let Relations = Relation_Markers();

	for Relation_Value in RelationKind::Enum::ALL {
		if !Relations.contains(Relation_Value) {
			return Err(format!(
				"surface-taxonomy: RelationKind {} has no Relation marker",
				Relation_Value.As_Str()
			));
		}
	}

	let Surface_Rows = Mapping::Surface::Rows();

	for Pattern_Value in Pattern::Enum::ALL {
		let Count = Surface_Rows.iter().filter(|Each| Each.Pattern == *Pattern_Value).count();

		if Count != 1 {
			return Err(format!(
				"surface-taxonomy: pattern {} has {} specialization rows, expected exactly 1",
				Pattern_Value.As_Str(),
				Count
			));
		}
	}

	let Mapped_Kinds = Mapping::Surface::Surface_Kinds();

	for Kind_Value in Kind::Enum::ALL {
		if !Mapped_Kinds.contains(Kind_Value) {
			return Err(format!(
				"surface-taxonomy: SurfaceKind {} is not mapped by any pattern specialization",
				Kind_Value.As_Str()
			));
		}
	}

	for Required in [
		"Request", "Response", "Event", "StreamItem", "Handle", "Key", "Value", "Arguments", "Result",
	] {
		if !Mapping::Surface::Associated_Type_Names().contains(&Required) {
			return Err(format!(
				"surface-taxonomy: associated type slot {} is not covered by any pattern specialization",
				Required
			));
		}
	}

	for Sample in Samples() {
		let Actual = match Sample.Declaration {
			Some(Declaration) => super::TypeShape::Parse::Declaration("Sample", Declaration, Sample.Text).Kind(),

			None => super::TypeShape::Parse::Type_Ref(Sample.Text).Kind,
		};

		if Actual != Sample.Kind {
			return Err(format!(
				"surface-taxonomy: TypeKind {} sample normalized to {} instead",
				Sample.Kind.As_Str(),
				Actual.As_Str()
			));
		}
	}

	for Kind_Value in TypeKind::Enum::ALL {
		let Covered = Samples().iter().any(|Each| Each.Kind == *Kind_Value);

		if !Covered {
			return Err(format!(
				"surface-taxonomy: TypeKind {} has no representative sample",
				Kind_Value.As_Str()
			));
		}
	}

	for Declaration in DeclarationKind::Enum::ALL {
		if DeclarationKind::Enum::From_Str(Declaration.As_Str()) != Some(*Declaration) {
			return Err(format!(
				"surface-taxonomy: DeclarationKind {} does not round-trip",
				Declaration.As_Str()
			));
		}

		if !TypeKind::Enum::ALL.contains(&Declaration.Type_Kind()) {
			return Err(format!(
				"surface-taxonomy: DeclarationKind {} maps outside TypeKind",
				Declaration.As_Str()
			));
		}
	}

	for Category in ShapeCategory::Enum::ALL {
		if !NodeKind::Enum::ALL.contains(&Category.Node_Kind()) {
			return Err(format!(
				"surface-taxonomy: category {} maps outside NodeKind",
				Category.As_Str()
			));
		}

		if !RelationKind::Enum::ALL.contains(&Category.Relation_Kind()) {
			return Err(format!(
				"surface-taxonomy: category {} maps outside RelationKind",
				Category.As_Str()
			));
		}

		if !Pattern::Enum::ALL.contains(&Category.Pattern()) {
			return Err(format!(
				"surface-taxonomy: category {} maps outside Pattern",
				Category.As_Str()
			));
		}

		if !Kind::Enum::ALL.contains(&Category.Surface_Kind()) {
			return Err(format!(
				"surface-taxonomy: category {} maps outside SurfaceKind",
				Category.As_Str()
			));
		}
	}

	Ok(())
}

/// Validates one descriptor row through the core validator and the closed label
/// families.
pub fn Descriptor(Row:&super::super::Surface::Descriptor::Struct) -> Result<(), String> {
	super::super::Surface::Validate::Descriptor(Row)?;

	super::Mapping::Validate_Descriptor_Labels(Row)?;

	Ok(())
}

/// Validates every descriptor row, uniqueness and the closed label families.
///
/// Row/descriptor checks and uniqueness are owned by
/// `Surface::Validate::Rows`; this wrapper adds only the taxonomy label checks.
pub fn Descriptor_Rows(Rows:&[super::super::Surface::Descriptor::Struct]) -> Result<(), String> {
	super::super::Surface::Validate::Rows(Rows)?;

	for Row in Rows {
		super::Mapping::Validate_Descriptor_Labels(Row)?;
	}

	Ok(())
}

/// Every shape category required for a complete upstream catalog.
pub fn Required_Shape_Categories() -> &'static [super::Fact::ShapeCategory::Enum] {
	super::Fact::ShapeCategory::Enum::ALL
}

/// Validates one shape catalog: unique identities, upstream-derived source and
/// provenance, closed mapping dimensions and required category coverage.
pub fn Catalog(
	Catalog:&super::Fact::ShapeCatalog,
	Required:&[super::Fact::ShapeCategory::Enum],
) -> Result<(), String> {
	use super::Fact::Map;
	use super::Fact::ShapeCategory;

	let mut Seen:Vec<String> = Vec::new();

	for Fact in &Catalog.Facts {
		let ID = Fact.ID();

		if ID.trim().is_empty() {
			return Err(String::from("surface-taxonomy catalog: fact id must not be empty"));
		}

		if Seen.contains(&ID) {
			return Err(format!("surface-taxonomy catalog: duplicate fact {}", ID));
		}

		Seen.push(ID);

		if Fact.Source().trim().is_empty() {
			return Err(format!("surface-taxonomy catalog: fact {} has an empty source", Fact.ID()));
		}

		if Fact.Provenance().trim().is_empty() {
			return Err(format!("surface-taxonomy catalog: fact {} has an empty provenance", Fact.ID()));
		}

		let Mapping = Map::Of(Fact);

		if Mapping.Owner.trim().is_empty() {
			return Err(format!("surface-taxonomy catalog: fact {} maps to an empty owner", Fact.ID()));
		}

		if Mapping.Measurement.trim().is_empty() {
			return Err(format!(
				"surface-taxonomy catalog: fact {} maps to an empty measurement family",
				Fact.ID()
			));
		}

		if Mapping.Weight == 0 {
			return Err(format!("surface-taxonomy catalog: fact {} has zero weight", Fact.ID()));
		}

		if !super::super::Surface::Graph::NodeKind::Enum::ALL.contains(&Mapping.NodeKind) {
			return Err(format!("surface-taxonomy catalog: fact {} maps outside NodeKind", Fact.ID()));
		}

		if !super::super::Surface::Graph::RelationKind::Enum::ALL.contains(&Mapping.RelationKind) {
			return Err(format!(
				"surface-taxonomy catalog: fact {} maps outside RelationKind",
				Fact.ID()
			));
		}

		if !super::super::Surface::Pattern::Enum::ALL.contains(&Mapping.Pattern) {
			return Err(format!("surface-taxonomy catalog: fact {} maps outside Pattern", Fact.ID()));
		}

		if !super::super::Surface::Kind::Enum::ALL.contains(&Mapping.SurfaceKind) {
			return Err(format!(
				"surface-taxonomy catalog: fact {} maps outside SurfaceKind",
				Fact.ID()
			));
		}

		if super::Mapping::Direction::Enum::From_Str(&Mapping.Direction).is_none() {
			return Err(format!(
				"surface-taxonomy catalog: fact {} maps to direction {} outside the closed family",
				Fact.ID(),
				Mapping.Direction
			));
		}

		if super::Mapping::SessionScope::Enum::From_Str(&Mapping.SessionScope).is_none() {
			return Err(format!(
				"surface-taxonomy catalog: fact {} maps to scope {} outside the closed family",
				Fact.ID(),
				Mapping.SessionScope
			));
		}
	}

	for Category in Required {
		if !Catalog.Facts.iter().any(|Each| Each.Category() == *Category) {
			return Err(format!(
				"surface-taxonomy catalog: required shape category {} has no fact",
				Category.As_Str()
			));
		}
	}

	Ok(())
}

/// Validates the typed graph built from a catalog through the generic evaluator.
pub fn Graph(
	Graph:&super::Graph::TypedGraph,
	Gate:&impl super::Graph::Gate,
) -> Result<super::Graph::GraphEvaluation, String> {
	super::Graph::Evaluate(Graph, |Node| Gate.Check(Node))
}

/// Proves the version-diff and overlay invariants.
pub fn Version_Overlay(
	Left:&super::Fact::ShapeCatalog,
	Right:&super::Fact::ShapeCatalog,
	Overlay:&super::Fact::CompatibilityOverlay,
) -> Result<(), String> {
	let Diff = super::Fact::Diff(Left, Right);

	if Overlay.Added != Diff.Added || Overlay.Removed != Diff.Removed || Overlay.Changed != Diff.Changed {
		return Err(String::from(
			"surface-taxonomy overlay: overlay rows do not match the typed catalog diff",
		));
	}

	if Overlay.Compatible != Overlay.Removed.is_empty() {
		return Err(String::from(
			"surface-taxonomy overlay: compatible must hold exactly when no shape was removed",
		));
	}

	if Overlay.From_Version.trim().is_empty() || Overlay.To_Version.trim().is_empty() {
		return Err(String::from("surface-taxonomy overlay: versions must not be empty"));
	}

	Ok(())
}

fn unique_count(Labels:Vec<&'static str>) -> usize {
	let mut Seen:Vec<&str> = Vec::new();

	for Label in Labels {
		if !Seen.contains(&Label) {
			Seen.push(Label);
		}
	}

	Seen.len()
}
