//! # UpdateSignature::Graph: the Ed25519 update-signature policy as a universal graph node
//!
//! ## Contract
//!
//! - `Row`: typed row of the Ed25519 signature policy node: algorithm, key
//!   source environment key, encoding and fail-closed rule.
//! - `Policy`: marker implementing `Common::Surface::Graph::Kind` with
//!   `NodeKind::Enum::Policy` and `Row` as its typed row.
//! - `Node() -> Node<Policy>`: the one canonical `Policy/UpdateSignature` node.
//! - `Verify_Edges(Row_IDs: &[String]) -> Vec<Edge<Verifies>>`: one `Verifies`
//!   edge from each given descriptor row identity (taken from the generated
//!   `SurfaceDescriptor` projection, never a hand table) to
//!   `Policy/UpdateSignature`.
//! - `Row_Edges(Rows: &[Descriptor::Struct]) -> Vec<Edge<Verifies>>`: the same
//!   edges from already-selected generated descriptor rows.
//!
//! ## Limits
//!
//! - In-memory typed graph projection only; verification behavior stays in
//!   `UpdateSignature::Verify::Fn`.

/// Typed row of the Ed25519 update-signature policy node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
	/// Signature algorithm.
	pub Algorithm:String,

	/// Environment key that holds the base64 public key.
	pub Key_Source:String,

	/// Signature text encoding.
	pub Encoding:String,

	/// Whether a missing key or signature is refused.
	pub Fail_Closed:bool,
}

/// Universal graph node marker for the Ed25519 update-signature policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Policy;

impl SurfaceGraph::Kind for Policy {
	type Row = Row;

	const Kind:SurfaceGraph::NodeKind::Enum = SurfaceGraph::NodeKind::Enum::Policy;
}

/// The one canonical `Policy/UpdateSignature` node.
pub fn Node() -> SurfaceGraph::Node<Policy> {
	SurfaceGraph::Node::New(
		"Policy/UpdateSignature".to_string(),
		Row {
			Algorithm:String::from("Ed25519"),
			Key_Source:String::from("LAND_UPDATE_PUBLIC_KEY"),
			Encoding:String::from("base64"),
			Fail_Closed:true,
		},
	)
}

/// One `Verifies` edge from each descriptor row identity to the policy node.
pub fn Verify_Edges(Row_IDs:&[String]) -> Vec<SurfaceGraph::Edge<SurfaceGraph::Verifies>> {
	Row_IDs
		.iter()
		.map(|ID| {
			SurfaceGraph::Edge::New(
				ID.clone(),
				"Policy/UpdateSignature".to_string(),
				"UpdateSignature".to_string(),
			)
		})
		.collect()
}

/// One `Verifies` edge from each selected descriptor row to the policy node.
pub fn Row_Edges(
	Rows:&[crate::Surface::Descriptor::Struct],
) -> Vec<SurfaceGraph::Edge<SurfaceGraph::Verifies>> {
	Verify_Edges(
		&Rows
			.iter()
			.map(|Row| Row.ID.clone())
			.collect::<Vec<String>>(),
	)
}

use crate::Surface::Graph as SurfaceGraph;
