//! # PlatformSignature::Graph: the platform signature gate schema and its instances
//!
//! ## Contract
//!
//! - `Row`: typed row of the platform-signature gate schema: the package kinds
//!   the gate verifies, the verifier owner identity, the fail-closed rule and
//!   the detached sidecar suffixes.
//! - `PlatformSignatureSchema`: the schema marker implementing
//!   `Common::Surface::Graph::Kind` (`NodeKind::Enum::Gate`) and
//!   `Common::Surface::Schema::Schema` (typed policy/provenance rows, name
//!   `PlatformSignature`, declared columns); `PlatformSignatureRole` and `Gate`
//!   are compatibility aliases of the schema marker.
//! - `PlatformSignature` = `Instance<PlatformSignatureSchema>` (the single
//!   generic primitive carrying `Row`, `Policy` and `Provenance`);
//!   `PlatformSignatureNode` and `PlatformSignatureSpecialization` are
//!   compatibility aliases of the same instance.
//! - `Node() -> PlatformSignature`: the one canonical
//!   `Gate/PlatformSignature` instance.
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
//! - In-memory typed schema/instance projection only; verification behavior
//!   stays in `PlatformSignature::Verify::Fn` and descriptor derivation stays
//!   with `DeriveTransport`.

/// Typed row of the platform-signature gate schema.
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

/// Schema marker for the platform-signature gate (`NodeKind::Gate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlatformSignatureSchema;

/// Compatibility alias: `PlatformSignatureRole` is the schema marker.
pub type PlatformSignatureRole = PlatformSignatureSchema;

/// Compatibility alias: `Gate` is the schema marker.
pub type Gate = PlatformSignatureSchema;

impl SurfaceGraph::Kind for PlatformSignatureSchema {
	type Row = Row;

	const Kind:SurfaceGraph::NodeKind::Enum = SurfaceGraph::NodeKind::Enum::Gate;
}

impl SurfaceSchema::Schema for PlatformSignatureSchema {
	type Policy = SurfaceSchema::Policy::Struct;

	type Provenance = SurfaceSchema::Provenance::Struct;

	const Name:&'static str = "PlatformSignature";

	fn Columns() -> &'static [&'static str] {
		&["ID", "Kinds", "Verifier", "Fail_Closed", "Sidecars"]
	}
}

/// The single generic instance of the platform-signature gate schema.
pub type PlatformSignature = SurfaceSchema::Instance<PlatformSignatureSchema>;

/// Compatibility alias: `PlatformSignatureNode` is the same instance.
pub type PlatformSignatureNode = PlatformSignature;

/// Compatibility alias: `PlatformSignatureSpecialization` is the same instance.
pub type PlatformSignatureSpecialization = PlatformSignature;

/// The one canonical `Gate/PlatformSignature` instance.
pub fn Node() -> PlatformSignature {
	SurfaceSchema::Instance::New(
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

/// One `Verifies` edge from each descriptor row identity to the gate instance.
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

/// One `Verifies` edge from each selected descriptor row to the gate instance.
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
