//! # SurfaceTaxonomy::Facets: Notice facet catalog linked by Contains/PartOf
//!
//! ## Contract
//!
//! - NoticeFacet::Enum is the closed facet catalog (25 facets): Identity,
//!   Facets, Metadata, Lifecycle, Observation, Security, Version, Presentation,
//!   TestEvidence, Delivery, Process, Composition, Knowledge, Buffer,
//!   Compatibility, Performance, Localization, Environment, Session, Audit,
//!   Feature, Conflict, Diagnostics, Extension, IdentityAccess.
//! - Each facet has a *FacetKind marker implementing FacetKind (Facet/Name), a
//!   canonical field list, and FacetRow::Struct = FacetDescriptor (typed ID,
//!   Facet, Subject, Value, Source, Provenance, Weight). Facets are Notice
//!   aliases linked to their subject by RelationKind::Contains; PartOf is the
//!   inverse view and both relation markers are core-owned in Surface::Graph.
//! - From_Descriptor_Row derives all 25 facets from one canonical
//!   Common::Surface::Descriptor::Struct (no hand-maintained facet table);
//!   empty descriptor fields fall back to "None" so every facet value is typed
//!   and non-empty. Rows_From_Descriptors projects a row set; Links/PartOf_Links
//!   return Contains links (Subject -> Facet and inverse).
//! - Validate/Rows check closed labels, non-empty values/source/provenance,
//!   positive weight and unique ids; Families() proves the catalog round-trips
//!   and every marker matches its enum.
//! - MUST stay in-memory typed taxonomy over the single Schema/Instance/Notice
//!   primitive; never a second primitive or hand table.
//!
//! ## Limits
//!
//! - Facet projection only; core Notice Kind facet fields/PartOf marker are
//!   task-180/181 core-owned.

/// Closed Notice facet catalog.
pub mod NoticeFacet {
	/// One Notice facet.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		Identity,
		Facets,
		Metadata,
		Lifecycle,
		Observation,
		Security,
		Version,
		Presentation,
		TestEvidence,
		Delivery,
		Process,
		Composition,
		Knowledge,
		Buffer,
		Compatibility,
		Performance,
		Localization,
		Environment,
		Session,
		Audit,
		Feature,
		Conflict,
		Diagnostics,
		Extension,
		IdentityAccess,
	}
	impl Enum {
		/// Every facet in stable order.
		pub const ALL:&[Enum] = &[
			Enum::Identity,
			Enum::Facets,
			Enum::Metadata,
			Enum::Lifecycle,
			Enum::Observation,
			Enum::Security,
			Enum::Version,
			Enum::Presentation,
			Enum::TestEvidence,
			Enum::Delivery,
			Enum::Process,
			Enum::Composition,
			Enum::Knowledge,
			Enum::Buffer,
			Enum::Compatibility,
			Enum::Performance,
			Enum::Localization,
			Enum::Environment,
			Enum::Session,
			Enum::Audit,
			Enum::Feature,
			Enum::Conflict,
			Enum::Diagnostics,
			Enum::Extension,
			Enum::IdentityAccess,
		];
		/// Canonical facet label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Identity => "Identity",
				Enum::Facets => "Facets",
				Enum::Metadata => "Metadata",
				Enum::Lifecycle => "Lifecycle",
				Enum::Observation => "Observation",
				Enum::Security => "Security",
				Enum::Version => "Version",
				Enum::Presentation => "Presentation",
				Enum::TestEvidence => "TestEvidence",
				Enum::Delivery => "Delivery",
				Enum::Process => "Process",
				Enum::Composition => "Composition",
				Enum::Knowledge => "Knowledge",
				Enum::Buffer => "Buffer",
				Enum::Compatibility => "Compatibility",
				Enum::Performance => "Performance",
				Enum::Localization => "Localization",
				Enum::Environment => "Environment",
				Enum::Session => "Session",
				Enum::Audit => "Audit",
				Enum::Feature => "Feature",
				Enum::Conflict => "Conflict",
				Enum::Diagnostics => "Diagnostics",
				Enum::Extension => "Extension",
				Enum::IdentityAccess => "IdentityAccess",
			}
		}
		/// Parses the canonical facet label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
		/// The universal relation linking a subject Notice to this facet.
		pub const fn Relation(self) -> super::super::super::Surface::Graph::RelationKind::Enum {
			super::super::super::Surface::Graph::RelationKind::Enum::Contains
		}
		/// The inverse PartOf relation linking this facet to its subject Notice.
		pub const fn Inverse_Relation(self) -> super::super::super::Surface::Graph::RelationKind::Enum {
			super::super::super::Surface::Graph::RelationKind::Enum::PartOf
		}
		/// The canonical field names of this facet.
		pub const fn Fields(self) -> &'static [&'static str] {
			match self {
				Enum::Identity => &["Identity", "Id", "Key", "Ref", "Alias", "Hash", "Version", "Tags"],
				Enum::Facets => &["Facets", "Facet", "Kind", "Subject", "Value"],
				Enum::Metadata => &["Metadata", "TypeSignature", "Shape", "Member", "Family"],
				Enum::Lifecycle => &["Lifecycle", "State", "Implementation", "Verification"],
				Enum::Observation => &["Observation", "Tests", "Probe", "Measurement"],
				Enum::Security => &["Security", "Guard", "OwnerGate", "Authority"],
				Enum::Version => &["Version", "Provenance", "Upstream", "Digest", "Certificate"],
				Enum::Presentation => &["Presentation", "Capability", "Tier", "Label", "Display"],
				Enum::TestEvidence => &["TestEvidence", "Tests", "Certificate", "Verification"],
				Enum::Delivery => &["Delivery", "SessionScope", "Direction", "ReplyPolicy", "Wire"],
				Enum::Process => &["Process", "Owner", "Host", "Platform", "Profile"],
				Enum::Composition => &["Composition", "Members", "Schemas", "Shard", "Union", "Join", "Merge", "Product", "Sum", "Tuple", "Record", "HList", "Contains", "PartOf", "Graph"],
				Enum::Knowledge => &["Knowledge", "Schema", "Version", "Profile", "Shard", "Provenance", "Measurement", "Instances", "Coverage", "Index", "Catalog", "Buffer", "Graph"],
				Enum::Buffer => &["Buffer", "Backing", "Layout", "Policy", "Codec", "Version", "Measurement", "Cursor", "Capability", "Capacity", "Window", "Ring", "Slice", "Stream", "Shard"],
				Enum::Compatibility => &["Compatibility", "VersionRange", "Overlay", "Diff", "Migration", "Deprecation", "Rename", "Alias", "Fallback", "Decision"],
				Enum::Performance => &["Performance", "Latency", "Throughput", "Cost", "Budget", "Size", "Complexity", "Weight", "Risk", "SupportScore", "Coverage", "Capacity", "Memory", "CPU", "Concurrency"],
				Enum::Localization => &["Localization", "Locale", "Language", "Timezone", "NLS", "MessageCatalog", "Translations", "Direction"],
				Enum::Environment => &["Environment", "Platform", "Architecture", "Target", "Variant", "Profile", "Flavor", "Host", "OS", "Toolchain", "Configuration", "Secrets"],
				Enum::Session => &["Session", "Scope", "Correlation", "Trace", "Causation", "Sequence", "Lease", "Generation", "Fence", "Cancellation", "Deadline"],
				Enum::Audit => &["Audit", "History", "Lineage", "Parent", "DerivedFrom", "Commit", "Timestamp", "Actor", "Action", "Result", "Evidence", "Signature"],
				Enum::Feature => &["Feature", "Capability", "Flag", "Tier", "Profile", "Variant", "Strategy", "Implementation", "Availability", "Gate"],
				Enum::Conflict => &["Conflict", "Resolution", "Collision", "Override", "Merge", "Precedence", "Winner", "Loser", "Refusal", "Fallback"],
				Enum::Diagnostics => &["Diagnostics", "ErrorTaxonomy", "DiagnosticCode", "MessageCatalog", "Refusal", "BoundaryError", "Limit", "Violation", "Warning", "Error", "Recovery"],
				Enum::Extension => &["Extension", "ExtensionManifest", "ExtensionCompatibility", "Proposal", "Grant", "Trust", "Signature", "VSIX", "Engine", "Dependency"],
				Enum::IdentityAccess => &["IdentityAccess", "Identity", "Id", "Key", "Ref", "Alias", "Hash", "Version", "Tags", "Principal", "Tenant", "Workspace", "Session"],
			}
		}
	}
	impl Default for Enum {
		fn default() -> Self { Enum::Identity }
	}
}

/// Facet kind marker trait: every *FacetKind marker names one closed facet.
pub trait FacetKind {
	/// Closed facet of this marker.
	const Facet:NoticeFacet::Enum;
	/// Canonical facet name.
	const Name:&'static str;
}

/// Re-export of the canonical core Notice facet markers, facet Notice aliases
/// and Contains/PartOf link aliases (no duplicate facet marker structs).
pub use crate::Notice::{
	AuditFacet,
	AuditFacetKind,
	BufferFacet,
	BufferFacetKind,
	CompatibilityFacet,
	CompatibilityFacetKind,
	CompositionFacet,
	CompositionFacetKind,
	ConflictFacet,
	ConflictFacetKind,
	Contains,
	ContainsLink,
	DeliveryFacet,
	DeliveryFacetKind,
	DiagnosticsFacet,
	DiagnosticsFacetKind,
	EnvironmentFacet,
	EnvironmentFacetKind,
	ExtensionFacet,
	ExtensionFacetKind,
	FacetsFacet,
	FacetsFacetKind,
	FeatureFacet,
	FeatureFacetKind,
	IdentityAccessFacet,
	IdentityAccessFacetKind,
	IdentityFacet,
	IdentityFacetKind,
	KnowledgeFacet,
	KnowledgeFacetKind,
	LifecycleFacet,
	LifecycleFacetKind,
	LocalizationFacet,
	LocalizationFacetKind,
	MetadataFacet,
	MetadataFacetKind,
	ObservationFacet,
	ObservationFacetKind,
	PartOf,
	PartOfLink,
	PerformanceFacet,
	PerformanceFacetKind,
	PresentationFacet,
	PresentationFacetKind,
	ProcessFacet,
	ProcessFacetKind,
	SecurityFacet,
	SecurityFacetKind,
	SessionFacet,
	SessionFacetKind,
	TestEvidenceFacet,
	TestEvidenceFacetKind,
	VersionFacet,
	VersionFacetKind,
};

macro_rules! Facet_Marker_Impl {
	($Marker:ty, $Facet:ident, $Name:expr) => {
		impl FacetKind for $Marker {
			const Facet:NoticeFacet::Enum = NoticeFacet::Enum::$Facet;
			const Name:&'static str = $Name;
		}
	};
}

Facet_Marker_Impl!(IdentityFacetKind, Identity, "Identity");
Facet_Marker_Impl!(FacetsFacetKind, Facets, "Facets");
Facet_Marker_Impl!(MetadataFacetKind, Metadata, "Metadata");
Facet_Marker_Impl!(LifecycleFacetKind, Lifecycle, "Lifecycle");
Facet_Marker_Impl!(ObservationFacetKind, Observation, "Observation");
Facet_Marker_Impl!(SecurityFacetKind, Security, "Security");
Facet_Marker_Impl!(VersionFacetKind, Version, "Version");
Facet_Marker_Impl!(PresentationFacetKind, Presentation, "Presentation");
Facet_Marker_Impl!(TestEvidenceFacetKind, TestEvidence, "TestEvidence");
Facet_Marker_Impl!(DeliveryFacetKind, Delivery, "Delivery");
Facet_Marker_Impl!(ProcessFacetKind, Process, "Process");
Facet_Marker_Impl!(CompositionFacetKind, Composition, "Composition");
Facet_Marker_Impl!(KnowledgeFacetKind, Knowledge, "Knowledge");
Facet_Marker_Impl!(BufferFacetKind, Buffer, "Buffer");
Facet_Marker_Impl!(CompatibilityFacetKind, Compatibility, "Compatibility");
Facet_Marker_Impl!(PerformanceFacetKind, Performance, "Performance");
Facet_Marker_Impl!(LocalizationFacetKind, Localization, "Localization");
Facet_Marker_Impl!(EnvironmentFacetKind, Environment, "Environment");
Facet_Marker_Impl!(SessionFacetKind, Session, "Session");
Facet_Marker_Impl!(AuditFacetKind, Audit, "Audit");
Facet_Marker_Impl!(FeatureFacetKind, Feature, "Feature");
Facet_Marker_Impl!(ConflictFacetKind, Conflict, "Conflict");
Facet_Marker_Impl!(DiagnosticsFacetKind, Diagnostics, "Diagnostics");
Facet_Marker_Impl!(ExtensionFacetKind, Extension, "Extension");
Facet_Marker_Impl!(IdentityAccessFacetKind, IdentityAccess, "IdentityAccess");

/// Every facet marker (Facet, Name) pair for exhaustiveness checks.
pub fn Markers() -> Vec<(NoticeFacet::Enum, &'static str)> {
	vec![
		(<IdentityFacetKind as FacetKind>::Facet, <IdentityFacetKind as FacetKind>::Name),
		(<FacetsFacetKind as FacetKind>::Facet, <FacetsFacetKind as FacetKind>::Name),
		(<MetadataFacetKind as FacetKind>::Facet, <MetadataFacetKind as FacetKind>::Name),
		(<LifecycleFacetKind as FacetKind>::Facet, <LifecycleFacetKind as FacetKind>::Name),
		(<ObservationFacetKind as FacetKind>::Facet, <ObservationFacetKind as FacetKind>::Name),
		(<SecurityFacetKind as FacetKind>::Facet, <SecurityFacetKind as FacetKind>::Name),
		(<VersionFacetKind as FacetKind>::Facet, <VersionFacetKind as FacetKind>::Name),
		(<PresentationFacetKind as FacetKind>::Facet, <PresentationFacetKind as FacetKind>::Name),
		(<TestEvidenceFacetKind as FacetKind>::Facet, <TestEvidenceFacetKind as FacetKind>::Name),
		(<DeliveryFacetKind as FacetKind>::Facet, <DeliveryFacetKind as FacetKind>::Name),
		(<ProcessFacetKind as FacetKind>::Facet, <ProcessFacetKind as FacetKind>::Name),
		(<CompositionFacetKind as FacetKind>::Facet, <CompositionFacetKind as FacetKind>::Name),
		(<KnowledgeFacetKind as FacetKind>::Facet, <KnowledgeFacetKind as FacetKind>::Name),
		(<BufferFacetKind as FacetKind>::Facet, <BufferFacetKind as FacetKind>::Name),
		(<CompatibilityFacetKind as FacetKind>::Facet, <CompatibilityFacetKind as FacetKind>::Name),
		(<PerformanceFacetKind as FacetKind>::Facet, <PerformanceFacetKind as FacetKind>::Name),
		(<LocalizationFacetKind as FacetKind>::Facet, <LocalizationFacetKind as FacetKind>::Name),
		(<EnvironmentFacetKind as FacetKind>::Facet, <EnvironmentFacetKind as FacetKind>::Name),
		(<SessionFacetKind as FacetKind>::Facet, <SessionFacetKind as FacetKind>::Name),
		(<AuditFacetKind as FacetKind>::Facet, <AuditFacetKind as FacetKind>::Name),
		(<FeatureFacetKind as FacetKind>::Facet, <FeatureFacetKind as FacetKind>::Name),
		(<ConflictFacetKind as FacetKind>::Facet, <ConflictFacetKind as FacetKind>::Name),
		(<DiagnosticsFacetKind as FacetKind>::Facet, <DiagnosticsFacetKind as FacetKind>::Name),
		(<ExtensionFacetKind as FacetKind>::Facet, <ExtensionFacetKind as FacetKind>::Name),
		(<IdentityAccessFacetKind as FacetKind>::Facet, <IdentityAccessFacetKind as FacetKind>::Name),
	]
}

/// One typed Notice facet row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FacetDescriptor {
	/// Stable facet identity (Subject/Facet).
	pub ID:String,
	/// Closed facet family.
	pub Facet:NoticeFacet::Enum,
	/// Subject Notice identity.
	pub Subject:String,
	/// Facet value (typed text from the canonical row).
	pub Value:String,
	/// Upstream/derived source.
	pub Source:String,
	/// Provenance label.
	pub Provenance:String,
	/// Portable weight.
	pub Weight:u32,
}

/// FacetRow::Struct compatibility alias for FacetDescriptor.
pub mod FacetRow {
	/// One typed facet row.
	pub type Struct = super::FacetDescriptor;
}

/// Canonical Facet: a typed Notice row (core Notice::FacetsFacet), not a
/// parallel facet type.
pub use crate::Notice::FacetsFacet as Facet;

/// Canonical Facets: the typed collection carried by Notice.
pub type FacetsCollection = crate::Notice::Facets;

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
		.map(|(Facet, Value)| FacetDescriptor {
			ID:format!("{}/{}", Row.ID, Facet.As_Str()),
			Facet,
			Subject:Row.ID.clone(),
			Value,
			Source:Value_Of(&Row.Source, "None"),
			Provenance:Value_Of(&Row.Provenance, "None"),
			Weight:Row.Weight,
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
	Rows.iter().map(|Each| (Each.Subject.clone(), Each.ID.clone(), Each.Facet.Relation())).collect()
}

/// Returns the inverse PartOf view: (FacetID, Subject, RelationKind::Contains).
pub fn PartOf_Links(Rows:&[FacetDescriptor]) -> Vec<(String, String, super::super::Surface::Graph::RelationKind::Enum)> {
	Rows.iter().map(|Each| (Each.ID.clone(), Each.Subject.clone(), Each.Facet.Inverse_Relation())).collect()
}

/// Validates one facet row against the closed family.
pub fn Validate(Row:&FacetDescriptor) -> Result<(), String> {
	if Row.ID.trim().is_empty() || Row.Subject.trim().is_empty() {
		return Err(String::from("facet: id and subject must not be empty"));
	}

	if Row.Facet.As_Str().is_empty() || NoticeFacet::Enum::From_Str(Row.Facet.As_Str()) != Some(Row.Facet) {
		return Err(format!("facet {}: facet label is not closed", Row.ID));
	}

	if Row.Value.trim().is_empty() {
		return Err(format!("facet {}: value must not be empty", Row.ID));
	}

	if Row.Source.trim().is_empty() || Row.Provenance.trim().is_empty() {
		return Err(format!("facet {}: source and provenance must not be empty", Row.ID));
	}

	if Row.Weight == 0 {
		return Err(format!("facet {}: weight must be positive", Row.ID));
	}

	Ok(())
}

/// Validates every facet row and refuses duplicate ids.
pub fn Rows(Rows:&[FacetDescriptor]) -> Result<(), String> {
	let mut Seen:Vec<String> = Vec::new();

	for Row in Rows {
		Validate(Row)?;

		if Seen.contains(&Row.ID) {
			return Err(format!("facet {}: duplicate facet id", Row.ID));
		}

		Seen.push(Row.ID.clone());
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

/// Builds the canonical core Notice Facets collection from one canonical
/// SurfaceDescriptor row (all 25 typed facet slots populated, None fallback).
pub fn Collection_From_Descriptor_Row(Row:&super::super::super::Surface::Descriptor::Struct) -> crate::Notice::Facets {
	let V = |Value:&str, Fallback:&str| -> String { Value_Of(Value, Fallback) };

	crate::Notice::Facets {
		Identity:V(&Row.ID, "None"),
		Facets:V(&Row.Family, "None"),
		Metadata:V(&Row.TypeSignature, "None"),
		Lifecycle:Row.State.As_Str().to_string(),
		Observation:V(&Row.Tests, "None"),
		Security:V(&Row.Guard, "None"),
		Version:V(&Row.Provenance, "None"),
		Presentation:V(&Row.Capability, "None"),
		Test_Evidence:V(&Row.Certificate, "None"),
		Delivery:V(&Row.SessionScope, "None"),
		Process:V(&Row.Owner, "None"),
		Composition:format!("{}:{}", Row.Kind.As_Str(), Row.Pattern.As_Str()),
		Knowledge:format!("{}/{}", V(&Row.Family, "None"), V(&Row.Shape, "None")),
		Buffer:format!("{}:{}", V(&Row.SessionScope, "None"), Row.Weight),
		Compatibility:format!("{}:{}", V(&Row.Tier, "None"), V(&Row.Capability, "None")),
		Performance:Row.Weight.to_string(),
		Localization:V(&Row.Key, "None"),
		Environment:V(&Row.Tier, "None"),
		Session:V(&Row.SessionScope, "None"),
		Audit:V(&Row.Certificate, "None"),
		Feature:V(&Row.Capability, "None"),
		Conflict:format!("{}:{}", V(&Row.EffectPolicy, "None"), Row.Implementation.As_Str()),
		Diagnostics:format!("{}:{}", Row.State.As_Str(), Row.Verification.As_Str()),
		Extension:format!("{}:{}", V(&Row.Shape, "None"), V(&Row.Capability, "None")),
		Identity_Access:format!("{}:{}", V(&Row.Owner, "None"), V(&Row.Guard, "None")),
	}
}