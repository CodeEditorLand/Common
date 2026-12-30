//! # Surface::Closure::Schema: the single schema-parameterized typed generic over the universal Node/Edge/Graph primitive
//!
//! ## Contract
//!
//! - `Schema: Surface::Graph::Kind` extends the universal node kind with the
//!   generated schema facts: `Row` and `Kind` (inherited from `Kind`), `Policy`,
//!   `Provenance`, `ALL` and `COUNT`.
//! - `Cell<S: Schema>` is the one generic node (`Surface::Graph::Node<S>`);
//!   `Contract<S>` is its alias, `Edge<R>` is `Surface::Graph::Edge<R>` and
//!   `Graph<S, R>` is `Surface::Graph::Graph<S, R>`. Every specific type is an
//!   alias/instance: `SurfaceDescriptor = Cell<SurfaceNode>`,
//!   `Gap = Cell<GapSchema>`, and any generated `TypeShapeSchema` instance is
//!   `Cell<TypeShapeSchema>`; there is no per-kind node struct or table.
//! - `Primitive` is the one trait with the six generic operations `Describe`,
//!   `Validate`, `Transform`, `Verify`, `Measure` and `Project`; a schema
//!   supplies only its `Validate_Row`, `Transform`, `Policy` and `Provenance`
//!   hooks and inherits the rest.
//! - `Gate(S)` is the one generic gate over any `Primitive`; `Validate` and
//!   `Verify` delegate to it.
//! - Schemas, rows, `ALL`, `COUNT`, visitors and validators are generated from
//!   upstream VS Code facts (Rest -> Store::Upstream -> Maintain Derive/Codegen
//!   + macro) so no per-kind hand struct/table exists; this module provides the
//!   trait and the two schema instances the closure layer needs.
//!
//! ## Limits
//!
//! - Generic trait + two instances; generation of further schema instances is
//!   Maintain Derive/Codegen work and core adoption (`Surface::Graph`) is owned
//!   by task-29/56.

/// The one schema trait: every typed contract kind is a generated instance.
pub trait Schema: CoreGraph::Kind {
	/// Typed policy slice of a row of this schema.
	type Policy;

	/// Typed provenance slice of a row of this schema.
	type Provenance;

	/// Canonical labels of every member/variant in this schema family (generated).
	const ALL: &'static [&'static str];

	/// Number of members/variants in this schema family (generated).
	const COUNT: usize;
}

/// Typed policy slice of a schema row (owner, tier, capability, guard, reply/effect policy).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyRow {
	/// Owning plane label.
	pub Owner: String,

	/// Build tier label.
	pub Tier: String,

	/// Capability label.
	pub Capability: String,

	/// Guard label.
	pub Guard: String,

	/// Reply policy label.
	pub ReplyPolicy: String,

	/// Effect policy label.
	pub EffectPolicy: String,
}

/// Typed provenance slice of a schema row (provenance, source, certificate, tests).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceRow {
	/// Generator/owner id and upstream version/digest.
	pub Provenance: String,

	/// Upstream fact table or derivation producer.
	pub Source: String,

	/// Certificate/conformance identity.
	pub Certificate: String,

	/// Test/conformance anchor.
	pub Tests: String,
}

/// One typed measurement row produced by `Primitive::Measure`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measure {
	/// Closed node-kind label of the measured cell.
	pub Kind: &'static str,

	/// Cell identity.
	pub ID: String,

	/// Canonical transform/projection text of the cell row.
	pub Transform: String,
}

/// The one generic cell alias: every specific contract node is an instance.
pub type Cell<S: CoreGraph::Kind> = CoreGraph::Node<S>;

/// Alias of `Cell<S>` for callers that name the primitive `Contract`.
pub type Contract<S: CoreGraph::Kind> = CoreGraph::Node<S>;

/// The one generic edge alias.
pub type Edge<R: CoreGraph::Relation> = CoreGraph::Edge<R>;

/// The one generic graph alias.
pub type Graph<S: CoreGraph::Kind, R: CoreGraph::Relation> = CoreGraph::Graph<S, R>;

/// One typed contract member expressed as the generic cell over `SurfaceNode`.
pub type SurfaceDescriptor = Cell<CoreGraph::SurfaceNode>;

/// The generated schema instance for one open capability gap node.
#[derive(Debug, Clone, Copy, Default)]
pub struct GapSchema;

impl CoreGraph::Kind for GapSchema {
	type Row = super::Plan::Gap;

	const Kind: CoreGraph::NodeKind::Enum = CoreGraph::NodeKind::Enum::State;
}

/// One open capability gap expressed as the generic cell over `GapSchema`.
pub type Gap = Cell<GapSchema>;

/// The one trait with the six generic operations; a schema implements the four hooks.
pub trait Primitive: Schema {
	/// Validate one row of this schema (the schema's conformance hook).
	fn Validate_Row(Row: &Self::Row) -> Result<(), String>;

	/// Transform one row into its canonical typed projection text.
	fn Transform(Row: &Self::Row) -> Result<String, String>;

	/// Extract the typed policy slice of one row.
	fn Policy(Row: &Self::Row) -> Self::Policy;

	/// Extract the typed provenance slice of one row.
	fn Provenance(Row: &Self::Row) -> Self::Provenance;

	/// Describe: canonical `<Kind>:<ID>` label of one cell.
	fn Describe(Cell: &Cell<Self>) -> String
	where
		Self: Sized,
	{
		format!("{}:{}", Self::Kind.As_Str(), Cell.ID)
	}

	/// Validate: run the schema row validator through the generic gate.
	fn Validate(Cell: &Cell<Self>) -> Result<(), String>
	where
		Self: Sized,
	{
		Gate(Cell)
	}

	/// Verify: validate the cell and its row through the generic gate.
	fn Verify(Cell: &Cell<Self>) -> Result<(), String>
	where
		Self: Sized,
	{
		Gate(Cell)?;

		Self::Validate_Row(&Cell.Row)
	}

	/// Measure: one typed measurement row for the cell.
	fn Measure(Cell: &Cell<Self>) -> Result<Measure, String>
	where
		Self: Sized,
	{
		Gate(Cell)?;

		Ok(Measure {
			Kind: Self::Kind.As_Str(),
			ID: Cell.ID.clone(),
			Transform: Self::Transform(&Cell.Row)?,
		})
	}

	/// Project: the typed row of the cell as projection data.
	fn Project(Cell: &Cell<Self>) -> &Self::Row
	where
		Self: Sized,
	{
		&Cell.Row
	}
}

/// The one generic gate: checks any schema cell through its row validator.
pub fn Gate<S: Primitive>(Cell: &Cell<S>) -> Result<(), String> {
	S::Validate_Row(&Cell.Row)
}

impl Schema for CoreGraph::SurfaceNode {
	type Policy = PolicyRow;

	type Provenance = ProvenanceRow;

	const ALL: &'static [&'static str] = &["SurfaceDescriptor"];

	const COUNT: usize = 1;
}

impl Primitive for CoreGraph::SurfaceNode {
	fn Validate_Row(Row: &Self::Row) -> Result<(), String> {
		super::Conform::Descriptor(Row)
	}

	fn Transform(Row: &Self::Row) -> Result<String, String> {
		Ok(format!(
			"{}|{}|{}|{}|{}|{}|{}|{}",
			Row.ID,
			Row.Kind.As_Str(),
			Row.Pattern.As_Str(),
			Row.Owner,
			Row.State.As_Str(),
			Row.Implementation.As_Str(),
			Row.Verification.As_Str(),
			Row.Weight
		))
	}

	fn Policy(Row: &Self::Row) -> PolicyRow {
		PolicyRow {
			Owner: Row.Owner.clone(),
			Tier: Row.Tier.clone(),
			Capability: Row.Capability.clone(),
			Guard: Row.Guard.clone(),
			ReplyPolicy: Row.ReplyPolicy.clone(),
			EffectPolicy: Row.EffectPolicy.clone(),
		}
	}

	fn Provenance(Row: &Self::Row) -> ProvenanceRow {
		ProvenanceRow {
			Provenance: Row.Provenance.clone(),
			Source: Row.Source.clone(),
			Certificate: Row.Certificate.clone(),
			Tests: Row.Tests.clone(),
		}
	}
}

impl Schema for GapSchema {
	type Policy = ();

	type Provenance = ();

	const ALL: &'static [&'static str] = &["Gap"];

	const COUNT: usize = 1;
}

impl Primitive for GapSchema {
	fn Validate_Row(Row: &Self::Row) -> Result<(), String> {
		if Row.ID.trim().is_empty() {
			return Err(String::from("gap-schema: gap id must not be empty"));
		}

		if Row.Steps.is_empty() {
			return Err(format!("gap-schema `{}`: gap has no closure steps", Row.ID));
		}

		Ok(())
	}

	fn Transform(Row: &Self::Row) -> Result<String, String> {
		let Steps: Vec<&str> = Row.Steps.iter().map(|Each| Each.As_Str()).collect();

		Ok(format!("{}|{}|{}", Row.ID, Row.Kind.As_Str(), Steps.join(",")))
	}

	fn Policy(_Row: &Self::Row) -> () {}

	fn Provenance(_Row: &Self::Row) -> () {}
}

use super::super::Graph as CoreGraph;

