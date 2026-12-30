//! # UpdateSignature::Graph: the Ed25519 update-signature policy role and its specializations
//!
//! ## Contract
//!
//! - `Row`: typed row of the Ed25519 signature policy role: algorithm, key
//!   source environment key, encoding and fail-closed rule.
//! - `UpdateSignatureRole`: the role marker implementing
//!   `Common::Surface::Graph::Kind` (`NodeKind::Enum::Policy`) and
//!   `Common::Surface::Schema::Role` (typed policy/provenance rows, name
//!   `UpdateSignature`, declared columns); `Policy` is the compatibility alias
//!   of the role marker.
//! - `UpdateSignature` = `Specialization<UpdateSignatureRole>` (the single
//!   generic primitive carrying `Row`, `Policy` and `Provenance`);
//!   `UpdateSignatureNode` is a compatibility alias of the same specialization.
//! - `Node() -> UpdateSignature`: the one canonical `Policy/UpdateSignature`
//!   specialization.
//! - `Verify_Edges(Row_IDs: &[String]) -> Vec<Edge<Verifies>>`: one `Verifies`
//!   edge from each given descriptor row identity (taken from the generated
//!   `SurfaceDescriptor` projection, never a hand table) to
//!   `Policy/UpdateSignature`.
//! - `Row_Edges(Rows: &[Descriptor::Struct]) -> Vec<Edge<Verifies>>`: the same
//!   edges from already-selected generated descriptor rows.
//!
//! ## Limits
//!
//! - In-memory typed role/specialization projection only; verification
//!   behavior stays in `UpdateSignature::Verify::Fn`.

/// Typed row of the Ed25519 update-signature policy role.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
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

/// Role marker for the Ed25519 update-signature policy (`NodeKind::Policy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpdateSignatureRole;

/// Compatibility alias: `Policy` is the update-signature role marker.
pub type Policy = UpdateSignatureRole;

impl SurfaceGraph::Kind for UpdateSignatureRole {
	type Row = Row;

	const Kind:SurfaceGraph::NodeKind::Enum = SurfaceGraph::NodeKind::Enum::Policy;
}

impl SurfaceSchema::Role for UpdateSignatureRole {
	type Policy = SurfaceSchema::Policy::Struct;

	type Provenance = SurfaceSchema::Provenance::Struct;

	const Name:&'static str = "UpdateSignature";

	fn Columns() -> &'static [&'static str] {
		&["ID", "Algorithm", "Key_Source", "Encoding", "Fail_Closed"]
	}
}

/// The single generic specialization of the update-signature policy role.
pub type UpdateSignature = SurfaceSchema::Specialization<UpdateSignatureRole>;

/// Compatibility alias: `UpdateSignatureNode` is the same specialization.
pub type UpdateSignatureNode = UpdateSignature;

/// The one canonical `Policy/UpdateSignature` specialization.
pub fn Node() -> UpdateSignature {
	SurfaceSchema::Specialization::New(
		"Policy/UpdateSignature".to_string(),
		Row {
			Algorithm:String::from("Ed25519"),
			Key_Source:String::from("LAND_UPDATE_PUBLIC_KEY"),
			Encoding:String::from("base64"),
			Fail_Closed:true,
		},
	)
}

/// One `Verifies` edge from each descriptor row identity to the policy specialization.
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

/// One `Verifies` edge from each selected descriptor row to the policy specialization.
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

use crate::Surface::Schema as SurfaceSchema;
