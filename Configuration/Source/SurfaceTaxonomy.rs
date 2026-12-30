//! # Common::SurfaceTaxonomy: the complete Surface-adjacent type taxonomy and shape graph
//!
//! ## Naming (user decision)
//!
//! Two names: Schema (one trait: associated Row/Policy/Provenance/Kind plus
//! Columns/ALL/COUNT/Visitors; the generated knowable category) and
//! Instance<S: Schema> (one runtime wrapper carrying row/policy/provenance; the
//! single generic primitive). Kind is the enum/associated const inside Schema;
//! Fact/Row/Node/Edge/Catalog/Knowledge/Graph are aliases/views/methods over
//! Instance<S> or S::Row (ShapeCatalog is the catalog of typed facts); Role,
//! Specialization, Node, Hole, Cell and Contract are compatibility aliases
//! only. One trait, one struct, one operation set (Describe/Validate/Transform/
//! Verify/Measure/Project), one gate; schemas/rows/ALL/COUNT/visitors are
//! generated from VS Code facts.
//!
//! ## Decision (type graph)
//!
//! The universal typed contract/relation graph primitive is
//! Common::Surface::Graph: Node<K: Kind>/Contract<K>, Edge<R: Relation>/
//! ContractEdge<R>, Graph<K, R> with closed NodeKind (Type, Value, Operation,
//! State, Effect, Policy, Derivation, Gate, Measurement, Provenance, Version,
//! Profile, SurfaceBoundary) and RelationKind (Owns, Derives, Encodes, Routes,
//! Guards, Verifies, Projects, Implements, Contains, Migrates, Profiles,
//! Versions, Measures). Surface<P: SurfacePattern> / Bridge<P: CommunicationPattern>
//! / Descriptor::Struct (SurfaceDescriptor = SurfaceUnit = FunctionalityUnit)
//! are specializations of the same primitive: SurfaceNode implements Kind with
//! Row = Descriptor::Struct, and Surface<P>/Bridge<P>::Contract() return the
//! typed node.
//!
//! This module is the taxonomy owner around that primitive (the core files are
//! owned by task-29): it adds the normalized TypeShape/TypeRef model, the closed
//! descriptor label families, the per-pattern Surface specialization map, typed
//! shape facts and the ShapeCatalog, typed Kind/Relation specializations for
//! every closed value, the heterogeneous TypedGraph container over core
//! Node<K>/Edge<R>, the Schema extension and generic Describe/Validate/
//! Transform/Verify/Measure/Project/Compose/Evaluate operations, and the
//! exhaustiveness validator with negative controls.
//!
//! ## Reconciled existing owners
//!
//! - Core Surface: Kind::Enum (12 surface kinds), Pattern::Enum (14 patterns),
//!   Descriptor::Struct (30 fields), State::{Lifecycle, Implementation,
//!   Verification}, Measurement::Struct, Runtime::{Surface, Bridge, Codec,
//!   JsonCodec, OwnerGate, FixedOwnerGate, Router, DescriptorRouter,
//!   EffectLedger, MemoryEffectLedger, Gate, DescriptorGate, Diagnostics},
//!   Closure::{Describe, Plan, Conform, Operation, Project, Report}.
//! - Upstream facts: Rest Schema::Types (vscode.d.ts declarations: interfaces,
//!   classes, enums, aliases, events, namespaces, variables, functions),
//!   Schema::Protocol::Shape (MainThread shapes and Host_Method signatures),
//!   Schema::Shape (language-feature interfaces/methods), Store::Upstream
//!   (VSCodeAPI, VSCodeProtocol, VSCodeDTSSurface, Contribution, EffectClaim,
//!   FactSnapshot), Store::Derived (SurfaceDescriptor, MainThreadProtocol,
//!   Surface, FeatureGraph), Maintain ContributionGraph COUNTS (commands 3253,
//!   context keys 1281, menus 1423, keybindings 335, extension points 57,
//!   configurations 1179, views 10, view containers 8, API proposals 193,
//!   activation events 673, languages 74, grammars 89, themes 24, extensions 96,
//!   workbench modules 6138, profiles 96) and VSCodeAPI generated rows (123
//!   declared API signatures).
//! - Adjacent owners: Hosted::Boundary/Contract::CrossLanguage codecs,
//!   Hosted::Time::Scope, Hosted::Registration::Broker/Hosted::Object::Registry,
//!   Hosted::EffectClaims, Ownership/DecisionPolicy/FeatureCore/Tier,
//!   Maintain DeriveTransport SurfaceDescriptor projection and CodegenTransport
//!   projections, Rest Fact::Upstream::Compatibility (Node<UpstreamNode>).
//!
//! ## Limits
//!
//! - In-memory typed rows and pure checks; row derivation stays in Rest/
//!   DeriveTransport and redb publishing stays in Store::Derived/CodegenTransport.

pub mod Fact;

pub mod Graph;

pub mod Mapping;

pub mod TypeShape;

pub mod Validate;

#[cfg(test)]
#[path = "SurfaceTaxonomy/Test.rs"]
mod Test;

pub use Fact::{
	BuildProfileShapeFact,
	CommandFact,
	CompatibilityOverlay,
	ContextKeyFact,
	ContributionFact,
	DeclarationFact,
	DerivationFact,
	EffectFact,
	EventFact,
	HandleFact,
	ObjectFact,
	ProtocolMethodFact,
	ProtocolShapeFact,
	ProviderFact,
	ShapeCatalog,
	ShapeCategory,
	ShapeDiff,
	ShapeFact,
	ShapeMapping,
	StateFact,
	VersionShapeFact,
	WireFact,
};
pub use Graph::{
	Cell,
	Contract,
	ContractEdge,
	DescriptorTransform,
	Gate,
	GateRow,
	Graph as TypedGraphAlias,
	Instance,
	GraphEvaluation,
	MeasurementRow,
	PolicyRow,
	ProvenanceRow,
	Role,
	Schema,
	Specialization,
	TaxonomyGate,
	TypedEdge,
	TypedGraph,
	TypedNode,
};
pub use Mapping::{
	Direction,
	EffectPolicy,
	Guard,
	Owner,
	ReplyPolicy,
	SessionScope,
	SurfaceRow,
	Tier,
};
pub use TypeShape::{
	CancellationTokenType,
	DeclarationKind,
	DisposableType,
	EventType,
	GenericBinding,
	MemberKind,
	Namespace,
	Optionality,
	Overload,
	Sample,
	ThenableType,
	TypeArgument,
	TypeKind,
	TypeMember,
	TypeParameter,
	TypeRef,
	TypeShape as TypeShapeStruct,
	TypeSignature,
	UnionCase,
	URIType,
	BytesType,
};
