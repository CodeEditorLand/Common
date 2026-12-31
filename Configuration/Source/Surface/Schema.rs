//! # Surface::Schema: Schema (the Kind trait) + Instance<S: Schema> (the single generic primitive)
//!
//! ## Contract
//!
//! - Naming stack: `Kind` (meta, `Graph::Kind`) -> `Schema` (knowable category
//!   trait: `Row`/`Policy`/`Provenance`/`Kind`/`Columns`/`ALL`/`COUNT`/`Visitors`)
//!   -> `Instance<S: Schema>` (known typed hole carrying `S::Row`, `S::Policy`,
//!   `S::Provenance`) -> `Fact`/`Row` (typed data) -> `Catalog`/`Knowledge` (all
//!   known instances) -> `Graph` (instances + relation edges).
//! - `Schema: Graph::Kind` is the one Schema trait: associated `Policy` and
//!   `Provenance` row types, schema `Name`, declared `Columns`/`Visitors`,
//!   `All`/`Count` row accessors and the default `Validate` hook.
//! - `Instance<S: Schema>` is the single generic primitive; `Role`/
//!   `Specialization<S>`, `Node<S>`, `Cell<S>`, `Hole<S>` are compatibility
//!   aliases only. `Fact<S>`/`Row<S>` alias `S::Row`; `Catalog<S>`/`Knowledge<S>`
//!   collect all known instances of one schema.
//! - Every concrete type is an alias/instance: `SurfaceDescriptor =
//!   Instance<SurfaceSchema>` (module alias; root `Common::Surface::SurfaceDescriptor`
//!   stays the `Descriptor::Struct` row), `TypeShape = Instance<TypeShapeSchema>`,
//!   `Gap = Instance<GapSchema>`, `Handler = Instance<HandlerSchema>`, `Effect =
//!   Instance<EffectSchema<Action, Result>>`, `Provider`, `State`,
//!   `ObjectHandle`, `Command`, `WebviewMessage`, `ExternalProtocol`,
//!   `Derivation`, `Local`; `Edge<R: RelationRole>` = `Graph::Edge<R>`.
//! - `Contract` is the one generic operation trait: `Describe`, `Validate`,
//!   `Transform`, `Verify`, `Measure`, `Project`; implemented for every
//!   `Instance<S: Schema>`, `Graph::Node<S: Schema>` (compat), `Runtime::Surface<P>`
//!   and `Runtime::Bridge<P>`.
//! - `Schema_Instance!` / `Schema_Instance_Generated!` are the procedural
//!   declaration macros (`Role_Specialization!`, `Schema_Node!` are compat
//!   aliases); generated projections emit `GeneratedSurfaceSchema` with
//!   `All() -> Rows()` and `Count() -> ROW_COUNT`.
//!
//! ## Limits
//!
//! - In-memory typed schema/instance layer; persistence and projections remain
//!   owned by `Store::Derived` and the Maintain Codegen owners.

/// The generic policy row attached to an instance.
pub mod Policy {
	/// Typed policy columns shared by instances.
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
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

/// The generic provenance row attached to an instance.
pub mod Provenance {
	/// Typed provenance columns shared by instances.
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		/// Producing generator/owner id.
		pub Generator:String,
		/// Upstream VS Code version label.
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
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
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
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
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

/// The typed Effect row.
pub mod EffectRow {
	/// One typed effect row (action/result pair carried by the effect schema).
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		/// Stable effect address.
		pub ID:String,
		/// Action type label.
		pub Action:String,
		/// Result type label.
		pub Result:String,
		/// Owning plane/owner.
		pub Owner:String,
		/// Provenance label.
		pub Provenance:String,
		/// Portable weight.
		pub Weight:u32,
	}
}

/// The one Schema (Kind/schema) trait: typed row, policy, provenance, columns, ALL and COUNT.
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

/// Compatibility alias: `Role` is `Schema`.
pub use Schema as Role;

/// The edge relation role trait (`Edge<R: RelationRole>`).
pub trait RelationRole:super::Graph::Relation {
	/// Typed relation row type.
	type Row;
	/// Stable relation role name.
	const Name:&'static str;
	/// Declared typed columns.
	fn Columns() -> &'static [&'static str] { &[] }
}

/// Compatibility alias: `RelationSchemaTrait` is `RelationRole`.
pub use RelationRole as RelationSchemaTrait;

/// The canonical SurfaceDescriptor schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SurfaceSchema;

/// Compatibility alias: `SurfaceRole` is `SurfaceSchema`.
pub type SurfaceRole = SurfaceSchema;

/// The 29 canonical descriptor columns.
pub const SURFACE_COLUMNS:&[&str] = &[
	"ID", "Kind", "Pattern", "Shape", "Member", "TypeSignature", "Direction",
	"Request", "Response", "Event", "Stream", "Handle", "Key", "Codec", "Owner",
	"ReplyPolicy", "EffectPolicy", "Guard", "SessionScope", "Capability", "Tier",
	"Provenance", "Certificate", "Tests", "Family", "Source", "State",
	"Implementation", "Verification",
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

/// Canonical alias for the core TypeShape row struct (resolves the SurfaceTaxonomy duplicate name).
pub type TypeShapeStruct = TypeShape::Struct;

/// The TypeShape schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeShapeSchema;

/// Compatibility alias: `TypeShapeRole` is `TypeShapeSchema`.
pub type TypeShapeRole = TypeShapeSchema;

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

/// Compatibility alias: `GapRole` is `GapSchema`.
pub type GapRole = GapSchema;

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

impl RelationRole for RelationSchema {
	type Row = RelationRow::Struct;
	const Name:&'static str = "Relation";
	fn Columns() -> &'static [&'static str] { &["From", "To", "Relation", "Label"] }
}

impl Schema for RelationSchema {
	type Policy = Policy::Struct;
	type Provenance = Provenance::Struct;
	const Name:&'static str = "Relation";
	fn Columns() -> &'static [&'static str] { &["From", "To", "Relation", "Label"] }
}

/// The Effect schema parameterized by action and result types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectSchema<Action, Result> {
	Marker:std::marker::PhantomData<fn() -> (Action, Result)>,
}

impl<Action, Result> Default for EffectSchema<Action, Result> {
	fn default() -> Self { Self { Marker:std::marker::PhantomData } }
}

/// Compatibility alias: `EffectRole` is `EffectSchema`.
pub type EffectRole<Action, Result> = EffectSchema<Action, Result>;

impl<Action: 'static, Result: 'static> super::Graph::Kind for EffectSchema<Action, Result> {
	type Row = EffectRow::Struct;
	const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Effect;
}

impl<Action: 'static, Result: 'static> Schema for EffectSchema<Action, Result> {
	type Policy = Policy::Struct;
	type Provenance = Provenance::Struct;
	const Name:&'static str = "Effect";
	fn Columns() -> &'static [&'static str] { &["ID", "Action", "Result", "Owner", "Provenance", "Weight"] }
}

/// Role schema markers for the typed surface patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct HandlerSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ProviderSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct StateSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct HandleSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct CommandSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct WebviewSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ExternalSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct DerivationSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct LocalSchema;

/// Compatibility aliases: `*Role` are `*Schema`.
pub type HandlerRole = HandlerSchema;
pub type ProviderRole = ProviderSchema;
pub type StateRole = StateSchema;
pub type HandleRole = HandleSchema;
pub type CommandRole = CommandSchema;
pub type WebviewRole = WebviewSchema;
pub type ExternalRole = ExternalSchema;
pub type DerivationRole = DerivationSchema;
pub type LocalRole = LocalSchema;

impl super::Graph::Kind for HandlerSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Operation; }
impl Schema for HandlerSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "Handler"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }
impl super::Graph::Kind for ProviderSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Operation; }
impl Schema for ProviderSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "Provider"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }
impl super::Graph::Kind for StateSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::State; }
impl Schema for StateSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "State"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }
impl super::Graph::Kind for HandleSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Value; }
impl Schema for HandleSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "ObjectHandle"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }
impl super::Graph::Kind for CommandSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Operation; }
impl Schema for CommandSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "Command"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }
impl super::Graph::Kind for WebviewSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Operation; }
impl Schema for WebviewSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "WebviewMessage"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }
impl super::Graph::Kind for ExternalSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Operation; }
impl Schema for ExternalSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "ExternalProtocol"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }
impl super::Graph::Kind for DerivationSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Derivation; }
impl Schema for DerivationSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "Derivation"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }
impl super::Graph::Kind for LocalSchema { type Row = super::Descriptor::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Type; }
impl Schema for LocalSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "Local"; fn Columns() -> &'static [&'static str] { SURFACE_COLUMNS } }

/// The single generic primitive (typed hole) carrying `S::Row`, `S::Policy` and `S::Provenance`.
pub struct Instance<S:Schema> {
	/// Stable instance identity.
	pub ID:String,
	/// The typed row of this schema.
	pub Row:S::Row,
	/// The typed policy row of this schema.
	pub Policy:S::Policy,
	/// The typed provenance row of this schema.
	pub Provenance:S::Provenance,
	/// The closed node kind of the schema.
	pub Kind:super::Graph::NodeKind::Enum,
	Marker:std::marker::PhantomData<fn() -> S>,
}

impl<S:Schema> Instance<S> {
	/// Builds one instance with default policy and provenance rows.
	pub fn New(ID:String, Row:S::Row) -> Self
	where
		S::Policy:Default,
		S::Provenance:Default,
	{
		Self { ID, Row, Policy:S::Policy::default(), Provenance:S::Provenance::default(), Kind:S::Kind, Marker:std::marker::PhantomData }
	}

	/// Builds one instance with explicit policy and provenance rows.
	pub fn With_Policy(ID:String, Row:S::Row, Policy:S::Policy, Provenance:S::Provenance) -> Self {
		Self { ID, Row, Policy, Provenance, Kind:S::Kind, Marker:std::marker::PhantomData }
	}

	/// Projects this instance as one graph node of the same schema.
	pub fn Node(&self) -> super::Graph::Node<S>
	where
		S::Row:Clone,
	{
		super::Graph::Node::New(self.ID.clone(), self.Row.clone())
	}
}

/// Compatibility alias: `Specialization<S>` is `Instance<S>`.
pub type Specialization<S> = Instance<S>;
/// Compatibility alias: `Node<S>` is `Instance<S>`.
pub type Node<S> = Instance<S>;
/// Compatibility alias: `Cell<S>` is `Instance<S>`.
pub type Cell<S> = Instance<S>;
/// Compatibility alias: `Hole<S>` is `Instance<S>`.
pub type Hole<S> = Instance<S>;
/// Typed row alias: `Fact<S>` is `S::Row`.
pub type Fact<S> = <S as super::Graph::Kind>::Row;
/// Typed row alias: `Row<S>` is `S::Row`.
pub type Row<S> = <S as super::Graph::Kind>::Row;

/// Catalog: union of Knowledge shards for one schema (all known instances).
pub struct Catalog<S:Schema, B:BufferBacking<S> = VecBacking> {
	/// Knowledge shards.
	pub Shards:Vec<Knowledge<S, B>>,
}
impl<S:Schema, B:BufferBacking<S>> Default for Catalog<S, B> { fn default() -> Self { Self { Shards:Vec::new() } } }
impl<S:Schema, B:BufferBacking<S>> Catalog<S, B> {
	/// Creates an empty catalog.
	pub fn New() -> Self { Self::default() }
	/// Builds a catalog from Knowledge shards.
	pub fn From_Shards(Shards:Vec<Knowledge<S, B>>) -> Self { Self { Shards } }
	/// Adds one Knowledge shard.
	pub fn Push_Shard(&mut self, Shard:Knowledge<S, B>) { self.Shards.push(Shard); }
	/// Unions another catalog's shards into this catalog.
	pub fn Union(&mut self, Other:Catalog<S, B>) { self.Shards.extend(Other.Shards); }
	/// Number of known instances across every shard.
	pub fn Len(&self) -> usize { self.Shards.iter().map(|Each| Each.Len()).sum() }
	/// Whether every shard is empty.
	pub fn Is_Empty(&self) -> bool { self.Len() == 0 }
	/// Validates every shard.
	pub fn Validate(&self) -> Result<(), String> where S::Row:Clone { for Each in &self.Shards { Each.Validate()?; } Ok(()) }
	/// Measures the catalog as one graph evaluation by node kind.
	pub fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();
		let mut Nodes = 0usize;
		for Shard in &self.Shards { for Each in &Shard.Instances { Nodes += 1; *By_Kind.entry(Each.Kind.As_Str().to_string()).or_insert(0) += 1; } }
		super::Graph::Evaluation { Nodes, Edges:0, By_Kind, By_Relation:std::collections::BTreeMap::new() }
	}
	/// Describes the catalog shards and instances.
	pub fn Describe(&self) -> String { format!("catalog {}: shards={} instances={}", S::Name, self.Shards.len(), self.Len()) }
}
/// Concrete specialization aliases for every typed surface pattern.
pub type SurfaceDescriptor = Instance<SurfaceSchema>;
pub type Gap = Instance<GapSchema>;
pub type Handler = Instance<HandlerSchema>;
pub type Effect<Action, Result> = Instance<EffectSchema<Action, Result>>;
pub type Provider = Instance<ProviderSchema>;
pub type State = Instance<StateSchema>;
pub type ObjectHandle = Instance<HandleSchema>;
pub type Command = Instance<CommandSchema>;
pub type WebviewMessage = Instance<WebviewSchema>;
pub type ExternalProtocol = Instance<ExternalSchema>;
pub type Derivation = Instance<DerivationSchema>;
pub type Local = Instance<LocalSchema>;
pub type SurfaceDescriptorNode = Instance<SurfaceSchema>;
pub type SurfaceInstance = Instance<SurfaceSchema>;
pub type GapInstance = Instance<GapSchema>;
pub type TypeShapeNode = Instance<TypeShapeSchema>;
pub type GapNode = Instance<GapSchema>;
pub type RelationEdge = super::Graph::Edge<RelationSchema>;
/// Compatibility alias: `Edge<R>` is `Graph::Edge<R>`.
pub type Edge<R> = super::Graph::Edge<R>;
/// Compatibility alias: `Graph<K, R>` is `Graph::Graph<K, R>`.
pub type Graph<K, R> = super::Graph::Graph<K, R>;

/// The one generic operation trait for instances and surface specializations.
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

impl<S:Schema> Contract for Instance<S>
where
	S::Row:Clone,
{
	type Row = S::Row;
	fn Describe(&self) -> String { format!("{}:{}", S::Name, self.ID) }
	fn Validate(&self) -> Result<(), String> {
		if self.ID.trim().is_empty() { return Err(format!("schema `{}`: instance id must not be empty", S::Name)); }
		if self.Kind != S::Kind { return Err(format!("schema `{}`: instance kind `{}` disagrees with schema kind `{}`", S::Name, self.Kind.As_Str(), S::Kind.As_Str())); }
		S::Validate(&self.Row)
	}
	fn Transform(&self) -> Result<String, String> { self.Validate()?; Ok(self.Describe()) }
	fn Verify(&self) -> Result<(), String> { self.Validate() }
	fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();
		By_Kind.insert(S::Kind.As_Str().to_string(), 1);
		super::Graph::Evaluation { Nodes:1, Edges:0, By_Kind, By_Relation:std::collections::BTreeMap::new() }
	}
	fn Project(&self) -> Self::Row { self.Row.clone() }
}

impl<S:Schema> Contract for super::Graph::Node<S>
where
	S::Row:Clone,
{
	type Row = S::Row;
	fn Describe(&self) -> String { format!("{}:{}", S::Name, self.ID) }
	fn Validate(&self) -> Result<(), String> {
		if self.ID.trim().is_empty() { return Err(format!("schema `{}`: node id must not be empty", S::Name)); }
		if self.Kind != S::Kind { return Err(format!("schema `{}`: node kind `{}` disagrees with schema kind `{}`", S::Name, self.Kind.As_Str(), S::Kind.As_Str())); }
		S::Validate(&self.Row)
	}
	fn Transform(&self) -> Result<String, String> { self.Validate()?; Ok(self.Describe()) }
	fn Verify(&self) -> Result<(), String> { self.Validate() }
	fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();
		By_Kind.insert(S::Kind.As_Str().to_string(), 1);
		super::Graph::Evaluation { Nodes:1, Edges:0, By_Kind, By_Relation:std::collections::BTreeMap::new() }
	}
	fn Project(&self) -> Self::Row { self.Row.clone() }
}

impl<P:super::Pattern::SurfacePattern> Contract for super::Runtime::Surface<P> {
	type Row = super::Descriptor::Struct;
	fn Describe(&self) -> String { format!("SurfaceDescriptor:{}", self.Descriptor.ID) }
	fn Validate(&self) -> Result<(), String> { super::Validate::Descriptor(&self.Descriptor) }
	fn Transform(&self) -> Result<String, String> { self.Validate()?; Ok(format!("SurfaceDescriptor:{}", self.Descriptor.ID)) }
	fn Verify(&self) -> Result<(), String> { super::Runtime::Surface::<P>::Verify(self) }
	fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();
		By_Kind.insert(self.Descriptor.Kind.As_Str().to_string(), 1);
		super::Graph::Evaluation { Nodes:1, Edges:0, By_Kind, By_Relation:std::collections::BTreeMap::new() }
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
macro_rules! Schema_Instance {
	($Name:ident, $Row:ty, $Kind:expr, $Label:expr, $Columns:expr) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;
		impl $crate::Surface::Graph::Kind for $Name { type Row = $Row; const Kind:$crate::Surface::Graph::NodeKind::Enum = $Kind; }
		impl $crate::Surface::Schema::Schema for $Name {
			type Policy = $crate::Surface::Schema::Policy::Struct;
			type Provenance = $crate::Surface::Schema::Provenance::Struct;
			const Name:&'static str = $Label;
			fn Columns() -> &'static [&'static str] { $Columns }
			fn Visitors() -> &'static [&'static str] { &["Validate"] }
		}
	};
}

/// Declare one generated schema marker whose `All()`/`Count()` call the generated
/// projection's `Rows()`/`ROW_COUNT`; no hand table.
#[macro_export]
macro_rules! Schema_Instance_Generated {
	($Name:ident, $Row:ty, $Kind:expr, $Label:expr, $Columns:expr, $Rows:path, $Count:path) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;
		impl $crate::Surface::Graph::Kind for $Name { type Row = $Row; const Kind:$crate::Surface::Graph::NodeKind::Enum = $Kind; }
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

/// Compatibility alias macro: `Role_Specialization!` is `Schema_Instance!`.
#[macro_export]
macro_rules! Role_Specialization { ($($Token:tt)*) => { $crate::Schema_Instance!($($Token)*) }; }
/// Compatibility alias macro: `Role_Specialization_Generated!` is `Schema_Instance_Generated!`.
#[macro_export]
macro_rules! Role_Specialization_Generated { ($($Token:tt)*) => { $crate::Schema_Instance_Generated!($($Token)*) }; }
/// Compatibility alias macro: `Schema_Node!` is `Schema_Instance!`.
#[macro_export]
macro_rules! Schema_Node { ($($Token:tt)*) => { $crate::Schema_Instance!($($Token)*) }; }
/// Compatibility alias macro: `Schema_Node_Generated!` is `Schema_Instance_Generated!`.
#[macro_export]
macro_rules! Schema_Node_Generated { ($($Token:tt)*) => { $crate::Schema_Instance_Generated!($($Token)*) }; }
/// The typed Process row (process-support graph).
pub mod ProcessRow {
	/// One typed process descriptor row: a VS Code or Land process and the schemas it supports.
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		/// Stable process identity.
		pub ID:String,
		/// Process name.
		pub Name:String,
		/// Process kind (`Main`, `Renderer`, `ExtensionHost`, `Shared`, `Utility`, `Webview`, `External`, `Daemon`).
		pub Kind:String,
		/// Platform/flavor label.
		pub Platform:String,
		/// Build profile label.
		pub Profile:String,
		/// Owning plane (`Rust`, `StockTS`, `Node`, `External`).
		pub Owner:String,
		/// Lifecycle label.
		pub Lifecycle:String,
		/// Schema names this process supports.
		pub Supported_Schemas:Vec<String>,
		/// Instance identities hosted by this process.
		pub Instances:Vec<String>,
		/// Capability labels owned by this process.
		pub Capabilities:Vec<String>,
		/// Coverage label (`Supported`, `Partial`, `Disabled`, `Unsupported`).
		pub Coverage:String,
		/// Support score (0..=100).
		pub Support_Score:u32,
		/// Status label.
		pub Status:String,
		/// Verification label.
		pub Verification:String,
		/// Provenance label (upstream process model version/digest).
		pub Provenance:String,
		/// Portable weight.
		pub Weight:u32,
	}
}

/// The canonical Process schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProcessSchema;

impl super::Graph::Kind for ProcessSchema {
	type Row = ProcessRow::Struct;
	const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Process;
}

impl Schema for ProcessSchema {
	type Policy = Policy::Struct;
	type Provenance = Provenance::Struct;
	const Name:&'static str = "Process";
	fn Columns() -> &'static [&'static str] { &["ID", "Name", "Kind", "Platform", "Profile", "Owner", "Lifecycle", "Supported_Schemas", "Instances", "Capabilities", "Coverage", "Support_Score", "Status", "Verification", "Provenance", "Weight"] }
	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.ID.trim().is_empty() || Row.Name.trim().is_empty() || Row.Kind.trim().is_empty() || Row.Owner.trim().is_empty() { return Err(format!("process `{}`: id, name, kind and owner must be non-empty", Row.ID)); }
		if Row.Weight == 0 { return Err(format!("process `{}`: weight must be positive", Row.ID)); }
		Ok(())
	}
}

/// Concrete process aliases: ProcessDescriptor / ProcessInstance / Process are Instance<ProcessSchema>.
pub type ProcessInstance = Instance<ProcessSchema>;
pub type ProcessDescriptor = Instance<ProcessSchema>;

/// Process-support graph queries over Process rows.
pub mod Process {
	use std::collections::BTreeMap;

	/// Aggregated per-process support coverage.
	#[derive(Debug, Clone, PartialEq, Default)]
	pub struct Coverage {
		/// Total process rows.
		pub Total:usize,
		/// Supported processes.
		pub Supported:usize,
		/// Unsupported processes.
		pub Unsupported:usize,
		/// Explicitly disabled processes.
		pub Disabled:usize,
		/// Counts by process name.
		pub By_Process:BTreeMap<String, usize>,
		/// Counts by owner label.
		pub By_Owner:BTreeMap<String, usize>,
		/// Counts by process kind.
		pub By_Kind:BTreeMap<String, usize>,
		/// Schema name -> process names supporting it.
		pub Schemas_By_Process:BTreeMap<String, Vec<String>>,
		/// Weighted support score (0..=100).
		pub Weighted_Support:f64,
	}

	/// Computes per-process support coverage and schema-to-process index.
	pub fn Coverage_Of(Rows:&[super::ProcessRow::Struct]) -> Coverage {
		let mut Out = Coverage::default();
		let mut Weight_Sum:u128 = 0;
		let mut Score_Sum:u128 = 0;
		for Row in Rows {
			Out.Total += 1;
			*Out.By_Process.entry(Row.Name.clone()).or_insert(0) += 1;
			*Out.By_Owner.entry(Row.Owner.clone()).or_insert(0) += 1;
			*Out.By_Kind.entry(Row.Kind.clone()).or_insert(0) += 1;
			let Disabled = Row.Coverage == "Disabled" || Row.Status == "Disabled";
			if Disabled { Out.Disabled += 1; } else if Row.Coverage == "Supported" || Row.Support_Score > 0 { Out.Supported += 1; } else { Out.Unsupported += 1; }
			if !Disabled { Weight_Sum += u128::from(Row.Weight); Score_Sum += u128::from(Row.Weight) * u128::from(Row.Support_Score); }
			for Schema in &Row.Supported_Schemas {
				let Entry = Out.Schemas_By_Process.entry(Schema.clone()).or_default();
				if !Entry.contains(&Row.Name) { Entry.push(Row.Name.clone()); }
			}
		}
		for Names in Out.Schemas_By_Process.values_mut() { Names.sort(); }
		if Weight_Sum > 0 { Out.Weighted_Support = (Score_Sum as f64) / (Weight_Sum as f64); }
		Out
	}

	/// Process names that support the named schema.
	pub fn Processes_For_Schema(Rows:&[super::ProcessRow::Struct], Schema_Name:&str) -> Vec<String> {
		let Coverage = Coverage_Of(Rows);
		Coverage.Schemas_By_Process.get(Schema_Name).cloned().unwrap_or_default()
	}

	/// The schemas a process supports.
	pub fn Supported_Schemas(Row:&super::ProcessRow::Struct) -> &[String] { Row.Supported_Schemas.as_slice() }

	/// Converts one Hosted process specification into a typed Process row.
	pub fn From_Specification(ID:&str, Name:&str, Specification:&Hosted::Process::Specification, Owner:&str) -> super::ProcessRow::Struct {
		super::ProcessRow::Struct {
			ID:ID.to_string(),
			Name:Name.to_string(),
			Kind:String::from("External"),
			Platform:String::new(),
			Profile:String::new(),
			Owner:Owner.to_string(),
			Lifecycle:String::from("Declared"),
			Supported_Schemas:Vec::new(),
			Instances:vec![Specification.Program.display().to_string()],
			Capabilities:Vec::new(),
			Coverage:String::from("Supported"),
			Support_Score:100,
			Status:String::from("Declared"),
			Verification:String::from("Static"),
			Provenance:String::from("Hosted::Process::Specification"),
			Weight:1,
		}
	}
}
/// The one BufferBacking strategy trait: one generic parameter `B` carries layout/policy/codec/version/measurement/cursor/capability and storage.
pub trait BufferBacking<S:Schema> {
	/// Row layout marker.
	type Layout;
	/// Ownership/lifetime policy marker.
	type Policy;
	/// Codec marker (wire codecs only at boundaries).
	type Codec;
	/// Version/provenance marker.
	type Version;
	/// Measurement marker.
	type Measurement;
	/// Cursor/window marker.
	type Cursor;
	/// Capability marker.
	type Capability;
	/// Storage type owned by the backing.
	type Storage;
	/// Backing label.
	fn Name() -> &'static str;
}

/// Vec-backed owned buffer (default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct VecBacking;
impl<S:Schema> BufferBacking<S> for VecBacking { type Layout = RowLayout; type Policy = OwnedPolicy; type Codec = IdentityCodec; type Version = UpstreamVersionProvenance; type Measurement = CountMeasurement; type Cursor = ReadCursor; type Capability = NoCapability; type Storage = Vec<Instance<S>>; fn Name() -> &'static str { "Vec" } }
/// Ring-backed bounded buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct RingBacking;
impl<S:Schema> BufferBacking<S> for RingBacking { type Layout = RowLayout; type Policy = BoundedPolicy; type Codec = IdentityCodec; type Version = UpstreamVersionProvenance; type Measurement = CountMeasurement; type Cursor = StreamCursor; type Capability = NoCapability; type Storage = Vec<Instance<S>>; fn Name() -> &'static str { "Ring" } }
/// Bytes-backed wire boundary buffer (codec boundaries only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct BytesBacking;
impl<S:Schema> BufferBacking<S> for BytesBacking { type Layout = PackedLayout; type Policy = OwnedPolicy; type Codec = HostedBoundaryCodec; type Version = UpstreamVersionProvenance; type Measurement = CountMeasurement; type Cursor = ReadCursor; type Capability = NoCapability; type Storage = Vec<Instance<S>>; fn Name() -> &'static str { "Bytes" } }
/// Columnar buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ColumnarBacking;
impl<S:Schema> BufferBacking<S> for ColumnarBacking { type Layout = ColumnarLayout; type Policy = OwnedPolicy; type Codec = IdentityCodec; type Version = UpstreamVersionProvenance; type Measurement = WeightMeasurement; type Cursor = IndexCursor; type Capability = CapabilityLabel; type Storage = Vec<Instance<S>>; fn Name() -> &'static str { "Columnar" } }
/// Redb-backed versioned buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct RedbBacking;
impl<S:Schema> BufferBacking<S> for RedbBacking { type Layout = RowLayout; type Policy = VersionedPolicy; type Codec = IdentityCodec; type Version = UpstreamVersionProvenance; type Measurement = SupportScoreMeasurement; type Cursor = SeekCursor; type Capability = CapabilityLabel; type Storage = Vec<Instance<S>>; fn Name() -> &'static str { "Redb" } }
/// Mmap-backed borrowed buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct MmapBacking;
impl<S:Schema> BufferBacking<S> for MmapBacking { type Layout = SparseLayout; type Policy = BorrowedPolicy; type Codec = IdentityCodec; type Version = UpstreamVersionProvenance; type Measurement = CountMeasurement; type Cursor = SeekCursor; type Capability = NoCapability; type Storage = Vec<Instance<S>>; fn Name() -> &'static str { "Mmap" } }
/// Stream-backed append-only buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct StreamBacking;
impl<S:Schema> BufferBacking<S> for StreamBacking { type Layout = PackedLayout; type Policy = AppendOnlyPolicy; type Codec = HostedBoundaryCodec; type Version = UpstreamVersionProvenance; type Measurement = CountMeasurement; type Cursor = StreamCursor; type Capability = NoCapability; type Storage = Vec<Instance<S>>; fn Name() -> &'static str { "Stream" } }
/// Shard-backed coverage buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ShardBacking;
impl<S:Schema> BufferBacking<S> for ShardBacking { type Layout = ColumnarLayout; type Policy = VersionedPolicy; type Codec = IdentityCodec; type Version = UpstreamVersionProvenance; type Measurement = CoverageMeasurement; type Cursor = IndexCursor; type Capability = CapabilityLabel; type Storage = Vec<Instance<S>>; fn Name() -> &'static str { "Shard" } }

/// A typed view/window/cursor over instances of one schema with ONE backing strategy parameter.
pub struct Buffer<S:Schema, B:BufferBacking<S> = VecBacking> {
	/// Buffered typed instances (the view window).
	pub Instances:Vec<Instance<S>>,
	Marker:std::marker::PhantomData<fn() -> B>,
}

impl<S:Schema, B:BufferBacking<S>> Default for Buffer<S, B> {
	fn default() -> Self { Self { Instances:Vec::new(), Marker:std::marker::PhantomData } }
}

impl<S:Schema, B:BufferBacking<S>> Buffer<S, B> {
	/// Creates an empty buffer view.
	pub fn New() -> Self { Self { Instances:Vec::new(), Marker:std::marker::PhantomData } }
	/// Creates a buffer view from typed instances.
	pub fn From(Instances:Vec<Instance<S>>) -> Self { Self { Instances, Marker:std::marker::PhantomData } }
	/// Backing label.
	pub fn Backing_Name() -> &'static str { B::Name() }
	/// Number of buffered instances.
	pub fn Len(&self) -> usize { self.Instances.len() }
	/// Whether the buffer is empty.
	pub fn Is_Empty(&self) -> bool { self.Instances.is_empty() }
	/// Appends one instance.
	pub fn Append(&mut self, Instance:Instance<S>) { self.Instances.push(Instance); }
	/// Extends the buffer with another buffer's instances.
	pub fn Extend(&mut self, Other:Buffer<S, B>) { self.Instances.extend(Other.Instances); }
	/// Merges another buffer, skipping duplicate instance ids.
	pub fn Merge(&mut self, Other:Buffer<S, B>) {
		let Existing:std::collections::BTreeSet<String> = self.Instances.iter().map(|Each| Each.ID.clone()).collect();
		for Each in Other.Instances { if !Existing.contains(&Each.ID) { self.Instances.push(Each); } }
	}
	/// Drains every buffered instance.
	pub fn Drain(&mut self) -> Vec<Instance<S>> { std::mem::take(&mut self.Instances) }
	/// Clones a range of buffered instances (typed window).
	pub fn Slice(&self, Range:std::ops::Range<usize>) -> Vec<Instance<S>>
	where
		S::Row:Clone,
		S::Policy:Clone,
		S::Provenance:Clone,
	{
		self.Instances.iter().skip(Range.start).take(Range.end.saturating_sub(Range.start)).map(|Each| Instance::With_Policy(Each.ID.clone(), Each.Row.clone(), Each.Policy.clone(), Each.Provenance.clone())).collect()
	}
	/// Filters buffered instances by predicate.
	pub fn Filter<F:Fn(&Instance<S>) -> bool>(&self, Predicate:F) -> Vec<&Instance<S>> {
		self.Instances.iter().filter(|Each| Predicate(Each)).collect()
	}
	/// Folds buffered instances into one value.
	pub fn Fold<T, F:Fn(T, &Instance<S>) -> T>(&self, Init:T, Step:F) -> T {
		self.Instances.iter().fold(Init, |State, Each| Step(State, Each))
	}
	/// Validates unique ids and every instance through `Contract::Validate`.
	pub fn Validate(&self) -> Result<(), String>
	where
		S::Row:Clone,
	{
		let mut Seen:std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
		for Each in &self.Instances {
			if !Seen.insert(Each.ID.as_str()) { return Err(format!("buffer `{}`: duplicate instance `{}`", S::Name, Each.ID)); }
			Contract::Validate(Each)?;
		}
		Ok(())
	}
	/// Measures the buffer as one graph evaluation by node kind.
	pub fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();
		for Each in &self.Instances { *By_Kind.entry(Each.Kind.As_Str().to_string()).or_insert(0) += 1; }
		super::Graph::Evaluation { Nodes:self.Instances.len(), Edges:0, By_Kind, By_Relation:std::collections::BTreeMap::new() }
	}
	/// Projects every buffered typed row.
	pub fn Project(&self) -> Vec<S::Row> where S::Row:Clone { self.Instances.iter().map(|Each| Each.Row.clone()).collect() }
	/// Encodes the typed rows through the shared `Hosted::Boundary` JSON codec at a wire boundary.
	pub fn Encode(&self) -> Result<String, String>
	where
		S::Row:Clone + serde::Serialize,
	{
		let Value = serde_json::to_value(self.Project()).map_err(|Why| Why.to_string())?;
		Hosted::Boundary::Encode::Fn(&Value, &Hosted::Boundary::Limit::Default()).map_err(|Why| Why.to_string())
	}
	/// Decodes typed rows through the shared `Hosted::Boundary` JSON codec at a wire boundary.
	pub fn Decode(Text:&str) -> Result<Vec<S::Row>, String>
	where
		S::Row:serde::de::DeserializeOwned,
	{
		let Value = Hosted::Boundary::Decode::Fn(Text, &Hosted::Boundary::Limit::Default()).map_err(|Why| Why.to_string())?;
		serde_json::from_value(Value).map_err(|Why| Why.to_string())
	}
}

/// Capability extension traits gating Buffer operations.
pub trait ReadBuffer<S:Schema> { fn Read(&self) -> &[Instance<S>]; }
impl<S:Schema, B:BufferBacking<S>> ReadBuffer<S> for Buffer<S, B> { fn Read(&self) -> &[Instance<S>] { &self.Instances } }
pub trait WriteBuffer<S:Schema> { fn Write(&mut self, Instance:Instance<S>); }
impl<S:Schema, B:BufferBacking<S>> WriteBuffer<S> for Buffer<S, B> { fn Write(&mut self, Instance:Instance<S>) { self.Instances.push(Instance); } }
pub trait SeekBuffer<S:Schema> { fn Seek(&self, Index:usize) -> Option<&Instance<S>>; }
impl<S:Schema, B:BufferBacking<S>> SeekBuffer<S> for Buffer<S, B> { fn Seek(&self, Index:usize) -> Option<&Instance<S>> { self.Instances.get(Index) } }
pub trait StreamBuffer<S:Schema> { fn Stream(&self) -> impl Iterator<Item = &Instance<S>>; }
impl<S:Schema, B:BufferBacking<S>> StreamBuffer<S> for Buffer<S, B> { fn Stream(&self) -> impl Iterator<Item = &Instance<S>> { self.Instances.iter() } }
pub trait FoldBuffer<S:Schema> { fn Fold_Count(&self, Predicate:&dyn Fn(&Instance<S>) -> bool) -> usize; }
impl<S:Schema, B:BufferBacking<S>> FoldBuffer<S> for Buffer<S, B> { fn Fold_Count(&self, Predicate:&dyn Fn(&Instance<S>) -> bool) -> usize { self.Instances.iter().filter(|Each| Predicate(Each)).count() } }
pub trait IndexBuffer<S:Schema> { fn Index_Of(&self, ID:&str) -> Option<usize>; }
impl<S:Schema, B:BufferBacking<S>> IndexBuffer<S> for Buffer<S, B> { fn Index_Of(&self, ID:&str) -> Option<usize> { self.Instances.iter().position(|Each| Each.ID == ID) } }

/// Knowledge: the single encompassing owner (storage/backing/sharding/version/profile/provenance/measurement/validation/index); Buffer is its typed view/cursor/window.
pub struct Knowledge<S:Schema, B:BufferBacking<S> = VecBacking> {
	/// Known typed instances (storage).
	pub Instances:Vec<Instance<S>>,
	/// Schema/version label.
	pub Version:String,
	/// Build profile label.
	pub Profile:String,
	/// Provenance label.
	pub Provenance:String,
	/// Sharding label.
	pub Shard:String,
	Marker:std::marker::PhantomData<fn() -> B>,
}
impl<S:Schema, B:BufferBacking<S>> Default for Knowledge<S, B> { fn default() -> Self { Self { Instances:Vec::new(), Version:String::from("1"), Profile:String::from("All"), Provenance:String::new(), Shard:String::from("Default"), Marker:std::marker::PhantomData } } }
impl<S:Schema, B:BufferBacking<S>> Knowledge<S, B> {
	/// Creates an empty knowledge collection with default metadata.
	pub fn New() -> Self { Self::default() }
	/// Creates a knowledge collection from instances and metadata.
	pub fn From(Instances:Vec<Instance<S>>, Version:&str, Profile:&str, Provenance:&str, Shard:&str) -> Self { Self { Instances, Version:Version.to_string(), Profile:Profile.to_string(), Provenance:Provenance.to_string(), Shard:Shard.to_string(), Marker:std::marker::PhantomData } }
	/// Number of known instances.
	pub fn Len(&self) -> usize { self.Instances.len() }
	/// Whether the collection is empty.
	pub fn Is_Empty(&self) -> bool { self.Instances.is_empty() }
	/// Adds one instance.
	pub fn Push(&mut self, Instance:Instance<S>) { self.Instances.push(Instance); }
	/// Extends with another Knowledge collection's instances.
	pub fn Extend(&mut self, Other:Knowledge<S, B>) { self.Instances.extend(Other.Instances); }
	/// Merges another Knowledge collection, skipping duplicate ids.
	pub fn Merge(&mut self, Other:Knowledge<S, B>) { let Seen:std::collections::BTreeSet<String> = self.Instances.iter().map(|Each| Each.ID.clone()).collect(); for Each in Other.Instances { if !Seen.contains(&Each.ID) { self.Instances.push(Each); } } }
	/// Typed buffer view/cursor/window over the knowledge instances.
	pub fn View(&self) -> Buffer<S, B>
	where
		S::Row:Clone,
		S::Policy:Clone,
		S::Provenance:Clone,
	{
		Buffer::From(self.Instances.iter().map(|Each| Instance::With_Policy(Each.ID.clone(), Each.Row.clone(), Each.Policy.clone(), Each.Provenance.clone())).collect())
	}
	/// Validates unique ids and every instance through `Contract::Validate`.
	pub fn Validate(&self) -> Result<(), String> where S::Row:Clone {
		let mut Seen:std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
		for Each in &self.Instances { if !Seen.insert(Each.ID.as_str()) { return Err(format!("knowledge `{}`: duplicate instance `{}`", S::Name, Each.ID)); } Contract::Validate(Each)?; }
		Ok(())
	}
	/// Index of one instance id.
	pub fn Index_Of(&self, ID:&str) -> Option<usize> { self.Instances.iter().position(|Each| Each.ID == ID) }
	/// Projects every known row.
	pub fn Project(&self) -> Vec<S::Row> where S::Row:Clone { self.Instances.iter().map(|Each| Each.Row.clone()).collect() }
	/// Catalog measurement by node kind.
	pub fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();
		for Each in &self.Instances { *By_Kind.entry(Each.Kind.As_Str().to_string()).or_insert(0) += 1; }
		super::Graph::Evaluation { Nodes:self.Instances.len(), Edges:0, By_Kind, By_Relation:std::collections::BTreeMap::new() }
	}
	/// Describes the knowledge collection.
	pub fn Describe(&self) -> String { format!("knowledge {}: {} instances shard={} version={} profile={}", S::Name, self.Instances.len(), self.Shard, self.Version, self.Profile) }
}
/// Typed buffer aliases.
pub type CatalogBuffer<S> = Buffer<S, VecBacking>;
pub type WireBuffer<S> = Buffer<S, BytesBacking>;
pub type ProcessBuffer<S> = Buffer<S, VecBacking>;
pub type StreamBufferType<S> = Buffer<S, StreamBacking>;
pub type GraphBuffer<S> = Buffer<S, VecBacking>;
pub type EdgeBuffer<R> = Vec<super::Graph::Edge<R>>;
/// Buffer property marker trait.
pub trait BufferProperty { fn Name() -> &'static str; }

/// Layout markers: Row, Columnar, Packed, Sparse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct RowLayout;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ColumnarLayout;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct PackedLayout;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct SparseLayout;
/// Policy markers: Owned, Borrowed, Bounded, AppendOnly, Versioned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct OwnedPolicy;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct BorrowedPolicy;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct BoundedPolicy;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct AppendOnlyPolicy;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct VersionedPolicy;
/// Codec markers: Identity, HostedBoundary, CrossLanguage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct IdentityCodec;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct HostedBoundaryCodec;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct CrossLanguageCodec;
/// Provenance markers: UpstreamVersion, Profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct UpstreamVersionProvenance;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ProfileProvenance;
/// Measurement markers: Count, Weight, SupportScore, Coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct CountMeasurement;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct WeightMeasurement;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct SupportScoreMeasurement;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct CoverageMeasurement;
/// Capability markers: none or a capability label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct NoCapability;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct CapabilityLabel;
/// Cursor markers: Read, Write, Seek, Stream, Fold, Index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ReadCursor;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct WriteCursor;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct SeekCursor;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct StreamCursor;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct FoldCursor;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct IndexCursor;

/// Heterogeneous schema selector for mixed-schema buffers/catalogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AnySchema { Surface, TypeShape, Gap, Process, Relation, Handler, Effect, Provider, State, ObjectHandle, Command, WebviewMessage, ExternalProtocol, Derivation, Local }
impl AnySchema {
	/// Canonical schema name.
	pub const fn As_Str(self) -> &'static str { match self { AnySchema::Surface => "SurfaceDescriptor", AnySchema::TypeShape => "TypeShape", AnySchema::Gap => "Gap", AnySchema::Process => "Process", AnySchema::Relation => "Relation", AnySchema::Handler => "Handler", AnySchema::Effect => "Effect", AnySchema::Provider => "Provider", AnySchema::State => "State", AnySchema::ObjectHandle => "ObjectHandle", AnySchema::Command => "Command", AnySchema::WebviewMessage => "WebviewMessage", AnySchema::ExternalProtocol => "ExternalProtocol", AnySchema::Derivation => "Derivation", AnySchema::Local => "Local" } }
}
/// Heterogeneous schema list (tuple/HList) naming every schema in a mixed buffer.
pub trait SchemaList { fn Names() -> Vec<&'static str>; }
impl SchemaList for () { fn Names() -> Vec<&'static str> { Vec::new() } }
impl<S:Schema> SchemaList for (S,) { fn Names() -> Vec<&'static str> { vec![S::Name] } }
impl<A:Schema, B:Schema> SchemaList for (A, B) { fn Names() -> Vec<&'static str> { vec![A::Name, B::Name] } }
/// The typed Knowledge row: Knowledge is itself a Schema (rows are Instance<KnowledgeSchema>).
pub mod KnowledgeRow {
	/// One typed knowledge-catalog row: metadata/measurement of one Knowledge shard; storage stays with Store::Derived/redb/Hosted owners.
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		/// Stable knowledge identity.
		pub ID:String,
		/// Schema name the shard holds.
		pub Schema_Name:String,
		/// Schema/version label.
		pub Version:String,
		/// Build profile label.
		pub Profile:String,
		/// Shard label.
		pub Shard:String,
		/// Provenance label.
		pub Provenance:String,
		/// Measurement label/summary.
		pub Measurement:String,
		/// Number of known instances in the shard.
		pub Instances_Count:u32,
		/// Coverage label.
		pub Coverage:String,
		/// Portable weight.
		pub Weight:u32,
	}
}
/// The Knowledge schema: Knowledge collections are rows/views over the single Schema + Instance<S> primitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KnowledgeSchema;
impl super::Graph::Kind for KnowledgeSchema { type Row = KnowledgeRow::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Measurement; }
impl Schema for KnowledgeSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "Knowledge"; fn Columns() -> &'static [&'static str] { &["ID", "Schema_Name", "Version", "Profile", "Shard", "Provenance", "Measurement", "Instances_Count", "Coverage", "Weight"] } fn Validate(Row:&Self::Row) -> Result<(), String> { if Row.ID.trim().is_empty() || Row.Schema_Name.trim().is_empty() { return Err(format!("knowledge `{}`: id and schema name must be non-empty", Row.ID)); } if Row.Weight == 0 { return Err(format!("knowledge `{}`: weight must be positive", Row.ID)); } Ok(()) } }
/// Knowledge instance aliases: KnowledgeInstance / KnowledgeDescriptor = Instance<KnowledgeSchema>.
pub type KnowledgeInstance = Instance<KnowledgeSchema>;
pub type KnowledgeDescriptor = Instance<KnowledgeSchema>;

/// The typed Composition row: a compound/view over Schema + Instance<S> is itself a Schema row.
pub mod CompositionRow {
	/// One typed composition row.
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
	pub struct Struct { pub ID:String, pub Name:String, pub Members:Vec<String>, pub Schemas:Vec<String>, pub Shard:String, pub Version:String, pub Profile:String, pub Provenance:String, pub Measurement:String, pub Coverage:String, pub Weight:u32 }
}
/// The Composition schema (distinct from build-time Substrate::Compositional; no second primitive/store/registry).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CompositionSchema;
impl super::Graph::Kind for CompositionSchema { type Row = CompositionRow::Struct; const Kind:super::Graph::NodeKind::Enum = super::Graph::NodeKind::Enum::Measurement; }
impl Schema for CompositionSchema { type Policy = Policy::Struct; type Provenance = Provenance::Struct; const Name:&'static str = "Composition"; fn Columns() -> &'static [&'static str] { &["ID", "Name", "Members", "Schemas", "Shard", "Version", "Profile", "Provenance", "Measurement", "Coverage", "Weight"] } fn Validate(Row:&Self::Row) -> Result<(), String> { if Row.ID.trim().is_empty() || Row.Name.trim().is_empty() { return Err(format!("composition `{}`: id and name must be non-empty", Row.ID)); } if Row.Weight == 0 { return Err(format!("composition `{}`: weight must be positive", Row.ID)); } Ok(()) } }
/// Composition instance aliases: CompositionInstance / CompositionDescriptor / CompositeInstance = Instance<CompositionSchema>.
pub type CompositionInstance = Instance<CompositionSchema>;
pub type CompositionDescriptor = Instance<CompositionSchema>;
pub type CompositeInstance = Instance<CompositionSchema>;
/// Compound view aliases: Composition<S, B> = Composite<S, B> = Catalog<S, B> (union of Knowledge shards).
pub type Composition<S:Schema, B:BufferBacking<S> = VecBacking> = Catalog<S, B>;
pub type Composite<S:Schema, B:BufferBacking<S> = VecBacking> = Catalog<S, B>;

/// Composition operations over SchemaList/AnySchema (Compose/Join/Union/Merge/Shard/View/Project/Validate/Measure); views over Schema + Instance<S>.
pub mod CompositionView {
	/// One typed composition view.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct { pub ID:String, pub Name:String, pub Schemas:Vec<super::AnySchema>, pub Members:Vec<String>, pub Shard:String, pub Version:String, pub Profile:String, pub Provenance:String }
	/// Creates an empty composition view.
	pub fn New(ID:&str, Name:&str) -> Struct { Struct { ID:ID.to_string(), Name:Name.to_string(), Schemas:Vec::new(), Members:Vec::new(), Shard:String::from("Default"), Version:String::from("1"), Profile:String::from("All"), Provenance:String::new() } }
	/// Creates a composition from a typed schema list.
	pub fn From_Schema_List<L:super::SchemaList>(ID:&str, Name:&str) -> Struct { let mut Out = New(ID, Name); Out.Schemas = L::Names().into_iter().map(|Name| match Name { "SurfaceDescriptor" => super::AnySchema::Surface, "TypeShape" => super::AnySchema::TypeShape, "Gap" => super::AnySchema::Gap, "Process" => super::AnySchema::Process, "Relation" => super::AnySchema::Relation, "Handler" => super::AnySchema::Handler, "Effect" => super::AnySchema::Effect, "Provider" => super::AnySchema::Provider, "State" => super::AnySchema::State, "ObjectHandle" => super::AnySchema::ObjectHandle, "Command" => super::AnySchema::Command, "WebviewMessage" => super::AnySchema::WebviewMessage, "ExternalProtocol" => super::AnySchema::ExternalProtocol, "Derivation" => super::AnySchema::Derivation, _ => super::AnySchema::Local }).collect(); Out }
	/// Composes two views into one.
	pub fn Compose(Left:&Struct, Right:&Struct) -> Struct { let mut Out = Left.clone(); Out.Name = format!("{}+{}", Left.Name, Right.Name); Join(&mut Out, Right); Out }
	/// Joins another view into this one (members/schemas deduplicated).
	pub fn Join(Target:&mut Struct, Other:&Struct) { for Schema in &Other.Schemas { if !Target.Schemas.contains(Schema) { Target.Schemas.push(*Schema); } } for Member in &Other.Members { if !Target.Members.contains(Member) { Target.Members.push(Member.clone()); } } }
	/// Unions two views into a new view.
	pub fn Union(Left:&Struct, Right:&Struct) -> Struct { let mut Out = Left.clone(); Out.Name = format!("union({},{})", Left.Name, Right.Name); Join(&mut Out, Right); Out }
	/// Merges another view into this one.
	pub fn Merge(Target:&mut Struct, Other:&Struct) { Join(Target, Other); }
	/// Labels the view as one shard.
	pub fn Shard(Target:&mut Struct, Shard:&str) { Target.Shard = Shard.to_string(); }
	/// Views the composition as a CompositionRow::Struct.
	pub fn View(Target:&Struct) -> super::CompositionRow::Struct { super::CompositionRow::Struct { ID:Target.ID.clone(), Name:Target.Name.clone(), Members:Target.Members.clone(), Schemas:Target.Schemas.iter().map(|Each| Each.As_Str().to_string()).collect(), Shard:Target.Shard.clone(), Version:Target.Version.clone(), Profile:Target.Profile.clone(), Provenance:Target.Provenance.clone(), Measurement:format!("members={} schemas={}", Target.Members.len(), Target.Schemas.len()), Coverage:String::from("Supported"), Weight:1 } }
	/// Projects the member ids.
	pub fn Project(Target:&Struct) -> Vec<String> { Target.Members.clone() }
	/// Validates the composition identity and non-empty members.
	pub fn Validate(Target:&Struct) -> Result<(), String> { if Target.ID.trim().is_empty() || Target.Name.trim().is_empty() { return Err(String::from("composition: id and name must be non-empty")); } if Target.Members.is_empty() && Target.Schemas.is_empty() { return Err(format!("composition `{}`: needs at least one member or schema", Target.ID)); } Ok(()) }
	/// Measures the composition.
	pub fn Measure(Target:&Struct) -> String { format!("composition {} members={} schemas={} shard={} version={} profile={}", Target.ID, Target.Members.len(), Target.Schemas.len(), Target.Shard, Target.Version, Target.Profile) }
}
