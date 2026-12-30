//! # PlatformSignature::Graph: the platform signature gate as a universal graph node
//!
//! ## Contract
//!
//! - `Row`: typed row of the platform-signature gate node: the package kinds
//!   the gate verifies, the verifier owner identity, the fail-closed rule and
//!   the detached sidecar suffixes.
//! - `Gate`: marker implementing `Common::Surface::Graph::Kind` with
//!   `NodeKind::Enum::Gate` and `Row` as its typed row.
//! - `Node() -> Node<Gate>`: the one canonical `Gate/PlatformSignature` node.
//! - `Verify_Edges(Row_IDs: &[String]) -> Vec<Edge<Verifies>>`: one `Verifies`
//!   edge from each given descriptor row identity (taken from the generated
//!   `SurfaceDescriptor` projection, never a hand table) to
//!   `Gate/PlatformSignature`.
//! - `Row_Edges(Rows: &[Descriptor::Struct]) -> Vec<Edge<Verifies>>`: the same
//!   edges from already-selected generated descriptor rows (for example
//!   `By_Family("AirService")` or the update IPC rows).
//!
//! ## Limits
//!
//! - In-memory typed graph projection only; verification behavior stays in
//!   `PlatformSignature::Verify::Fn` and descriptor derivation stays with
//!   `DeriveTransport`.

/// Typed row of the platform-signature gate node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
	/// Package kinds the gate verifies.
	pub Kinds:Vec<super::Kind::Enum>,

	/// Verifier owner identity.
	pub Verifier:String,

	/// Whether an unverifiable package is refused.
	pub Fail_Closed:bool,

	/// Detached sidecar suffixes the gate checks.
	pub Sidecars:Vec<String>,
}

/// Universal graph node marker for the platform-signature gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Gate;

impl SurfaceGraph::Kind for Gate {
	type Row = Row;

	const Kind:SurfaceGraph::NodeKind::Enum = SurfaceGraph::NodeKind::Enum::Gate;
}

/// The one canonical `Gate/PlatformSignature` node.
pub fn Node() -> SurfaceGraph::Node<Gate> {
	SurfaceGraph::Node::New(
		"Gate/PlatformSignature".to_string(),
		Row {
			Kinds:vec![
				super::Kind::Enum::WindowsInstaller,
				super::Kind::Enum::MacOSDiskImage,
				super::Kind::Enum::MacOSPackage,
				super::Kind::Enum::LinuxDeb,
				super::Kind::Enum::LinuxRpm,
				super::Kind::Enum::LinuxAppImage,
			],
			Verifier:"Common::Domain::PlatformSignature::Verify::Fn".to_string(),
			Fail_Closed:true,
			Sidecars:vec![String::from(".sig"), String::from(".asc")],
		},
	)
}

/// One `Verifies` edge from each descriptor row identity to the gate node.
pub fn Verify_Edges(Row_IDs:&[String]) -> Vec<SurfaceGraph::Edge<SurfaceGraph::Verifies>> {
	Row_IDs
		.iter()
		.map(|ID| {
			SurfaceGraph::Edge::New(
				ID.clone(),
				"Gate/PlatformSignature".to_string(),
				"PlatformSignature".to_string(),
			)
		})
		.collect()
}

/// One `Verifies` edge from each selected descriptor row to the gate node.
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
