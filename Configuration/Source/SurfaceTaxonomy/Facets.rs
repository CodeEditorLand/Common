//! # SurfaceTaxonomy::Facets: Notice facet catalog linked by Contains/PartOf
//!
//! ## Contract
//!
//! - `NoticeFacet::Enum` is the closed facet catalog (25 facets): Identity,
//!   Facets, Metadata, Lifecycle, Observation, Security, Version, Presentation,
//!   TestEvidence, Delivery, Process, Composition, Knowledge, Buffer,
//!   Compatibility, Performance, Localization, Environment, Session, Audit,
//!   Feature, Conflict, Diagnostics, Extension, IdentityAccess. It is owned by
//!   `crate::Notice` and re-exported here.
//! - One canonical facet row: `Facet = Notice<FacetKind>` (owned by
//!   `crate::Notice`) with `Body: FacetRow::Struct { ID, Facet, Subject, Name,
//!   Value, Source, Provenance, Weight }`. `FacetDescriptor` is a compatibility
//!   alias to `Facet`; no parallel facet row struct exists.
//! - `Facets` is the typed collection `{ Rows: BBTreeMap<NoticeFacet::Enum, Facet> }`
//!   carried by Notice (`NoFacets` is the zero-sized default). Facets are linked
//!   to their subject by RelationKind::Contains; PartOf is the inverse view and
//!   both relation markers are core-owned in Surface::Graph; link aliases are
//!   `ContainsLink = Link<Contains>` / `PartOfLink = Link<PartOf>`.
//! - From_Descriptor_Row derives all 25 canonical Facet rows from one
//!   Common::Surface::Descriptor::Struct (no hand-maintained facet table);
//!   empty descriptor fields fall back to "None" so every facet value is typed
//!   and non-empty. Rows_From_Descriptors projects a row set; Links/PartOf_Links
//!   return Contains/PartOf links; Collection_From_Descriptor_Row builds the
//!   typed `Facets` collection.
//! - Validate/Rows check closed labels, non-empty values/source/provenance,
//!   positive weight and unique ids; Families() proves the catalog round-trips.
//! - MUST stay in-memory typed taxonomy over the single Schema/Instance/Notice
//!   primitive; never a second primitive or hand table.
//!
//! ## Limits
//!
//! - Facet projection only; core Notice Kind facet fields/PartOf marker are
//!   task-180/181 core-owned.

/// Closed Notice facet catalog owned by `crate::Notice` (25 variants + ALL/As_Str/From_Str/Relation/Inverse_Relation/Fields).
pub use crate::Notice::NoticeFacet;

/// Canonical core Facet row marker re-export (Notice::FacetKind).
pub use crate::Notice::FacetKind;

/// Re-export of the canonical facet aliases (all = `Facet = Notice<FacetKind>`)
/// and Contains/PartOf link aliases; closed facet family is `Body.Facet: NoticeFacet::Enum`.
pub use crate::Notice::{
	AuditFacet,
	BufferFacet,
	CompatibilityFacet,
	CompositionFacet,
	ConflictFacet,
	Contains,
	ContainsLink,
	DeliveryFacet,
	DiagnosticsFacet,
	EnvironmentFacet,
	ExtensionFacet,
	FacetsFacet,
	FeatureFacet,
	IdentityAccessFacet,
	IdentityFacet,
	KnowledgeFacet,
	LifecycleFacet,
	LocalizationFacet,
	MetadataFacet,
	ObservationFacet,
	PartOf,
	PartOfLink,
	PerformanceFacet,
	PresentationFacet,
	ProcessFacet,
	SecurityFacet,
	SessionFacet,
	TestEvidenceFacet,
	VersionFacet,
};

/// Every facet marker (Facet, Name) pair for exhaustiveness checks (derived from the closed enum).
pub fn Markers() -> Vec<(NoticeFacet::Enum, &'static str)> {
	NoticeFacet::Enum::ALL.iter().map(|Facet| (*Facet, Facet.As_Str())).collect()
}
/// Compatibility alias: the canonical facet row is `Facet = Notice<FacetKind>` with
/// `Body: FacetRow::Struct { ID, Facet, Subject, Name, Value, Source, Provenance, Weight }`.
pub type FacetDescriptor = crate::Notice::Facet;

/// Canonical FacetRow: re-export of the core Notice::FacetRow typed row (no parallel facet row).
pub use crate::Notice::FacetRow;

/// Canonical Facet: a typed Notice row (core Notice::Facet = Notice<FacetKind>), not a parallel facet type.
pub use crate::Notice::Facet;

/// Canonical typed Facets collection (core Notice::Facets { Rows: BBTreeMap<NoticeFacet::Enum, Facet> }).
pub use crate::Notice::Facets;

/// Canonical Facets collection alias (core Notice::FacetCollection = Facets).
pub type FacetsCollection = crate::Notice::FacetCollection;

fn Value_Of(Value:&str, Fallback:&str) -> String {
	match Value.trim().is_empty() {
		true => Fallback.to_string(),

		false => Value.to_string(),
	}
}

/// Derives every closed facet row from one canonical SurfaceDescriptor row.
pub fn From_Descriptor_Row(Row:&super::super::Surface::Descriptor::Struct) -> Vec<FacetDescriptor> {
	let Values:[(NoticeFacet::Enum, String); 25] = [
		(NoticeFacet::Enum::Identity, Value_Of(&Row.ID, "None")),
		(NoticeFacet::Enum::Facets, Value_Of(&Row.Family, "None")),
		(NoticeFacet::Enum::Metadata, Value_Of(&Row.TypeSignature, "None")),
		(NoticeFacet::Enum::Lifecycle, Row.State.As_Str().to_string()),
		(NoticeFacet::Enum::Observation, Value_Of(&Row.Tests, "None")),
		(NoticeFacet::Enum::Security, Value_Of(&Row.Guard, "None")),
		(NoticeFacet::Enum::Version, Value_Of(&Row.Provenance, "None")),
		(NoticeFacet::Enum::Presentation, Value_Of(&Row.Capability, "None")),
		(NoticeFacet::Enum::TestEvidence, Value_Of(&Row.Certificate, "None")),
		(NoticeFacet::Enum::Delivery, Value_Of(&Row.SessionScope, "None")),
		(NoticeFacet::Enum::Process, Value_Of(&Row.Owner, "None")),
		(NoticeFacet::Enum::Composition, format!("{}:{}", Row.Kind.As_Str(), Row.Pattern.As_Str())),
		(NoticeFacet::Enum::Knowledge, format!("{}/{}", Value_Of(&Row.Family, "None"), Value_Of(&Row.Shape, "None"))),
		(NoticeFacet::Enum::Buffer, format!("{}:{}", Value_Of(&Row.SessionScope, "None"), Row.Weight)),
		(NoticeFacet::Enum::Compatibility, format!("{}:{}", Value_Of(&Row.Tier, "None"), Value_Of(&Row.Capability, "None"))),
		(NoticeFacet::Enum::Performance, Row.Weight.to_string()),
		(NoticeFacet::Enum::Localization, Value_Of(&Row.Key, "None")),
		(NoticeFacet::Enum::Environment, Value_Of(&Row.Tier, "None")),
		(NoticeFacet::Enum::Session, Value_Of(&Row.SessionScope, "None")),
		(NoticeFacet::Enum::Audit, Value_Of(&Row.Certificate, "None")),
		(NoticeFacet::Enum::Feature, Value_Of(&Row.Capability, "None")),
		(NoticeFacet::Enum::Conflict, format!("{}:{}", Value_Of(&Row.EffectPolicy, "None"), Row.Implementation.As_Str())),
		(NoticeFacet::Enum::Diagnostics, format!("{}:{}", Row.State.As_Str(), Row.Verification.As_Str())),
		(NoticeFacet::Enum::Extension, format!("{}:{}", Value_Of(&Row.Shape, "None"), Value_Of(&Row.Capability, "None"))),
		(NoticeFacet::Enum::IdentityAccess, format!("{}:{}", Value_Of(&Row.Owner, "None"), Value_Of(&Row.Guard, "None"))),
	];

	Values
		.into_iter()
		.map(|(Kind, Value)| {
			let ID = format!("{}/{}", Row.ID, Kind.As_Str());
			let Body = crate::Notice::FacetRow::Struct {
				ID:ID.clone(),
				Facet:Kind,
				Subject:Row.ID.clone(),
				Name:Kind.As_Str().to_string(),
				Value,
				Source:Value_Of(&Row.Source, "None"),
				Provenance:Value_Of(&Row.Provenance, "None"),
				Weight:Row.Weight,
			};
			crate::Notice::Facet::From_Body(ID, Body)
		})
		.collect()
}

/// Projects a canonical descriptor row set into typed facet rows.
pub fn Rows_From_Descriptors(Rows:&[super::super::Surface::Descriptor::Struct]) -> Vec<FacetDescriptor> {
	let mut Out:Vec<FacetDescriptor> = Vec::new();

	for Row in Rows {
		Out.extend(From_Descriptor_Row(Row));
	}

	Out
}

/// Returns (Subject, FacetID, RelationKind) Contains links for graph projection.
pub fn Links(Rows:&[FacetDescriptor]) -> Vec<(String, String, super::super::Surface::Graph::RelationKind::Enum)> {
	Rows.iter().map(|Each| (Each.Body.Subject.clone(), Each.Body.ID.clone(), Each.Body.Facet.Relation())).collect()
}

/// Returns the inverse PartOf view: (FacetID, Subject, RelationKind::Contains).
pub fn PartOf_Links(Rows:&[FacetDescriptor]) -> Vec<(String, String, super::super::Surface::Graph::RelationKind::Enum)> {
	Rows.iter().map(|Each| (Each.Body.ID.clone(), Each.Body.Subject.clone(), Each.Body.Facet.Inverse_Relation())).collect()
}

/// Validates one canonical facet row against the closed family.
pub fn Validate(Row:&FacetDescriptor) -> Result<(), String> {
	let Body = &Row.Body;
	if Body.ID.trim().is_empty() || Body.Subject.trim().is_empty() {
		return Err(String::from("facet: id and subject must not be empty"));
	}
	if Body.Facet.As_Str().is_empty() || NoticeFacet::Enum::From_Str(Body.Facet.As_Str()) != Some(Body.Facet) {
		return Err(format!("facet {}: facet label is not closed", Body.ID));
	}
	if Body.Value.trim().is_empty() {
		return Err(format!("facet {}: value must not be empty", Body.ID));
	}
	if Body.Source.trim().is_empty() || Body.Provenance.trim().is_empty() {
		return Err(format!("facet {}: source and provenance must not be empty", Body.ID));
	}
	if Body.Weight == 0 {
		return Err(format!("facet {}: weight must be positive", Body.ID));
	}
	Row.Validate()
}
/// Validates every facet row and refuses duplicate ids.
pub fn Rows(Rows:&[FacetDescriptor]) -> Result<(), String> {
	let mut Seen:Vec<String> = Vec::new();

	for Row in Rows {
		Validate(Row)?;

		if Seen.contains(&Row.Body.ID) {
			return Err(format!("facet {}: duplicate facet id", Row.Body.ID));
		}

		Seen.push(Row.Body.ID.clone());
	}

	Ok(())
}

/// Proves the closed facet catalog is exhaustive and round-trips.
pub fn Families() -> Result<(), String> {
	let mut Seen:Vec<&'static str> = Vec::new();

	for Facet in NoticeFacet::Enum::ALL {
		if NoticeFacet::Enum::From_Str(Facet.As_Str()) != Some(*Facet) {
			return Err(format!("notice facet {} does not round-trip", Facet.As_Str()));
		}

		if Seen.contains(&Facet.As_Str()) {
			return Err(format!("notice facet {} is duplicated", Facet.As_Str()));
		}

		Seen.push(Facet.As_Str());

		if Facet.Fields().is_empty() {
			return Err(format!("notice facet {} declares no fields", Facet.As_Str()));
		}

		if !super::super::Surface::Graph::RelationKind::Enum::ALL.contains(&Facet.Relation()) {
			return Err(format!("notice facet {} maps outside RelationKind", Facet.As_Str()));
		}
	}

	let Markers = Markers();

	if Markers.len() != NoticeFacet::Enum::ALL.len() {
		return Err(format!(
			"notice facet markers {} != closed facets {}",
			Markers.len(),
			NoticeFacet::Enum::ALL.len()
		));
	}

	for (Facet, Name) in Markers {
		if Facet.As_Str() != Name {
			return Err(format!("notice facet marker name {} disagrees with {}", Name, Facet.As_Str()));
		}
	}

	Ok(())
}

/// Builds the canonical core Notice typed Facets collection from one canonical
/// SurfaceDescriptor row (all 25 canonical facet rows populated, None fallback).
pub fn Collection_From_Descriptor_Row(Row:&crate::Surface::Descriptor::Struct) -> crate::Notice::Facets {
	let mut Collection = crate::Notice::Facets::default();
	for Facet in From_Descriptor_Row(Row) {
		Collection.Insert(Facet);
	}
	Collection
}
