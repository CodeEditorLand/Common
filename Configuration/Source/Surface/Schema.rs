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

/// All known instances of one schema (the Knowledge collection).
pub struct Catalog<S:Schema> {
	/// Every known typed instance.
	pub Instances:Vec<Instance<S>>,
}

/// Compatibility alias: `Knowledge<S>` is `Catalog<S>`.
pub type Knowledge<S> = Catalog<S>;

impl<S:Schema> Catalog<S> {
	/// Builds a catalog from typed instances.
	pub fn New(Instances:Vec<Instance<S>>) -> Self { Self { Instances } }
	/// Number of known instances.
	pub fn Len(&self) -> usize { self.Instances.len() }
	/// Whether the catalog is empty.
	pub fn Is_Empty(&self) -> bool { self.Instances.is_empty() }
	/// Adds one instance.
	pub fn Push(&mut self, Instance:Instance<S>) { self.Instances.push(Instance); }
	/// Projects every known row.
	pub fn Rows(&self) -> Vec<S::Row> where S::Row:Clone { self.Instances.iter().map(|Each| Each.Row.clone()).collect() }
	/// Validates unique ids and every instance through `Contract::Validate`.
	pub fn Validate(&self) -> Result<(), String>
	where
		S::Row:Clone,
	{
		let mut Seen:std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
		for Each in &self.Instances {
			if !Seen.insert(Each.ID.as_str()) { return Err(format!("catalog `{}`: duplicate instance `{}`", S::Name, Each.ID)); }
			Contract::Validate(Each)?;
		}
		Ok(())
	}
	/// Measures the catalog as one graph evaluation by node kind.
	pub fn Measure(&self) -> super::Graph::Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();
		for Each in &self.Instances { *By_Kind.entry(Each.Kind.As_Str().to_string()).or_insert(0) += 1; }
		super::Graph::Evaluation { Nodes:self.Instances.len(), Edges:0, By_Kind, By_Relation:std::collections::BTreeMap::new() }
	}
	/// Describes the catalog counts.
	pub fn Describe(&self) -> String { format!("catalog {}: {}", S::Name, self.Instances.len()) }
}

/// Concrete specialization aliases for every typed surface pattern.
pub type SurfaceDescriptor = Instance<SurfaceSchema>;
pub type TypeShape = Instance<TypeShapeSchema>;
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
	fn Transform(&self) -> Result<String, String> { self.Validate()?; Ok(self.Describe()) }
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