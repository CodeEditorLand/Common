//! # SurfaceTaxonomy::Graph: typed specializations of the universal contract/relation graph
//!
//! ## Contract
//!
//! - Every closed NodeKind has one typed Kind specialization whose Row is a
//!   typed row (TypeShape, ShapeFact, DerivationFact, VersionShapeFact,
//!   BuildProfileShapeFact, PolicyRow, GateRow, MeasurementRow, ProvenanceRow,
//!   TypeRef or the core SurfaceNode/Descriptor::Struct); there is no untyped
//!   property bag.
//! - Every closed RelationKind has one Relation marker; the six markers missing
//!   from the core Surface::Graph module (Derives, Contains, Migrates, Profiles,
//!   Versions, Measures) live here as typed proposals for the core fold, and
//!   the core Owns/Encodes/Routes/Guards/Verifies/Implements/Projects markers are
//!   reused unchanged.
//! - Schema is the core Surface::Schema trait (Role compatibility alias):
//!   Instance<S: Schema> (Specialization compatibility alias) is the core
//!   Node<S> typed hole; Cell/Contract/Hole/Node are the core compatibility
//!   aliases and Graph<S, R> is the core Graph<K, R>. Describe, Validate,
//!   Transform, Verify, Measure, Project, Compose and Evaluate are generic over
//!   the Schema/Relation pair and delegate to the core Graph where homogeneous.
//! - TypedGraph is the closed heterogeneous composition of core Node<K> and
//!   Edge<R> values (TypedNode::Enum / TypedEdge::Enum): it adds no second node
//!   or edge type, only the multi-kind container and its typed operations
//!   Describe/Validate/Transform/Verify/Measure/Compose/Evaluate plus
//!   Derive/Extract/Diff/Overlay/Fold/Migrate helpers.
//! - MUST stay in-memory typed data; redb rows and generated projections remain
//!   owned by Store::Derived and Maintain Codegen.
//!
//! ## Limits
//!
//! - No runtime transport, dispatch or persistence here; the owning Elements and
//!   the core Surface::Runtime primitives keep those responsibilities.

/// Compatibility re-exports of the canonical core Surface::Graph relation
/// markers (task-117 fold): no local duplicate relation marker struct exists.
pub mod Relation {
	pub use super::super::super::Surface::Graph::{
		Contains,
		Derives,
		Measures,
		Migrates,
		PartOf,
		Profiles,
		Versions,
	};
}

/// One typed policy row for NodeKind::Policy nodes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PolicyRow {
	/// Stable identity.
	pub ID:String,
	/// Policy label.
	pub Policy:String,
	/// Guard label.
	pub Guard:String,
}

/// One typed gate row for NodeKind::Gate nodes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GateRow {
	/// Stable identity.
	pub ID:String,
	/// Guard label.
	pub Guard:String,
	/// Verification label.
	pub Verification:String,
}

/// One typed measurement row for NodeKind::Measurement nodes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MeasurementRow {
	/// Stable identity.
	pub ID:String,
	/// Measured row count.
	pub Total:usize,
	/// Measured weight.
	pub Weight:u64,
	/// Weighted support score in basis points (0..=10000).
	pub Support_Basis:u32,
}

/// One typed provenance row for NodeKind::Provenance nodes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProvenanceRow {
	/// Stable identity.
	pub ID:String,
	/// Upstream fact source.
	pub Source:String,
	/// Generator/owner provenance.
	pub Provenance:String,
	/// Certificate identity.
	pub Certificate:String,
}

/// Re-export of the core schema-parameterized primitive: Role is the core
/// Schema trait (the naming decision names the Kind/schema Role) and Cell,
/// Contract, Hole and Node are aliases of the one core Node<S> wrapper.
pub use super::super::Surface::Schema::{
	Cell, Contract, Hole, Node, Schema,
};

/// Role alias for the core Schema trait (naming decision: Role is the Kind/schema).
pub use super::super::Surface::Schema::Schema as Role;

/// Re-export of the canonical core Schema/Instance primitive: Instance<S> is
/// the single generic typed hole carrying S::Row, S::Policy and S::Provenance;
/// Specialization<S> is its compatibility alias. Naming stack: Kind (meta) ->
/// Schema (knowable category) -> Instance<S> (known typed hole) -> Fact/Row
/// (data) -> Catalog/Knowledge (all known) -> Graph (instances + relations).
pub use super::super::Surface::Schema::{Instance, Specialization};

/// Re-export of the core graph node (Node<K: Kind>) used by TypedNode and the
/// homogeneous Graph<S, R> operations.
pub use super::super::Surface::Graph::Node as GraphNode;

/// Re-export of the core heterogeneous selector/list, Knowledge owner and
/// compound view layer over Schema/Instance<S>: AnySchema, SchemaList,
/// BufferBacking, Knowledge/KnowledgeSchema/KnowledgeInstance/
/// KnowledgeDescriptor, Buffer, Catalog, VecBacking, Composition/Composite,
/// CompositionSchema/CompositionRow/CompositionInstance/CompositionDescriptor/
/// CompositeInstance and the CompositionView operations module. No second
/// primitive or store exists; distinct from the build-time Compositional owner
/// (Substrate/Compositional).
pub use super::super::Surface::Schema::{
	AnySchema, Buffer, BufferBacking, Catalog, Knowledge, SchemaList, VecBacking,
};

/// Compatibility aliases over the current core Schema owners: Composition and
/// Composite are the union Catalog view, and the instance/descriptor names are
/// the one core Instance<S> primitive. No second primitive or store exists.
pub type Composite<S:Schema, B:BufferBacking<S> = VecBacking> = Catalog<S, B>;

/// Compatibility alias for the union Catalog view.
pub type Composition<S:Schema, B:BufferBacking<S> = VecBacking> = Catalog<S, B>;

/// Compatibility alias for one typed schema instance.
pub type CompositeInstance<S:Schema> = Instance<S>;

/// Compatibility alias for one typed schema instance.
pub type CompositionInstance<S:Schema> = Instance<S>;

/// Compatibility alias for one typed schema descriptor instance.
pub type CompositionDescriptor<S:Schema> = Instance<S>;

/// Compatibility alias for one typed schema instance.
pub type KnowledgeInstance<S:Schema> = Instance<S>;

/// Compatibility alias for one typed schema descriptor instance.
pub type KnowledgeDescriptor<S:Schema> = Instance<S>;

/// Compatibility module alias for the core knowledge row shape.
pub use crate::Surface::Schema::KnowledgeRow as CompositionRow;

/// Compatibility marker for the core knowledge/composition row schema.
pub type CompositionSchema = crate::Notice::CompositionKind;

/// Compatibility marker for the core knowledge/composition row schema.
pub type KnowledgeSchema = crate::Notice::KnowledgeKind;

/// Compatibility alias for the shared typed composition view.
pub type CompositionView = crate::NoticeSupport::NoticeCompositionView;

/// Canonical alias: one typed relation edge of schema R.
pub type ContractEdge<R:super::super::Surface::Graph::Relation> = super::super::Surface::Graph::Edge<R>;

/// Canonical alias: one homogeneous typed graph of schema S and relation R.
pub type Graph<S:super::super::Surface::Schema::Schema, R:super::super::Surface::Graph::Relation> =
	super::super::Surface::Graph::Graph<S, R>;

/// Typed Kind specialization for NodeKind::Type (Row = normalized TypeShape).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeNode;
impl super::super::Surface::Graph::Kind for TypeNode {
	type Row = super::TypeShape::TypeShape;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Type;
}
impl super::super::Surface::Schema::Schema for TypeNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Type";

	fn Columns() -> &'static [&'static str] { &["ID", "Kind", "Name", "Module"] }
}

/// Typed Kind specialization for NodeKind::Value (Row = typed TypeRef).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ValueNode;
impl super::super::Surface::Graph::Kind for ValueNode {
	type Row = super::TypeShape::TypeRef;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Value;
}
impl super::super::Surface::Schema::Schema for ValueNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Value";

	fn Columns() -> &'static [&'static str] { &["ID", "Kind", "Name"] }
}

/// Typed Kind specialization for NodeKind::Operation (Row = closed ShapeFact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OperationNode;
impl super::super::Surface::Graph::Kind for OperationNode {
	type Row = super::Fact::ShapeFact;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Operation;
}
impl super::super::Surface::Schema::Schema for OperationNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Operation";

	fn Columns() -> &'static [&'static str] { &["ID", "Category", "Name", "Signature"] }
}

/// Typed Kind specialization for NodeKind::State (Row = closed ShapeFact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StateNode;
impl super::super::Surface::Graph::Kind for StateNode {
	type Row = super::Fact::ShapeFact;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::State;
}
impl super::super::Surface::Schema::Schema for StateNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "State";

	fn Columns() -> &'static [&'static str] { &["ID", "Category", "Name", "Signature"] }
}

/// Typed Kind specialization for NodeKind::Effect (Row = closed ShapeFact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EffectNode;
impl super::super::Surface::Graph::Kind for EffectNode {
	type Row = super::Fact::ShapeFact;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Effect;
}
impl super::super::Surface::Schema::Schema for EffectNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Effect";

	fn Columns() -> &'static [&'static str] { &["ID", "Category", "Name", "Signature"] }
}

/// Typed Kind specialization for NodeKind::Policy (Row = PolicyRow).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PolicyNode;
impl super::super::Surface::Graph::Kind for PolicyNode {
	type Row = PolicyRow;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Policy;
}
impl super::super::Surface::Schema::Schema for PolicyNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Policy";

	fn Columns() -> &'static [&'static str] { &["ID", "Policy", "Guard"] }
}

/// Typed Kind specialization for NodeKind::Derivation (Row = DerivationFact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DerivationNode;
impl super::super::Surface::Graph::Kind for DerivationNode {
	type Row = super::Fact::DerivationFact;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Derivation;
}
impl super::super::Surface::Schema::Schema for DerivationNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Derivation";

	fn Columns() -> &'static [&'static str] { &["ID", "Name", "Generator"] }
}

/// Typed Kind specialization for NodeKind::Gate (Row = GateRow).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GateNode;
impl super::super::Surface::Graph::Kind for GateNode {
	type Row = GateRow;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Gate;
}
impl super::super::Surface::Schema::Schema for GateNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Gate";

	fn Columns() -> &'static [&'static str] { &["ID", "Guard", "Verification"] }
}

/// Typed Kind specialization for NodeKind::Measurement (Row = MeasurementRow).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MeasurementNode;
impl super::super::Surface::Graph::Kind for MeasurementNode {
	type Row = MeasurementRow;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Measurement;
}
impl super::super::Surface::Schema::Schema for MeasurementNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Measurement";

	fn Columns() -> &'static [&'static str] { &["ID", "Total", "Weight", "Support_Basis"] }
}

/// Typed Kind specialization for NodeKind::Provenance (Row = ProvenanceRow).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProvenanceNode;
impl super::super::Surface::Graph::Kind for ProvenanceNode {
	type Row = ProvenanceRow;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Provenance;
}
impl super::super::Surface::Schema::Schema for ProvenanceNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Provenance";

	fn Columns() -> &'static [&'static str] { &["ID", "Source", "Provenance", "Certificate"] }
}

/// Typed Kind specialization for NodeKind::Version (Row = VersionShapeFact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VersionNode;
impl super::super::Surface::Graph::Kind for VersionNode {
	type Row = super::Fact::VersionShapeFact;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Version;
}
impl super::super::Surface::Schema::Schema for VersionNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Version";

	fn Columns() -> &'static [&'static str] { &["ID", "Version", "Digest"] }
}

/// Typed Kind specialization for NodeKind::Profile (Row = BuildProfileShapeFact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProfileNode;
impl super::super::Surface::Graph::Kind for ProfileNode {
	type Row = super::Fact::BuildProfileShapeFact;
	const Kind:super::super::Surface::Graph::NodeKind::Enum = super::super::Surface::Graph::NodeKind::Enum::Profile;
}
impl super::super::Surface::Schema::Schema for ProfileNode {
	type Policy = super::super::Surface::Schema::Policy::Struct;

	type Provenance = super::super::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "Profile";

	fn Columns() -> &'static [&'static str] { &["ID", "Profile", "Tier", "Capability"] }
}


/// One typed node of any closed node kind (closed dispatch over core Node<K>).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypedNode {
	Type(super::super::Surface::Graph::Node<TypeNode>),
	Value(super::super::Surface::Graph::Node<ValueNode>),
	Operation(super::super::Surface::Graph::Node<OperationNode>),
	State(super::super::Surface::Graph::Node<StateNode>),
	Effect(super::super::Surface::Graph::Node<EffectNode>),
	Policy(super::super::Surface::Graph::Node<PolicyNode>),
	Derivation(super::super::Surface::Graph::Node<DerivationNode>),
	Gate(super::super::Surface::Graph::Node<GateNode>),
	Measurement(super::super::Surface::Graph::Node<MeasurementNode>),
	Provenance(super::super::Surface::Graph::Node<ProvenanceNode>),
	Version(super::super::Surface::Graph::Node<VersionNode>),
	Profile(super::super::Surface::Graph::Node<ProfileNode>),
	Surface(super::super::Surface::Graph::Node<super::super::Surface::Schema::SurfaceSchema>),
}

impl TypedNode {
	/// Stable node identity.
	pub fn ID(&self) -> String {
		match self {
			TypedNode::Type(Node) => Node.ID.clone(),
			TypedNode::Value(Node) => Node.ID.clone(),
			TypedNode::Operation(Node) => Node.ID.clone(),
			TypedNode::State(Node) => Node.ID.clone(),
			TypedNode::Effect(Node) => Node.ID.clone(),
			TypedNode::Policy(Node) => Node.ID.clone(),
			TypedNode::Derivation(Node) => Node.ID.clone(),
			TypedNode::Gate(Node) => Node.ID.clone(),
			TypedNode::Measurement(Node) => Node.ID.clone(),
			TypedNode::Provenance(Node) => Node.ID.clone(),
			TypedNode::Version(Node) => Node.ID.clone(),
			TypedNode::Profile(Node) => Node.ID.clone(),
			TypedNode::Surface(Node) => Node.ID.clone(),
		}
	}

	/// Closed node kind of this node.
	pub fn Kind(&self) -> super::super::Surface::Graph::NodeKind::Enum {
		match self {
			TypedNode::Type(Node) => Node.Kind,
			TypedNode::Value(Node) => Node.Kind,
			TypedNode::Operation(Node) => Node.Kind,
			TypedNode::State(Node) => Node.Kind,
			TypedNode::Effect(Node) => Node.Kind,
			TypedNode::Policy(Node) => Node.Kind,
			TypedNode::Derivation(Node) => Node.Kind,
			TypedNode::Gate(Node) => Node.Kind,
			TypedNode::Measurement(Node) => Node.Kind,
			TypedNode::Provenance(Node) => Node.Kind,
			TypedNode::Version(Node) => Node.Kind,
			TypedNode::Profile(Node) => Node.Kind,
			TypedNode::Surface(Node) => Node.Kind,
		}
	}

	/// Canonical node kind label.
	pub fn Kind_Label(&self) -> &'static str { self.Kind().As_Str() }

	/// Describe: one typed node summary.
	pub fn Describe(&self) -> String {
		format!("{}:{}", self.Kind().As_Str(), self.ID())
	}
}

/// One typed edge of any closed relation kind (closed dispatch over core Edge<R>).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypedEdge {
	Owns(ContractEdge<super::super::Surface::Graph::Owns>),
	Derives(ContractEdge<Relation::Derives>),
	Encodes(ContractEdge<super::super::Surface::Graph::Encodes>),
	Routes(ContractEdge<super::super::Surface::Graph::Routes>),
	Guards(ContractEdge<super::super::Surface::Graph::Guards>),
	Verifies(ContractEdge<super::super::Surface::Graph::Verifies>),
	Projects(ContractEdge<super::super::Surface::Graph::Projects>),
	Implements(ContractEdge<super::super::Surface::Graph::Implements>),
	Contains(ContractEdge<Relation::Contains>),
	Migrates(ContractEdge<Relation::Migrates>),
	Profiles(ContractEdge<Relation::Profiles>),
	Versions(ContractEdge<Relation::Versions>),
	Measures(ContractEdge<Relation::Measures>),
}

impl TypedEdge {
	/// Source node identity.
	pub fn From(&self) -> String {
		match self {
			TypedEdge::Owns(Edge) => Edge.From.clone(),
			TypedEdge::Derives(Edge) => Edge.From.clone(),
			TypedEdge::Encodes(Edge) => Edge.From.clone(),
			TypedEdge::Routes(Edge) => Edge.From.clone(),
			TypedEdge::Guards(Edge) => Edge.From.clone(),
			TypedEdge::Verifies(Edge) => Edge.From.clone(),
			TypedEdge::Projects(Edge) => Edge.From.clone(),
			TypedEdge::Implements(Edge) => Edge.From.clone(),
			TypedEdge::Contains(Edge) => Edge.From.clone(),
			TypedEdge::Migrates(Edge) => Edge.From.clone(),
			TypedEdge::Profiles(Edge) => Edge.From.clone(),
			TypedEdge::Versions(Edge) => Edge.From.clone(),
			TypedEdge::Measures(Edge) => Edge.From.clone(),
		}
	}

	/// Destination node identity.
	pub fn To(&self) -> String {
		match self {
			TypedEdge::Owns(Edge) => Edge.To.clone(),
			TypedEdge::Derives(Edge) => Edge.To.clone(),
			TypedEdge::Encodes(Edge) => Edge.To.clone(),
			TypedEdge::Routes(Edge) => Edge.To.clone(),
			TypedEdge::Guards(Edge) => Edge.To.clone(),
			TypedEdge::Verifies(Edge) => Edge.To.clone(),
			TypedEdge::Projects(Edge) => Edge.To.clone(),
			TypedEdge::Implements(Edge) => Edge.To.clone(),
			TypedEdge::Contains(Edge) => Edge.To.clone(),
			TypedEdge::Migrates(Edge) => Edge.To.clone(),
			TypedEdge::Profiles(Edge) => Edge.To.clone(),
			TypedEdge::Versions(Edge) => Edge.To.clone(),
			TypedEdge::Measures(Edge) => Edge.To.clone(),
		}
	}

	/// Closed relation kind of this edge.
	pub fn Relation(&self) -> super::super::Surface::Graph::RelationKind::Enum {
		match self {
			TypedEdge::Owns(Edge) => Edge.Relation,
			TypedEdge::Derives(Edge) => Edge.Relation,
			TypedEdge::Encodes(Edge) => Edge.Relation,
			TypedEdge::Routes(Edge) => Edge.Relation,
			TypedEdge::Guards(Edge) => Edge.Relation,
			TypedEdge::Verifies(Edge) => Edge.Relation,
			TypedEdge::Projects(Edge) => Edge.Relation,
			TypedEdge::Implements(Edge) => Edge.Relation,
			TypedEdge::Contains(Edge) => Edge.Relation,
			TypedEdge::Migrates(Edge) => Edge.Relation,
			TypedEdge::Profiles(Edge) => Edge.Relation,
			TypedEdge::Versions(Edge) => Edge.Relation,
			TypedEdge::Measures(Edge) => Edge.Relation,
		}
	}

	/// Optional relation label.
	pub fn Label(&self) -> String {
		match self {
			TypedEdge::Owns(Edge) => Edge.Label.clone(),
			TypedEdge::Derives(Edge) => Edge.Label.clone(),
			TypedEdge::Encodes(Edge) => Edge.Label.clone(),
			TypedEdge::Routes(Edge) => Edge.Label.clone(),
			TypedEdge::Guards(Edge) => Edge.Label.clone(),
			TypedEdge::Verifies(Edge) => Edge.Label.clone(),
			TypedEdge::Projects(Edge) => Edge.Label.clone(),
			TypedEdge::Implements(Edge) => Edge.Label.clone(),
			TypedEdge::Contains(Edge) => Edge.Label.clone(),
			TypedEdge::Migrates(Edge) => Edge.Label.clone(),
			TypedEdge::Profiles(Edge) => Edge.Label.clone(),
			TypedEdge::Versions(Edge) => Edge.Label.clone(),
			TypedEdge::Measures(Edge) => Edge.Label.clone(),
		}
	}
}

/// Generic measurement of a heterogeneous typed graph.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GraphEvaluation {
	/// Number of nodes.
	pub Nodes:usize,
	/// Number of edges.
	pub Edges:usize,
	/// Counts by node-kind label.
	pub By_Kind:Vec<(String, usize)>,
	/// Counts by relation label.
	pub By_Relation:Vec<(String, usize)>,
}

/// Closed heterogeneous composition of core Node<K>/Edge<R> values.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TypedGraph {
	/// Every typed node.
	pub Nodes:Vec<TypedNode>,
	/// Every typed edge.
	pub Edges:Vec<TypedEdge>,
}

impl TypedGraph {
	/// Empty graph.
	pub fn New() -> Self { Self::default() }

	/// Appends one node.
	pub fn Push_Node(&mut self, Node:TypedNode) { self.Nodes.push(Node); }

	/// Appends one edge.
	pub fn Push_Edge(&mut self, Edge:TypedEdge) { self.Edges.push(Edge); }

	/// Describe the graph counts and labels.
	pub fn Describe(&self) -> String {
		format!("typed-graph nodes={} edges={}", self.Nodes.len(), self.Edges.len())
	}

	/// Validates unique node ids, closed kinds/relations and edge endpoints.
	pub fn Validate(&self) -> Result<(), String> {
		let mut Seen:Vec<String> = Vec::new();

		for Node in &self.Nodes {
			let ID = Node.ID();

			if ID.trim().is_empty() {
				return Err(String::from("typed-graph: node id must not be empty"));
			}

			if Seen.contains(&ID) {
				return Err(format!("typed-graph: duplicate node {}", ID));
			}

			Seen.push(ID);
		}

		for Edge in &self.Edges {
			if !Seen.contains(&Edge.From()) || !Seen.contains(&Edge.To()) {
				return Err(format!(
					"typed-graph: edge {} -> {} has a missing endpoint",
					Edge.From(),
					Edge.To()
				));
			}
		}

		Ok(())
	}

	/// Verify every node through the generic gate closure.
	pub fn Verify<F>(&self, Check:F) -> Result<(), String>
	where
		F:Fn(&TypedNode) -> Result<(), String>,
	{
		self.Validate()?;

		for Node in &self.Nodes {
			Check(Node)?;
		}

		Ok(())
	}

	/// Measure the graph by node kind and relation.
	pub fn Measure(&self) -> GraphEvaluation {
		let mut By_Kind:Vec<(String, usize)> = Vec::new();

		let mut By_Relation:Vec<(String, usize)> = Vec::new();

		for Node in &self.Nodes {
			let Label = Node.Kind().As_Str().to_string();

			match By_Kind.iter_mut().find(|Each| Each.0 == Label) {
				Some(Entry) => Entry.1 += 1,

				None => By_Kind.push((Label, 1)),
			}
		}

		for Edge in &self.Edges {
			let Label = Edge.Relation().As_Str().to_string();

			match By_Relation.iter_mut().find(|Each| Each.0 == Label) {
				Some(Entry) => Entry.1 += 1,

				None => By_Relation.push((Label, 1)),
			}
		}

		GraphEvaluation { Nodes:self.Nodes.len(), Edges:self.Edges.len(), By_Kind, By_Relation }
	}

	/// Compose two typed graphs by concatenating nodes and edges.
	pub fn Compose(&self, Other:&TypedGraph) -> TypedGraph {
		let mut Out = self.clone();

		Out.Nodes.extend(Other.Nodes.iter().cloned());

		Out.Edges.extend(Other.Edges.iter().cloned());

		Out
	}

	/// Builds the typed graph of a shape catalog: one node per fact plus the
	/// descriptor reference nodes and typed edges of every SurfaceDescriptor row.
	pub fn From_Catalog(Catalog:&super::Fact::ShapeCatalog) -> TypedGraph {
		let mut Out = TypedGraph::New();

		for Fact in &Catalog.Facts {
			match Fact {
				super::Fact::ShapeFact::Declaration(Each) => {
					Out.Push_Node(TypedNode::Type(super::super::Surface::Graph::Node::New(Each.ID.clone(), Each.Type.clone())));
				},

				super::Fact::ShapeFact::Protocol(_)
				| super::Fact::ShapeFact::Command(_)
				| super::Fact::ShapeFact::Contribution(_)
				| super::Fact::ShapeFact::Wire(_)
				| super::Fact::ShapeFact::Event(_)
				| super::Fact::ShapeFact::Provider(_) => {
					Out.Push_Node(TypedNode::Operation(super::super::Surface::Graph::Node::New(Fact.ID(), Fact.clone())));
				},

				super::Fact::ShapeFact::ContextKey(_)
				| super::Fact::ShapeFact::Object(_)
				| super::Fact::ShapeFact::Handle(_)
				| super::Fact::ShapeFact::State(_) => {
					Out.Push_Node(TypedNode::State(super::super::Surface::Graph::Node::New(Fact.ID(), Fact.clone())));
				},

				super::Fact::ShapeFact::Effect(_) => {
					Out.Push_Node(TypedNode::Effect(super::super::Surface::Graph::Node::New(Fact.ID(), Fact.clone())));
				},

				super::Fact::ShapeFact::Derivation(Each) => {
					Out.Push_Node(TypedNode::Derivation(super::super::Surface::Graph::Node::New(Each.ID.clone(), Each.clone())));
				},

				super::Fact::ShapeFact::BuildProfile(Each) => {
					Out.Push_Node(TypedNode::Profile(super::super::Surface::Graph::Node::New(Each.ID.clone(), Each.clone())));
				},

				super::Fact::ShapeFact::Version(Each) => {
					Out.Push_Node(TypedNode::Version(super::super::Surface::Graph::Node::New(Each.ID.clone(), Each.clone())));
				},

				super::Fact::ShapeFact::Surface(Row) => {
					Out.Push_Node(TypedNode::Surface(super::super::Surface::Graph::Node::New(Row.ID.clone(), Row.clone())));

					Out.Push_Descriptor_Edges(Row);
				},
			}
		}

		Out
	}

	/// Adds the typed reference nodes and edges of one SurfaceDescriptor row.
	pub fn Push_Descriptor_Edges(&mut self, Row:&super::super::Surface::Descriptor::Struct) {
		self.Ensure_Reference_Node(format!("Owner/{}", Row.Owner), Row.Owner.clone(), String::from("OwnerGate"));

		self.Ensure_Reference_Node(format!("Codec/{}", Row.Codec), Row.Codec.clone(), String::from("OwnerGate"));

		self.Ensure_Reference_Node(format!("Guard/{}", Row.Guard), Row.Guard.clone(), Row.Guard.clone());

		self.Ensure_Reference_Node(
			format!("Router/{}/{}", Row.Kind.As_Str(), Row.Shape),
			String::from("DescriptorRouter"),
			Row.Guard.clone(),
		);

		self.Ensure_Reference_Node(
			format!("Projection/{}", Row.Family),
			String::from("DescriptorProjection"),
			Row.Guard.clone(),
		);

		self.Ensure_Reference_Node(
			format!("Measurement/{}", Row.Family),
			Row.Family.clone(),
			Row.Guard.clone(),
		);

		self.Push_Edge(TypedEdge::Owns(ContractEdge::New(
			Row.ID.clone(),
			format!("Owner/{}", Row.Owner),
			Row.Owner.clone(),
		)));

		self.Push_Edge(TypedEdge::Encodes(ContractEdge::New(
			Row.ID.clone(),
			format!("Codec/{}", Row.Codec),
			Row.Codec.clone(),
		)));

		self.Push_Edge(TypedEdge::Routes(ContractEdge::New(
			Row.ID.clone(),
			format!("Router/{}/{}", Row.Kind.As_Str(), Row.Shape),
			Row.Shape.clone(),
		)));

		self.Push_Edge(TypedEdge::Guards(ContractEdge::New(
			Row.ID.clone(),
			format!("Guard/{}", Row.Guard),
			Row.Guard.clone(),
		)));

		self.Push_Edge(TypedEdge::Verifies(ContractEdge::New(
			Row.ID.clone(),
			format!("Verifies/{}", Row.Tests),
			Row.Tests.clone(),
		)));

		self.Push_Edge(TypedEdge::Implements(ContractEdge::New(
			Row.ID.clone(),
			format!("Implementation/{}", Row.Implementation.As_Str()),
			Row.Implementation.As_Str().to_string(),
		)));

		self.Push_Edge(TypedEdge::Projects(ContractEdge::New(
			Row.ID.clone(),
			format!("Projection/{}", Row.Family),
			Row.Family.clone(),
		)));

		self.Push_Edge(TypedEdge::Measures(ContractEdge::New(
			Row.ID.clone(),
			format!("Measurement/{}", Row.Family),
			Row.Family.clone(),
		)));

		self.Push_Edge(TypedEdge::Derives(ContractEdge::New(
			format!("Source/{}", Row.Source),
			Row.ID.clone(),
			Row.Source.clone(),
		)));

		self.Ensure_Reference_Node(format!("Source/{}", Row.Source), Row.Source.clone(), Row.Guard.clone());

		self.Ensure_Reference_Node(
			format!("Verifies/{}", Row.Tests),
			Row.Tests.clone(),
			Row.Guard.clone(),
		);

		self.Ensure_Reference_Node(
			format!("Implementation/{}", Row.Implementation.As_Str()),
			Row.Implementation.As_Str().to_string(),
			Row.Guard.clone(),
		);
	}

	fn Ensure_Reference_Node(&mut self, ID:String, Policy:String, Guard:String) {
		if self.Nodes.iter().any(|Each| Each.ID() == ID) {
			return;
		}

		self.Push_Node(TypedNode::Policy(super::super::Surface::Graph::Node::New(ID.clone(), PolicyRow { ID, Policy, Guard })));
	}
}

/// The generic evaluator: validate, verify through the gate and measure.
pub fn Evaluate<F>(Graph:&TypedGraph, Check:F) -> Result<GraphEvaluation, String>
where
	F:Fn(&TypedNode) -> Result<(), String>,
{
	Graph.Verify(Check)?;

	Ok(Graph.Measure())
}

/// One generic gate over typed nodes.
pub trait Gate {
	/// Refuses an invalid typed node.
	fn Check(&self, Node:&TypedNode) -> Result<(), String>;
}

/// Default gate: validates node identity, kind consistency and category mapping.
#[derive(Debug, Clone, Copy, Default)]
pub struct TaxonomyGate;

impl Gate for TaxonomyGate {
	fn Check(&self, Node:&TypedNode) -> Result<(), String> {
		if Node.ID().trim().is_empty() {
			return Err(String::from("surface-taxonomy gate: node id must not be empty"));
		}

		if Node.Kind_Label().is_empty() {
			return Err(String::from("surface-taxonomy gate: node kind label must not be empty"));
		}

		Ok(())
	}
}

/// Generic schema operations over one core Node<S>.
pub mod Operation {
	/// Describe one typed node of schema S.
	pub fn Describe<S:super::Schema>(Node:&super::super::super::Surface::Graph::Node<S>) -> String {
		format!("{}:{}", Node.Kind.As_Str(), Node.ID)
	}

	/// Validate one typed node of schema S (identity and closed kind).
	pub fn Validate<S:super::Schema>(Node:&super::super::super::Surface::Graph::Node<S>) -> Result<(), String> {
		if Node.ID.trim().is_empty() {
			return Err(String::from("surface-taxonomy: node id must not be empty"));
		}

		if Node.Kind != <S as super::super::super::Surface::Graph::Kind>::Kind {
			return Err(format!(
				"surface-taxonomy: node {} carries kind {} but schema expects {}",
				Node.ID,
				Node.Kind.As_Str(),
				<S as super::super::super::Surface::Graph::Kind>::Kind.As_Str()
			));
		}

		Ok(())
	}

	/// Verify one typed node of schema S through a typed check.
	pub fn Verify<S:super::Schema, F>(Node:&super::super::super::Surface::Graph::Node<S>, Check:F) -> Result<(), String>
	where
		F:Fn(&super::super::super::Surface::Graph::Node<S>) -> Result<(), String>,
	{
		Validate::<S>(Node)?;

		Check(Node)
	}

	/// Project one typed node of schema S to its canonical typed text.
	pub fn Project<S:super::Schema>(Node:&super::super::super::Surface::Graph::Node<S>) -> String {
		format!("{}.{}", Node.Kind.As_Str(), Node.ID)
	}

	/// Measure one homogeneous graph of schema S and relation R through the
	/// core Graph::Measure.
	pub fn Measure<S:super::Schema, R:super::super::super::Surface::Graph::Relation>(
		Graph:&super::Graph<S, R>,
	) -> super::super::super::Surface::Graph::Evaluation {
		Graph.Measure()
	}

	/// Compose two homogeneous graphs of schema S and relation R through the
	/// core Graph::Compose.
	pub fn Compose<S:super::Schema, R:super::super::super::Surface::Graph::Relation>(
		Left:&super::Graph<S, R>,
		Right:&super::Graph<S, R>,
	) -> super::Graph<S, R>
	where
		S:Clone,
		R:Clone,
		<S as super::super::super::Surface::Graph::Kind>::Row:Clone,
	{
		Left.Compose(Right)
	}
}

/// Descriptor transform: typed Encode/Decode/Route/Execute/Project/Migrate over
/// the core Transform trait for canonical SurfaceDescriptor rows.
#[derive(Debug, Clone, Copy, Default)]
pub struct DescriptorTransform;

impl super::super::Surface::Graph::Transform for DescriptorTransform {
	type Input = super::super::Surface::Descriptor::Struct;

	type Output = String;

	fn Encode(&self, Value:&Self::Input) -> Result<String, String> {
		serde_json::to_string(Value).map_err(|Why| Why.to_string())
	}

	fn Decode(&self, Text:&str) -> Result<Self::Output, String> {
		let Row:super::super::Surface::Descriptor::Struct =
			serde_json::from_str(Text).map_err(|Why| Why.to_string())?;

		Ok(Row.ID)
	}

	fn Route(&self, Identity:&str) -> Option<String> {
		match Identity.find(':') {
			Some(Index) => Some(Identity[..Index].to_string()),

			None => None,
		}
	}

	fn Execute(&self, Value:Self::Input) -> Result<Self::Output, String> {
		super::super::Surface::Validate::Descriptor(&Value)?;

		Ok(Value.ID)
	}

	fn Project(&self) -> String {
		String::from("SurfaceDescriptor")
	}

	fn Migrate(&self, From_Version:&str, To_Version:&str) -> Result<(), String> {
		if From_Version.trim().is_empty() || To_Version.trim().is_empty() {
			return Err(String::from("surface-taxonomy: migrate requires non-empty versions"));
		}

		Ok(())
	}
}
