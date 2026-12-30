//! # Surface::Closure::Graph: gap closure over the universal typed contract/relation graph
//!
//! ## Contract
//!
//! - Gap closure is expressed with the one universal primitive from
//!   `Surface::Graph`: `Node<K: Kind>`/`Contract<K>` and `Edge<R: Relation>`/
//!   `ContractEdge<R>`; there is no second graph or gap table.
//! - A surface descriptor row is a `Node<SurfaceNode>` (`SurfaceBoundary`); an
//!   open capability gap is a `Node<GapNode>` (`State` kind, row = `Plan::Gap`)
//!   linked to its surface by an `Implements` edge (`gap -> Surface/<ID>`).
//! - Every descriptor field that names another contract member becomes a typed
//!   relation edge from the surface node: `Owns` (owner), `Encodes` (codec),
//!   `Routes` (kind/shape route), `Guards` (guard), `Verifies` (test anchor and
//!   certificate), `Implements` (implementation kind), `Projects` (projection
//!   family), `Derives` (upstream/derived source), `Profiles` (tier and
//!   capability), `Versions` (provenance version/digest) and `Measures` (family
//!   and weight).
//! - `Build(Rows)` validates the rows through `Closure::Conform::Rows` and
//!   builds the typed graph; `Validate` checks node/edge integrity; `Verify`
//!   runs the descriptor conformance gate on every surface node and refuses a
//!   gap without closure steps; `Evaluate` verifies and measures through the
//!   generic `Graph::Measure`; `Compose` concatenates two typed graphs;
//!   `Describe` returns the generic graph summary with gap and edge counts.
//! - `MUST` reuse `Surface::Graph::{Node, Edge, Graph, Kind, Relation,
//!   SurfaceNode, Evaluation}`; no untyped property bag exists.
//!
//! ## Limits
//!
//! - In-memory typed graph only; redb rows and generated projections remain with
//!   `Store::Derived` and the Maintain Codegen owners.

/// Derivation relation marker (`Derives`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Derives;

impl CoreGraph::Relation for Derives {
	const Relation: CoreGraph::RelationKind::Enum = CoreGraph::RelationKind::Enum::Derives;
}

/// Profile relation marker (`Profiles`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Profiles;

impl CoreGraph::Relation for Profiles {
	const Relation: CoreGraph::RelationKind::Enum = CoreGraph::RelationKind::Enum::Profiles;
}

/// Version relation marker (`Versions`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Versions;

impl CoreGraph::Relation for Versions {
	const Relation: CoreGraph::RelationKind::Enum = CoreGraph::RelationKind::Enum::Versions;
}

/// Measurement relation marker (`Measures`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Measures;

impl CoreGraph::Relation for Measures {
	const Relation: CoreGraph::RelationKind::Enum = CoreGraph::RelationKind::Enum::Measures;
}

/// The canonical gap node kind: one open capability gap is a typed `State` node.
#[derive(Debug, Clone, Copy, Default)]
pub struct GapNode;

impl CoreGraph::Kind for GapNode {
	type Row = super::Plan::Gap;

	const Kind: CoreGraph::NodeKind::Enum = CoreGraph::NodeKind::Enum::State;
}

/// One typed closure graph: surface nodes, gap nodes and typed relation edges.
///
/// Only `Debug`/`Clone` are derived because the core `Node<K>`/`Edge<R>` derives
/// require `K: PartialEq`/`R: PartialEq` bounds that the core marker structs do
/// not implement; equality of graphs is structural and not part of the contract.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Surface descriptor nodes (the universal `SurfaceNode` kind).
	pub Surface: Vec<CoreGraph::Node<CoreGraph::SurfaceNode>>,

	/// Open gap nodes (`State` kind, row = `Plan::Gap`).
	pub Gaps: Vec<CoreGraph::Node<GapNode>>,

	/// Gap -> surface `Implements` edges (a gap is closed by implementing its surface).
	pub Gap_Edges: Vec<CoreGraph::Edge<CoreGraph::Implements>>,

	/// Surface -> owner `Owns` edges.
	pub Owns: Vec<CoreGraph::Edge<CoreGraph::Owns>>,

	/// Surface -> codec `Encodes` edges.
	pub Encodes: Vec<CoreGraph::Edge<CoreGraph::Encodes>>,

	/// Surface -> route `Routes` edges.
	pub Routes: Vec<CoreGraph::Edge<CoreGraph::Routes>>,

	/// Surface -> guard `Guards` edges.
	pub Guards: Vec<CoreGraph::Edge<CoreGraph::Guards>>,

	/// Surface -> test/certificate `Verifies` edges.
	pub Verifies: Vec<CoreGraph::Edge<CoreGraph::Verifies>>,

	/// Surface -> implementation `Implements` edges.
	pub Implements: Vec<CoreGraph::Edge<CoreGraph::Implements>>,

	/// Surface -> projection `Projects` edges.
	pub Projects: Vec<CoreGraph::Edge<CoreGraph::Projects>>,

	/// Surface -> source `Derives` edges.
	pub Derives: Vec<CoreGraph::Edge<Derives>>,

	/// Surface -> tier/capability `Profiles` edges.
	pub Profiles: Vec<CoreGraph::Edge<Profiles>>,

	/// Surface -> provenance `Versions` edges.
	pub Versions: Vec<CoreGraph::Edge<Versions>>,

	/// Surface -> family/weight `Measures` edges.
	pub Measures: Vec<CoreGraph::Edge<Measures>>,
}

/// Builds the typed closure graph from descriptor rows.
///
/// # Errors
///
/// Returns the conformance refusal when any row is invalid, hand-defined,
/// duplicated or lacks concrete anchors.
pub fn Build(Rows: &[SurfaceDescriptor]) -> Result<Struct, String> {
	super::Conform::Rows(Rows)?;

	let Surface = CoreGraph::Surface_Nodes(Rows);

	let mut Gaps: Vec<CoreGraph::Node<GapNode>> = Vec::new();

	let mut Gap_Edges: Vec<CoreGraph::Edge<CoreGraph::Implements>> = Vec::new();

	let mut Owns: Vec<CoreGraph::Edge<CoreGraph::Owns>> = Vec::new();

	let mut Encodes: Vec<CoreGraph::Edge<CoreGraph::Encodes>> = Vec::new();

	let mut Routes: Vec<CoreGraph::Edge<CoreGraph::Routes>> = Vec::new();

	let mut Guards: Vec<CoreGraph::Edge<CoreGraph::Guards>> = Vec::new();

	let mut Verifies: Vec<CoreGraph::Edge<CoreGraph::Verifies>> = Vec::new();

	let mut Implements: Vec<CoreGraph::Edge<CoreGraph::Implements>> = Vec::new();

	let mut Projects: Vec<CoreGraph::Edge<CoreGraph::Projects>> = Vec::new();

	let mut Derive_Edges: Vec<CoreGraph::Edge<Derives>> = Vec::new();

	let mut Profile_Edges: Vec<CoreGraph::Edge<Profiles>> = Vec::new();

	let mut Version_Edges: Vec<CoreGraph::Edge<Versions>> = Vec::new();

	let mut Measure_Edges: Vec<CoreGraph::Edge<Measures>> = Vec::new();

	for Row in Rows {
		let From = Row.ID.clone();

		Owns.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Owner/{}", Row.Owner),
			Row.Owner.clone(),
		));

		Encodes.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Codec/{}", Row.Codec),
			Row.Codec.clone(),
		));

		Routes.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Route/{}/{}", Row.Kind.As_Str(), Row.Shape),
			format!("{}/{}", Row.Kind.As_Str(), Row.Shape),
		));

		Guards.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Guard/{}", Row.Guard),
			Row.Guard.clone(),
		));

		Verifies.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Test/{}", Row.Tests),
			Row.Tests.clone(),
		));

		Verifies.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Certificate/{}", Row.Certificate),
			Row.Certificate.clone(),
		));

		Implements.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Implementation/{}", Row.Implementation.As_Str()),
			Row.Implementation.As_Str().to_string(),
		));

		Projects.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Projection/{}", Row.Family),
			Row.Family.clone(),
		));

		Derive_Edges.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Source/{}", Row.Source),
			Row.Source.clone(),
		));

		if !Row.Tier.trim().is_empty() {
			Profile_Edges.push(CoreGraph::Edge::New(
				From.clone(),
				format!("Tier/{}", Row.Tier),
				Row.Tier.clone(),
			));
		}

		if !Row.Capability.trim().is_empty() {
			Profile_Edges.push(CoreGraph::Edge::New(
				From.clone(),
				format!("Capability/{}", Row.Capability),
				Row.Capability.clone(),
			));
		}

		Version_Edges.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Version/{}", Row.Provenance),
			Row.Provenance.clone(),
		));

		Measure_Edges.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Family/{}", Row.Family),
			Row.Family.clone(),
		));

		Measure_Edges.push(CoreGraph::Edge::New(
			From.clone(),
			format!("Weight/{}", Row.Weight),
			Row.Weight.to_string(),
		));

		if let Some(Gap) = super::Plan::Of(Row) {
			Gaps.push(CoreGraph::Node::<GapNode>::New(Gap.ID.clone(), Gap));

			Gap_Edges.push(CoreGraph::Edge::<CoreGraph::Implements>::New(
				Row.ID.clone(),
				format!("Surface/{}", Row.ID),
				String::from("Implement"),
			));
		}
	}

	Ok(Struct {
		Surface,
		Gaps,
		Gap_Edges,
		Owns,
		Encodes,
		Routes,
		Guards,
		Verifies,
		Implements,
		Projects,
		Derives:Derive_Edges,
		Profiles:Profile_Edges,
		Versions:Version_Edges,
		Measures:Measure_Edges,
	})
}

/// Validates node uniqueness, gap steps and every edge endpoint.
pub fn Validate(Closure: &Struct) -> Result<(), String> {
	let Surface_Graph = CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Owns> {
		Nodes: Closure.Surface.clone(),
		Edges: Vec::new(),
	};

	Surface_Graph.Validate()?;

	let Gap_Graph = CoreGraph::Graph::<GapNode, CoreGraph::Implements> {
		Nodes: Closure.Gaps.clone(),
		Edges: Vec::new(),
	};

	Gap_Graph.Validate()?;

	for Node in &Closure.Gaps {
		if Node.Row.Steps.is_empty() {
			return Err(format!(
				"surface-closure graph: gap `{}` has no closure steps",
				Node.ID
			));
		}
	}

	let Surface_IDs: BTreeSet<String> =
		Closure.Surface.iter().map(|Node| Node.ID.clone()).collect();

	let Gap_IDs: BTreeSet<String> =
		Closure.Gaps.iter().map(|Node| Node.ID.clone()).collect();

	let mut All: Vec<(&str, &str, &str)> = Vec::new();

	All.extend(Collect(&Closure.Owns));

	All.extend(Collect(&Closure.Encodes));

	All.extend(Collect(&Closure.Routes));

	All.extend(Collect(&Closure.Guards));

	All.extend(Collect(&Closure.Verifies));

	All.extend(Collect(&Closure.Implements));

	All.extend(Collect(&Closure.Projects));

	All.extend(Collect(&Closure.Derives));

	All.extend(Collect(&Closure.Profiles));

	All.extend(Collect(&Closure.Versions));

	All.extend(Collect(&Closure.Measures));

	Check_Edges(&All, &Surface_IDs)?;

	for &(Source, Target, Label) in &Collect(&Closure.Gap_Edges) {
		if !Gap_IDs.contains(Source) {
			return Err(format!(
				"surface-closure graph: gap edge `{Source}` -> `{Target}` has no gap node"
			));
		}

		if Target != format!("Surface/{Source}").as_str() || Label.trim().is_empty() {
			return Err(format!(
				"surface-closure graph: gap edge `{Source}` -> `{Target}` must target its surface"
			));
		}
	}

	Ok(())
}

/// Validates the graph and runs the descriptor conformance gate on every surface node.
pub fn Verify(Closure: &Struct) -> Result<(), String> {
	Validate(Closure)?;

	for Node in &Closure.Surface {
		super::Conform::Descriptor(&Node.Row)?;
	}

	Ok(())
}

/// Measures the typed graph through the generic `Graph::Measure`.
pub fn Measure(Closure: &Struct) -> CoreGraph::Evaluation {
	let mut Out = CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Owns> {
		Nodes: Closure.Surface.clone(),
		Edges: Vec::new(),
	}
	.Measure();

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Encodes> {
			Nodes: Vec::new(),
			Edges: Closure.Encodes.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Routes> {
			Nodes: Vec::new(),
			Edges: Closure.Routes.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Guards> {
			Nodes: Vec::new(),
			Edges: Closure.Guards.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Verifies> {
			Nodes: Vec::new(),
			Edges: Closure.Verifies.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Implements> {
			Nodes: Vec::new(),
			Edges: Closure.Implements.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Projects> {
			Nodes: Vec::new(),
			Edges: Closure.Projects.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, Derives> {
			Nodes: Vec::new(),
			Edges: Closure.Derives.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, Profiles> {
			Nodes: Vec::new(),
			Edges: Closure.Profiles.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, Versions> {
			Nodes: Vec::new(),
			Edges: Closure.Versions.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<CoreGraph::SurfaceNode, Measures> {
			Nodes: Vec::new(),
			Edges: Closure.Measures.clone(),
		}
		.Measure(),
	);

	Merge(
		&mut Out,
		CoreGraph::Graph::<GapNode, CoreGraph::Implements> {
			Nodes: Closure.Gaps.clone(),
			Edges: Closure.Gap_Edges.clone(),
		}
		.Measure(),
	);

	Out
}

/// Generic evaluator: verify the graph through the gate and measure it.
pub fn Evaluate(Closure: &Struct) -> Result<CoreGraph::Evaluation, String> {
	Verify(Closure)?;

	Ok(Measure(Closure))
}

/// Composes two typed closure graphs by concatenating their typed nodes and edges.
pub fn Compose(Left: &Struct, Right: &Struct) -> Struct {
	let mut Out = Left.clone();

	Out.Surface.extend(Right.Surface.iter().cloned());

	Out.Gaps.extend(Right.Gaps.iter().cloned());

	Out.Gap_Edges.extend(Right.Gap_Edges.iter().cloned());

	Out.Owns.extend(Right.Owns.iter().cloned());

	Out.Encodes.extend(Right.Encodes.iter().cloned());

	Out.Routes.extend(Right.Routes.iter().cloned());

	Out.Guards.extend(Right.Guards.iter().cloned());

	Out.Verifies.extend(Right.Verifies.iter().cloned());

	Out.Implements.extend(Right.Implements.iter().cloned());

	Out.Projects.extend(Right.Projects.iter().cloned());

	Out.Derives.extend(Right.Derives.iter().cloned());

	Out.Profiles.extend(Right.Profiles.iter().cloned());

	Out.Versions.extend(Right.Versions.iter().cloned());

	Out.Measures.extend(Right.Measures.iter().cloned());

	Out
}

/// Describes the typed graph with the generic graph summary plus gap and edge counts.
pub fn Describe(Closure: &Struct) -> String {
	let Surface = CoreGraph::Graph::<CoreGraph::SurfaceNode, CoreGraph::Owns> {
		Nodes: Closure.Surface.clone(),
		Edges: Vec::new(),
	};

	format!(
		"{} gaps={} edges={}",
		Surface.Describe(),
		Closure.Gaps.len(),
		Measure(Closure).Edges
	)
}

fn Collect<R: CoreGraph::Relation>(Edges: &[CoreGraph::Edge<R>]) -> Vec<(&str, &str, &str)> {
	Edges
		.iter()
		.map(|Each| (Each.From.as_str(), Each.To.as_str(), Each.Label.as_str()))
		.collect()
}

fn Check_Edges(Edges: &[(&str, &str, &str)], Sources: &BTreeSet<String>) -> Result<(), String> {
	for &(Source, Target, Label) in Edges {
		if !Sources.contains(Source) {
			return Err(format!(
				"surface-closure graph: edge `{Source}` -> `{Target}` has no source node"
			));
		}

		if Target.trim().is_empty() || Label.trim().is_empty() {
			return Err(format!(
				"surface-closure graph: edge `{Source}` -> `{Target}` has an empty target or label"
			));
		}
	}

	Ok(())
}

fn Merge(Target: &mut CoreGraph::Evaluation, Source: CoreGraph::Evaluation) {
	Target.Nodes += Source.Nodes;

	Target.Edges += Source.Edges;

	for (Key, Value) in Source.By_Kind {
		*Target.By_Kind.entry(Key).or_insert(0) += Value;
	}

	for (Key, Value) in Source.By_Relation {
		*Target.By_Relation.entry(Key).or_insert(0) += Value;
	}
}

use std::collections::BTreeSet;

use super::super::Graph as CoreGraph;
use super::super::SurfaceDescriptor;

