//! # Surface::Graph: the universal typed contract/relation graph primitive
//!
//! ## Contract
//!
//! - `Kind` and `Relation` are the closed typed families: `NodeKind::Enum`
//!   (`Type`, `Value`, `Operation`, `State`, `Effect`, `Policy`, `Derivation`,
//!   `Gate`, `Measurement`, `Provenance`, `Version`, `Profile`,
//!   `SurfaceBoundary`) and `RelationKind::Enum` (`Owns`, `Derives`, `Encodes`,
//!   `Routes`, `Guards`, `Verifies`, `Projects`, `Implements`, `Contains`,
//!   `Migrates`, `Profiles`, `Versions`, `Measures`).
//! - `Node<K: Kind>` and `Edge<R: Relation>` are the only graph elements;
//!   `Graph<K, R>` owns them and the generic operations `Describe`,
//!   `Validate`, `Transform` (encode/decode/route/execute/project/migrate),
//!   `Verify`, `Measure` and `Compose`, plus one generic `Evaluate`.
//! - `Surface<P: SurfacePattern>` / `Bridge<P: CommunicationPattern>` /
//!   `Descriptor::Struct` are specializations: `SurfaceNode` implements `Kind`
//!   with `Kind = NodeKind::Enum::SurfaceBoundary` and `Row = Descriptor::Struct`,
//!   and `Owns`/`Encodes`/`Routes`/`Guards`/`Verifies`/`Implements`/`Projects`
//!   edges relate descriptor rows to owners, codecs, routers, gates, tests and
//!   projections; no parallel graph abstraction exists.
//! - `MUST` stay typed: every node carries its typed row, never an untyped
//!   property bag; closed enums come from `NodeKind`/`RelationKind`.
//!
//! ## Limits
//!
//! - In-memory typed graph only; redb rows and generated projections remain
//!   owned by `Store::Derived` and the Maintain Codegen owners.

/// Closed node-kind family.
pub mod NodeKind {
	/// One node kind of the universal contract graph.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		Type,
		Value,
		Operation,
		State,
		Effect,
		Policy,
		Derivation,
		Gate,
		Measurement,
		Provenance,
		Version,
		Profile,
		SurfaceBoundary,
		Process,
	}

	impl Enum {
		/// Every node kind in stable order.
		pub const ALL:&[Enum] = &[
			Enum::Type,
			Enum::Value,
			Enum::Operation,
			Enum::State,
			Enum::Effect,
			Enum::Policy,
			Enum::Derivation,
			Enum::Gate,
			Enum::Measurement,
			Enum::Provenance,
			Enum::Version,
			Enum::Profile,
			Enum::SurfaceBoundary,
			Enum::Process,
		];

		/// Canonical node-kind label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Type => "Type",
				Enum::Value => "Value",
				Enum::Operation => "Operation",
				Enum::State => "State",
				Enum::Effect => "Effect",
				Enum::Policy => "Policy",
				Enum::Derivation => "Derivation",
				Enum::Gate => "Gate",
				Enum::Measurement => "Measurement",
				Enum::Provenance => "Provenance",
				Enum::Version => "Version",
				Enum::Profile => "Profile",
				Enum::SurfaceBoundary => "SurfaceBoundary",
				Enum::Process => "Process",
			}
		}

		/// Parses the canonical node-kind label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
	}

	impl Default for Enum {
		fn default() -> Self { Self::Type }
	}
}

/// Closed relation family.
pub mod RelationKind {
	/// One typed edge relation of the universal contract graph.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		Owns,
		Derives,
		Encodes,
		Routes,
		Guards,
		Verifies,
		Projects,
		Implements,
		Contains,
		Migrates,
		Profiles,
		Versions,
		Measures,
		Hosts,
		Runs,
		Supports,
		PartOf,
	}

	impl Enum {
		/// Every relation in stable order.
		pub const ALL:&[Enum] = &[
			Enum::Owns,
			Enum::Derives,
			Enum::Encodes,
			Enum::Routes,
			Enum::Guards,
			Enum::Verifies,
			Enum::Projects,
			Enum::Implements,
			Enum::Contains,
			Enum::Migrates,
			Enum::Profiles,
			Enum::Versions,
			Enum::Measures,
			Enum::Hosts,
			Enum::Runs,
			Enum::Supports,
			Enum::PartOf,
		];

		/// Canonical relation label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Owns => "Owns",
				Enum::Derives => "Derives",
				Enum::Encodes => "Encodes",
				Enum::Routes => "Routes",
				Enum::Guards => "Guards",
				Enum::Verifies => "Verifies",
				Enum::Projects => "Projects",
				Enum::Implements => "Implements",
				Enum::Contains => "Contains",
				Enum::Migrates => "Migrates",
				Enum::Profiles => "Profiles",
				Enum::Versions => "Versions",
				Enum::Measures => "Measures",
				Enum::Hosts => "Hosts",
				Enum::Runs => "Runs",
				Enum::Supports => "Supports",
				Enum::PartOf => "PartOf",
			}
		}

		/// Parses the canonical relation label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
	}

	impl Default for Enum {
		fn default() -> Self { Self::Owns }
	}
}

/// A typed node kind carrying its typed row.
pub trait Kind:'static {
	/// The typed row of this node kind.
	type Row:std::fmt::Debug + Clone + PartialEq + Eq;

	/// The closed node kind.
	const Kind:NodeKind::Enum;
}

/// A typed relation family.
pub trait Relation:'static {
	/// The closed relation.
	const Relation:RelationKind::Enum;
}

/// Marker subject binding one graph node kind to its canonical Notice row.
pub struct NodeKindSubject<K:Kind> {
	Marker:std::marker::PhantomData<fn() -> K>,
}

impl<K> Clone for NodeKindSubject<K> {
	fn clone(&self) -> Self { Self { Marker:std::marker::PhantomData } }
}

impl<K> Copy for NodeKindSubject<K> {}

impl<K> std::fmt::Debug for NodeKindSubject<K> {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str("NodeKindSubject")
	}
}

impl<K> PartialEq for NodeKindSubject<K> {
	fn eq(&self, _Other:&Self) -> bool { true }
}

impl<K> Eq for NodeKindSubject<K> {}

impl<K> Default for NodeKindSubject<K> {
	fn default() -> Self { Self { Marker:std::marker::PhantomData } }
}

impl<K:Kind> crate::Notice::Kind for NodeKindSubject<K> {
	type Body = K::Row;
	type Status = crate::Notice::NoticeStatus::Enum;
	type Authority = String;
	type Rule = String;
	type Origin = String;
	type Measure = u32;
	type Context = String;
	type Link = String;
	type Ability = String;
	type View = String;
	type Store = String;
	type Layout = String;
	type Wire = String;
	type Shape = String;
	type Channel = crate::Notice::Channel;
	type Facets = crate::Notice::NoFacets;
	const Name:&'static str = "GraphNode";
}

/// One typed node of the universal contract graph: a canonical Notice row.
pub type Node<K:Kind> = crate::Notice::Notice<NodeKindSubject<K>>;

impl<K:Kind> crate::Notice::Notice<NodeKindSubject<K>> {
	/// Builds one typed node with its kind fixed by `K`.
	pub fn New(ID:String, Row:K::Row) -> Self { Self::From_Body(ID, Row) }

	/// The closed node kind of this node type.
	pub fn Kind_Of(&self) -> NodeKind::Enum { K::Kind }
}

/// One typed edge of the universal contract graph: the canonical Notice Link row.
pub type Edge<R:Relation> = crate::Notice::Link<R>;

impl<R:Relation> crate::Notice::Notice<crate::Notice::RelationKind<R>> {
	/// Builds one typed edge with its relation fixed by `R`.
	pub fn New(From:String, To:String, Label:String) -> Self {
		Self::From_Body(
			format!("{From}->{To}"),
			crate::Surface::Schema::RelationRow::Struct {
				From,
				To,
				Relation:R::Relation,
				Label,
			},
		)
	}
}

impl<R:'static> std::ops::Deref for crate::Notice::Notice<crate::Notice::RelationKind<R>> {
	type Target = crate::Surface::Schema::RelationRow::Struct;
	fn deref(&self) -> &Self::Target { &self.Body }
}

impl<R:'static> std::ops::DerefMut for crate::Notice::Notice<crate::Notice::RelationKind<R>> {
	fn deref_mut(&mut self) -> &mut Self::Target { &mut self.Body }
}

/// One typed contract/relation graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph<K:Kind, R:Relation> {
	/// Every node.
	pub Nodes:Vec<Node<K>>,

	/// Every edge.
	pub Edges:Vec<Edge<R>>,
}

/// The generic transform operations of one node kind.
pub trait Transform {
	/// Input value.
	type Input;

	/// Output value.
	type Output;

	/// Encode one value.
	fn Encode(&self, Value:&Self::Input) -> Result<String, String>;

	/// Decode one value.
	fn Decode(&self, Text:&str) -> Result<Self::Output, String>;

	/// Route one identity.
	fn Route(&self, Identity:&str) -> Option<String>;

	/// Execute one value.
	fn Execute(&self, Value:Self::Input) -> Result<Self::Output, String>;

	/// Project the row for the typed projection.
	fn Project(&self) -> String;

	/// Migrate a row between versions.
	fn Migrate(&self, From_Version:&str, To_Version:&str) -> Result<(), String>;
}

/// Generic measurement of one typed graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
	/// Number of nodes.
	pub Nodes:usize,

	/// Number of edges.
	pub Edges:usize,

	/// Counts by node-kind label.
	pub By_Kind:std::collections::BTreeMap<String, usize>,

	/// Counts by relation label.
	pub By_Relation:std::collections::BTreeMap<String, usize>,
}

impl<K:Kind, R:Relation> Graph<K, R> {
	/// Describe the graph counts and labels.
	pub fn Describe(&self) -> String {
		format!("contract-graph nodes={} edges={}", self.Nodes.len(), self.Edges.len())
	}

	/// Validate unique node ids, closed kinds and edge endpoints.
	pub fn Validate(&self) -> Result<(), String> {
		let mut Seen:std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();

		for Node in &self.Nodes {
			if Node.NoticeId.trim().is_empty() {
				return Err(String::from("contract-graph: node id must not be empty"));
			}

			if !Seen.insert(Node.NoticeId.as_str()) {
				return Err(format!("contract-graph: duplicate node `{}`", Node.NoticeId));
			}
		}

		for Edge in &self.Edges {
			if !Seen.contains(Edge.Body.From.as_str()) || !Seen.contains(Edge.Body.To.as_str()) {
				return Err(format!(
					"contract-graph: edge `{}` -> `{}` has a missing endpoint",
					Edge.Body.From, Edge.Body.To
				));
			}
		}

		Ok(())
	}

	/// Verify every node through the generic gate.
	pub fn Verify<F>(&self, Check:F) -> Result<(), String>
	where
		F:Fn(&Node<K>) -> Result<(), String>,
	{
		self.Validate()?;

		for Node in &self.Nodes {
			Check(Node)?;
		}

		Ok(())
	}

	/// Measure the graph by node kind and relation.
	pub fn Measure(&self) -> Evaluation {
		let mut By_Kind = std::collections::BTreeMap::new();

		let mut By_Relation = std::collections::BTreeMap::new();

		for Node in &self.Nodes {
			let _ = Node;
			*By_Kind.entry(K::Kind.As_Str().to_string()).or_insert(0) += 1;
		}

		for Edge in &self.Edges {
			let _ = Edge;
			*By_Relation.entry(R::Relation.As_Str().to_string()).or_insert(0) += 1;
		}

		Evaluation { Nodes:self.Nodes.len(), Edges:self.Edges.len(), By_Kind, By_Relation }
	}

	/// Compose two graphs by concatenating nodes and edges.
	pub fn Compose(&self, Other:&Graph<K, R>) -> Graph<K, R>
	where
		K::Row:Clone,
		K:Clone,
		R:Clone,
	{
		let mut Nodes = self.Nodes.clone();

		Nodes.extend(Other.Nodes.iter().cloned());

		let mut Edges = self.Edges.clone();

		Edges.extend(Other.Edges.iter().cloned());

		Graph { Nodes, Edges }
	}
}

/// Generic evaluator: validate, verify through the gate and measure.
pub fn Evaluate<K:Kind, R:Relation, F>(
	Graph:&Graph<K, R>,
	Check:F,
) -> Result<Evaluation, String>
where
	F:Fn(&Node<K>) -> Result<(), String>,
{
	Graph.Verify(Check)?;

	Ok(Graph.Measure())
}

/// The canonical SurfaceDescriptor node kind: `Surface<P>` rows specialize `Kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SurfaceNode;

impl Kind for SurfaceNode {
	type Row = super::Descriptor::Struct;

	const Kind:NodeKind::Enum = NodeKind::Enum::SurfaceBoundary;
}

/// The canonical ownership relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Owns;
impl Relation for Owns { const Relation:RelationKind::Enum = RelationKind::Enum::Owns; }

/// The canonical encoding relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Encodes;
impl Relation for Encodes { const Relation:RelationKind::Enum = RelationKind::Enum::Encodes; }

/// The canonical routing relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Routes;
impl Relation for Routes { const Relation:RelationKind::Enum = RelationKind::Enum::Routes; }

/// The canonical guard relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Guards;
impl Relation for Guards { const Relation:RelationKind::Enum = RelationKind::Enum::Guards; }

/// The canonical verification relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Verifies;
impl Relation for Verifies { const Relation:RelationKind::Enum = RelationKind::Enum::Verifies; }

/// The canonical implementation relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Implements;
impl Relation for Implements { const Relation:RelationKind::Enum = RelationKind::Enum::Implements; }

/// The canonical projection relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Projects;
impl Relation for Projects { const Relation:RelationKind::Enum = RelationKind::Enum::Projects; }

/// Build one canonical SurfaceDescriptor graph node per descriptor row.
pub fn Surface_Nodes(Rows:&[super::Descriptor::Struct]) -> Vec<Node<SurfaceNode>> {
	Rows.iter()
		.cloned()
		.map(|Row| Node::New(Row.ID.clone(), Row))
		.collect()
}

/// Build the canonical ownership edges from descriptor owner labels to owner nodes.
pub fn Surface_Owner_Edges(Rows:&[super::Descriptor::Struct]) -> Vec<Edge<Owns>> {
	let mut Edges:Vec<Edge<Owns>> = Vec::new();

	for Row in Rows {
		Edges.push(Edge::New(Row.ID.clone(), format!("Owner/{}", Row.Owner), Row.Owner.clone()));
	}

	Edges
}
/// Canonical alias: one typed contract node.
pub type Contract<K:Kind> = Node<K>;

/// Canonical alias: one typed contract relation edge.
pub type ContractEdge<R:Relation> = Edge<R>;

impl<P:super::Pattern::SurfacePattern> super::Runtime::Surface<P> {
	/// Project this surface as one typed contract node of the universal graph.
	pub fn Contract(&self) -> Node<SurfaceNode> {
		Node::New(self.Descriptor.ID.clone(), self.Descriptor.clone())
	}
}

impl<P:super::Pattern::CommunicationPattern> super::Runtime::Bridge<P> {
	/// Project this bridge as one typed contract node of the universal graph.
	pub fn Contract(&self) -> Node<SurfaceNode> { self.Inner.Contract() }
}
/// The canonical derivation relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Derives;
impl Relation for Derives { const Relation:RelationKind::Enum = RelationKind::Enum::Derives; }

/// The canonical containment relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Contains;
impl Relation for Contains { const Relation:RelationKind::Enum = RelationKind::Enum::Contains; }

/// The canonical migration relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Migrates;
impl Relation for Migrates { const Relation:RelationKind::Enum = RelationKind::Enum::Migrates; }

/// The canonical profile relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Profiles;
impl Relation for Profiles { const Relation:RelationKind::Enum = RelationKind::Enum::Profiles; }

/// The canonical version relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Versions;
impl Relation for Versions { const Relation:RelationKind::Enum = RelationKind::Enum::Versions; }

/// The canonical measurement relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Measures;
impl Relation for Measures { const Relation:RelationKind::Enum = RelationKind::Enum::Measures; }
/// The canonical process hosting relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hosts;
impl Relation for Hosts { const Relation:RelationKind::Enum = RelationKind::Enum::Hosts; }

/// The canonical process run relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Runs;
impl Relation for Runs { const Relation:RelationKind::Enum = RelationKind::Enum::Runs; }

/// The canonical process support relation marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Supports;
impl Relation for Supports { const Relation:RelationKind::Enum = RelationKind::Enum::Supports; }
/// The canonical part-of relation marker (facets linked to their Notice by PartOf/Contains).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PartOf;
impl Relation for PartOf { const Relation:RelationKind::Enum = RelationKind::Enum::PartOf; }
