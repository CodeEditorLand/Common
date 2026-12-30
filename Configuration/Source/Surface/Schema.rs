//! # Surface::Schema: the schema-parameterized Node<S: Schema>/Cell<S>/Hole<S> primitive
//!
//! ## Contract
//!
//! - `Schema: Graph::Kind` is the one generated schema trait: it adds the
//!   associated `Policy` and `Provenance` row types, the schema `Name`, the
//!   declared `Columns`/`Visitors`, `All`/`Count` row accessors and the default
//!   `Validate` hook. Every concrete typed node is an alias/instance:
//!   `SurfaceDescriptorNode = Node<SurfaceSchema>`, `TypeShapeNode =
//!   Node<TypeShapeSchema>`, `GapNode = Node<GapSchema>`, `RelationEdge =
//!   Edge<RelationSchema>`, `Node<S> = Cell<S> = Hole<S> = Graph::Node<S>`.
//! - `Contract` is the one generic operation trait: `Describe`, `Validate`,
//!   `Transform`, `Verify`, `Measure`, `Project`; implemented for every
//!   `Node<S: Schema>` and for the `Surface<P>`/`Bridge<P>` specialization.
//! - `SurfaceSchema` is the canonical surface descriptor schema (Row =
//!   `Descriptor::Struct`, Policy = `Policy::Struct`, Provenance =
//!   `Provenance::Struct`, Kind = `NodeKind::SurfaceBoundary`, Columns = the 29
//!   descriptor columns). `TypeShapeSchema`, `GapSchema` and `RelationSchema`
//!   are the companion schema instances.
//! - `Schema_Node!` and `Schema_Node_Generated!` are the procedural declaration
//!   macros: a generated projection declares one marker + typed row alias and
//!   the macro emits the `Kind`/`Schema` impls, `ALL`/`COUNT`/`Columns`/
//!   `Visitors`/`Validate` hooks; no per-kind hand table is written.
//! - `MUST` stay typed: `Schema::Row` is a concrete typed row, never an untyped
//!   property bag; generated projections (`Maintain Codegen Transport`) emit
//!   `GeneratedSurfaceSchema` with `All() -> Rows()` and `Count() -> ROW_COUNT`.
//!
//! ## Limits
//!
//! - In-memory typed schema/node layer; persistence and projections remain owned
//!   by `Store::Derived` and the Maintain Codegen owners.

/// The generic policy row attached to a schema node.
pub mod Policy {
	/// Typed policy columns shared by schema nodes.
	#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		/// Reply policy label.
		pub Reply:String,

		/// Effect policy label.
		pub Effect:String,

		/// Guard label.
		pub Guard:String,

		/// Session scope label.
		pub Scope:String,

		/// Capability label.
		pub Capability:String,

		/// Build tier label.
		pub Tier:String,
	}
}

/// The generic provenance row attached to a schema node.
pub mod Provenance {
	/// Typed provenance columns shared by schema nodes.
	#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		/// Producing generator/owner id.
		pub Generator:String,

		/// Upstream VS Code version label (version-agnostic facts).
		pub Upstream_Version:String,

		/// Upstream fact digest.
		pub Upstream_Digest:String,

		/// Certificate/conformance identity.
		pub Certificate:String,
	}
}

/// The typed TypeShape row.
pub mod TypeShape {
	/// One typed TS/contract type shape row.
	#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		/// Stable type-shape address.
		pub ID:String,

		/// Type kind label.
		pub Kind:String,

		/// TypeScript/contract type signature.
		pub TypeSignature:String,

		/// Owning plane/owner.
		pub Owner:String,

		/// Provenance label.
		pub Provenance:String,

		/// Portable weight.
		pub Weight:u32,
	}
}

/// The typed relation edge row.
pub mod RelationRow {
	/// One typed relation edge row.
	#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		/// Source node identity.
		pub From:String,

		/// Destination node identity.
		pub To:String,

		/// Relation label.
		pub Relation:String,

		/// Optional typed relation label.
		pub Label:String,
	}
}

/// The one generated schema trait: a typed `Kind` plus policy, provenance, columns, ALL and COUNT.
pub trait Schema:super::Graph::Kind {
	/// Typed policy row type.
	type Policy;

	/// Typed provenance row type.
	type Provenance;

	/// Stable schema name.
	const Name:&'static str;

	/// Declared typed columns.
	fn Columns() -> &'static [&'static str] { &[] }

	/// Declared generated visitors/validators.
	fn Visitors() -> &'static [&'static str] { &[] }

	/// Every typed row of this schema; generated schemas override this with their `Rows()`.
	fn All() -> Vec<Self::Row> { Vec::new() }

	/// Row count; generated schemas override this with their `ROW_COUNT`.
	fn Count() -> usize { Self::All().len() }

	/// Typed row validation hook; generated schemas override this with the shared validator.
	fn Validate(_Row:&Self::Row) -> Result<(), String> { Ok(()) }
}

/// The canonical SurfaceDescriptor schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SurfaceSchema;

/// The 29 canonical descriptor columns.
pub const SURFACE_COLUMNS:&[&str] = &[
	"ID",
	"Kind",
	"Pattern",
	"Shape",
	"Member",
	"TypeSignature",
	"Direction",
	"Request",
	"Response",
	"Event",
	"Stream",
	"Handle",
	"Key",
	"Codec",
	"Owner",
	"ReplyPolicy",
	"EffectPolicy",
	"Guard",
	"SessionScope",
	"Capability",
	"Tier",
	"Provenance",
	"Certificate",
	"Tests",
	"Family",
	"Source",
	"State",
	"Implementation",
	"Verification",
];

impl super::Graph::Kind for SurfaceSchema {
	type Row = super::Descriptor::Struct;

	const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::SurfaceBoundary;
}

impl Schema for SurfaceSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "SurfaceDescriptor";

	fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS }

	fn Visitors() -> &'static [&'static str] { &["Validate", "Measurement", "Closure", "Graph"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> { super::Validate::Descriptor(Row) }
}

/// The TypeShape schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeShapeSchema;

impl super::Graph::Kind for TypeShapeSchema {
	type Row = TypeShape::Struct;

	const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Type;
}

impl Schema for TypeShapeSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "TypeShape";

	fn Columns() -> &'static [&'static str] { &["ID", "Kind", "TypeSignature", "Owner", "Provenance", "Weight"] }
}

/// The Gap schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GapSchema;

impl super::Graph::Kind for GapSchema {
	type Row = super::Closure::Plan::Gap;

	const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::State;
}

impl Schema for GapSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "Gap";

	fn Columns() -> &'static [&'static str] { &["Kind", "Row", "Steps"] }
}

/// The Relation schema (edge rows and the `Edge<RelationSchema>` parameter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RelationSchema;

impl super::Graph::Kind for RelationSchema {
	type Row = RelationRow::Struct;

	const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Operation;
}

impl super::Graph::Relation for RelationSchema {
	const Relation:super::Graph::RelationKind::Enum = super::Graph::RelationKind::Enum::Contains;
}

impl Schema for RelationSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "Relation";

	fn Columns() -> &'static [&'static str] { &["From", "To", "Relation", "Label"] }
}

/// One schema-parameterized typed node; the single primitive.
pub type Node<S> = super::Graph::Node<S>;

/// Alias of `Node<S>` for cell-style callers.
pub type Cell<S> = super::Graph::Node<S>;

/// Alias of `Node<S>` for hole-style callers.
pub type Hole<S> = super::Graph::Node<S>;

/// The canonical SurfaceDescriptor node alias.
pub type SurfaceDescriptorNode = Node<SurfaceSchema>;

/// The TypeShape node alias.
pub type TypeShapeNode = Node<TypeShapeSchema>;

/// The Gap node alias.
pub type GapNode = Node<GapSchema>;

/// The Relation edge alias.
pub type RelationEdge = super::Graph::Edge<RelationSchema>;

/// The one generic operation trait for schema nodes and surface specializations.
pub trait Contract:Sized {
	/// The typed row this contract projects.
	type Row;

	/// Describe the typed contract.
	fn Describe(&self) -> String;

	/// Validate the typed contract.
	fn Validate(&self) -> Result<(), String>;

	/// Transform the typed contract through the shared codec/router boundary.
	fn Transform(&self) -> Result<String, String>;

	/// Verify the typed contract.
	fn Verify(&self) -> Result<(), String>;

	/// Measure the typed contract as one graph evaluation.
	fn Measure(&self) -> super::Graph::Evaluation;

	/// Project the typed row.
	fn Project(&self) -> Self::Row;
}

impl<S:Schema> Contract for super::Graph::Node<S>
where
	S::Row:Clone,
{
	type Row = S::Row;

	fn Describe(&self) -> String { format!("{}:{}", S::Name, self.ID) }

	fn Validate(&self) -> Result<(), String> {
		if self.ID.trim().is_empty() {
			return Err(format!("schema `{}`: node id must not be empty", S::Name));
		}

		if self.Kind != S::Kind {
			return Err(format!(
				"schema `{}`: node kind `{}` disagrees with schema kind `{}`",
				S::Name,
				self.Kind.As_Str(),
				S::Kind.As_Str()
			));
		}

		S::Validate(&self.Row)
	}

	fn Transform(&self) -> Result<String, String> {
		self.Validate()?;

		Ok(self.Describe())
	}

	fn Verify(&self) -> Result<(), String> { self.Validate() }

	fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();

		By_Kind.insert(S::Kind.As_Str().to_string(), 1);

		super::Graph::Evaluation {
			Nodes:1,
			Edges:0,
			By_Kind,
			By_Relation:std::collections::BTreeMap::new(),
		}
	}

	fn Project(&self) -> Self::Row { self.Row.clone() }
}

impl<P:super::Pattern::SurfacePattern> Contract for super::Runtime::Surface<P> {
	type Row = super::Descriptor::Struct;

	fn Describe(&self) -> String { format!("SurfaceDescriptor:{}", self.Descriptor.ID) }

	fn Validate(&self) -> Result<(), String> {
		super::Validate::Descriptor(&self.Descriptor)
	}

	fn Transform(&self) -> Result<String, String> {
		self.Validate()?;

		Ok(self.Describe())
	}

	fn Verify(&self) -> Result<(), String> {
		super::Runtime::Surface::<P>::Verify(self)
	}

	fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();

		By_Kind.insert(self.Descriptor.Kind.As_Str().to_string(), 1);

		super::Graph::Evaluation {
			Nodes:1,
			Edges:0,
			By_Kind,
			By_Relation:std::collections::BTreeMap::new(),
		}
	}

	fn Project(&self) -> Self::Row { self.Descriptor.clone() }
}

impl<P:super::Pattern::CommunicationPattern> Contract for super::Runtime::Bridge<P> {
	type Row = super::Descriptor::Struct;

	fn Describe(&self) -> String { format!("SurfaceDescriptor:{}", self.Inner.Descriptor.ID) }

	fn Validate(&self) -> Result<(), String> { self.Inner.Validate() }

	fn Transform(&self) -> Result<String, String> { self.Inner.Transform() }

	fn Verify(&self) -> Result<(), String> { self.Inner.Verify() }

	fn Measure(&self) -> super::Graph::Evaluation { self.Inner.Measure() }

	fn Project(&self) -> Self::Row { self.Inner.Project() }
}

/// Declare one typed schema marker procedurally: `Kind`/`Schema` impls plus
/// `ALL`/`COUNT`/`Columns`/`Visitors`/`Validate` hooks; no hand table.
#[macro_export]
macro_rules! Schema_Node {
	($Name:ident, $Row:ty, $Kind:expr, $Label:expr, $Columns:expr) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;

		impl $crate::Surface::Graph::Kind for $Name {
			type Row = $Row;

			const Kind:$crate::Surface::Graph::NodeKind::Enum = $Kind;
		}

		impl $crate::Surface::Schema::Schema for $Name {
			type Policy = $crate::Surface::Schema::Policy::Struct;

			type Provenance = $crate::Surface::Schema::Provenance::Struct;

			const Name:&'static str = $Label;

			fn Columns() -> &'static [&'static str] { $Columns }

			fn Visitors() -> &'static [&'static str] { &["Validate"] }
		}
	};
}

/// Declare one generated schema marker whose `All()`/`Count()` call the
/// generated projection's `Rows()`/`ROW_COUNT`; no hand table.
#[macro_export]
macro_rules! Schema_Node_Generated {
	($Name:ident, $Row:ty, $Kind:expr, $Label:expr, $Columns:expr, $Rows:path, $Count:path) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;

		impl $crate::Surface::Graph::Kind for $Name {
			type Row = $Row;

			const Kind:$crate::Surface::Graph::NodeKind::Enum = $Kind;
		}

		impl $crate::Surface::Schema::Schema for $Name {
			type Policy = $crate::Surface::Schema::Policy::Struct;

			type Provenance = $crate::Surface::Schema::Provenance::Struct;

			const Name:&'static str = $Label;

			fn Columns() -> &'static [&'static str] { $Columns }

			fn Visitors() -> &'static [&'static str] { &["Validate", "Measurement"] }

			fn All() -> Vec<Self::Row> { $Rows() }

			fn Count() -> usize { $Count() }
		}
	};
}