//! # PlatformSignature::Graph: the platform signature gate role and its specializations
//!
//! ## Contract
//!
//! - `Row`: typed row of the platform-signature gate role: the package kinds
//!   the gate verifies, the verifier owner identity, the fail-closed rule and
//!   the detached sidecar suffixes.
//! - `PlatformSignatureRole`: the role marker implementing
//!   `Common::Surface::Graph::Kind` (`NodeKind::Enum::Gate`) and
//!   `Common::Surface::Schema::Role` (typed policy/provenance rows, name
//!   `PlatformSignature`, declared columns); `Gate` is the compatibility alias
//!   of the role marker.
//! - `PlatformSignature` = `Specialization<PlatformSignatureRole>` (the single
//!   generic primitive carrying `Row`, `Policy` and `Provenance`);
//!   `PlatformSignatureNode` is a compatibility alias of the same
//!   specialization.
//! - `Node() -> PlatformSignature`: the one canonical
//!   `Gate/PlatformSignature` specialization.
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
//! - In-memory typed role/specialization projection only; verification
//!   behavior stays in `PlatformSignature::Verify::Fn` and descriptor
//!   derivation stays with `DeriveTransport`.

/// Typed row of the platform-signature gate role.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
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

/// Role marker for the platform-signature gate (`NodeKind::Gate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlatformSignatureRole;

/// Compatibility alias: `Gate` is the platform-signature role marker.
pub type Gate = PlatformSignatureRole;

impl SurfaceGraph::Kind for PlatformSignatureRole {
	type Row = Row;

	const Kind:SurfaceGraph::NodeKind::Enum = SurfaceGraph::NodeKind::Enum::Gate;
}

impl SurfaceSchema::Role for PlatformSignatureRole {
	type Policy = SurfaceSchema::Policy::Struct;

	type Provenance = SurfaceSchema::Provenance::Struct;

	const Name:&'static str = "PlatformSignature";

	fn Columns() -> &'static [&'static str] {
		&["ID", "Kinds", "Verifier", "Fail_Closed", "Sidecars"]
	}
}

/// The single generic specialization of the platform-signature gate role.
pub type PlatformSignature = SurfaceSchema::Specialization<PlatformSignatureRole>;

/// Compatibility alias: `PlatformSignatureNode` is the same specialization.
pub type PlatformSignatureNode = PlatformSignature;

/// The one canonical `Gate/PlatformSignature` specialization.
pub fn Node() -> PlatformSignature {
	SurfaceSchema::Specialization::New(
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

/// One `Verifies` edge from each descriptor row identity to the gate specialization.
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

/// One `Verifies` edge from each selected descriptor row to the gate specialization.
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
