//! # UpdateSignature::Graph: the Ed25519 update-signature policy schema and its instances
//!
//! ## Contract
//!
//! - `Row`: typed row of the Ed25519 signature policy schema: algorithm, key
//!   source environment key, encoding and fail-closed rule.
//! - `UpdateSignatureSchema`: the schema marker implementing
//!   `Common::Surface::Graph::Kind` (`NodeKind::Enum::Policy`) and
//!   `Common::Surface::Schema::Schema` (typed policy/provenance rows, name
//!   `UpdateSignature`, declared columns); `UpdateSignatureRole` and `Policy`
//!   are compatibility aliases of the schema marker.
//! - `UpdateSignature` = `Instance<UpdateSignatureSchema>` (the single generic
//!   primitive carrying `Row`, `Policy` and `Provenance`);
//!   `UpdateSignatureNode` and `UpdateSignatureSpecialization` are
//!   compatibility aliases of the same instance.
//! - `Node() -> UpdateSignature`: the one canonical `Policy/UpdateSignature`
//!   instance.
//! - `Verify_Edges(Row_IDs: &[String]) -> Vec<Edge<Verifies>>`: one `Verifies`
//!   edge from each given descriptor row identity (taken from the generated
//!   `SurfaceDescriptor` projection, never a hand table) to
//!   `Policy/UpdateSignature`.
//! - `Row_Edges(Rows: &[Descriptor::Struct]) -> Vec<Edge<Verifies>>`: the same
//!   edges from already-selected generated descriptor rows.
//!
//! ## Limits
//!
//! - In-memory typed schema/instance projection only; verification behavior
//!   stays in `UpdateSignature::Verify::Fn`.

/// Typed row of the Ed25519 update-signature policy schema.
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

/// Schema marker for the Ed25519 update-signature policy (`NodeKind::Policy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpdateSignatureSchema;

/// Compatibility alias: `UpdateSignatureRole` is the schema marker.
pub type UpdateSignatureRole = UpdateSignatureSchema;

/// Compatibility alias: `Policy` is the schema marker.
pub type Policy = UpdateSignatureSchema;

impl SurfaceGraph::Kind for UpdateSignatureSchema {
	type Row = Row;

	const Kind:SurfaceGraph::NodeKind::Enum = SurfaceGraph::NodeKind::Enum::Policy;
}

impl SurfaceSchema::Schema for UpdateSignatureSchema {
	type Policy = SurfaceSchema::Policy::Struct;

	type Provenance = SurfaceSchema::Provenance::Struct;

	const Name:&'static str = "UpdateSignature";

	fn Columns() -> &'static [&'static str] {
		&["ID", "Algorithm", "Key_Source", "Encoding", "Fail_Closed"]
	}
}

/// The single generic instance of the update-signature policy schema.
pub type UpdateSignature = SurfaceSchema::Instance<UpdateSignatureSchema>;

/// Compatibility alias: `UpdateSignatureNode` is the same instance.
pub type UpdateSignatureNode = UpdateSignature;

/// Compatibility alias: `UpdateSignatureSpecialization` is the same instance.
pub type UpdateSignatureSpecialization = UpdateSignature;

/// The one canonical `Policy/UpdateSignature` instance.
pub fn Node() -> UpdateSignature {
	SurfaceSchema::Instance::New(
		"Policy/UpdateSignature".to_string(),
		Row {
			Algorithm:String::from("Ed25519"),
			Key_Source:String::from("LAND_UPDATE_PUBLIC_KEY"),
			Encoding:String::from("base64"),
			Fail_Closed:true,
		},
	)
}

/// One `Verifies` edge from each descriptor row identity to the policy instance.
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

/// One `Verifies` edge from each selected descriptor row to the policy instance.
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
