//! # PlatformSignature::Graph: the platform signature gate schema and its instances
//!
//! ## Contract
//!
//! - `Row`: typed row of the platform-signature gate schema: the package kinds
//!   the gate verifies, the verifier owner identity, the fail-closed rule and
//!   the detached sidecar suffixes.
//! - `PlatformSignatureSchema`: the canonical `Common::Notice::Kind` subject
//!   carrying the typed gate row (`Body = Row`), name `PlatformSignature` and
//!   declared columns; the old `Role`/`Gate` marker aliases are deleted.
//! - `PlatformSignature` = `Common::Notice::Row<PlatformSignatureSchema>` (the
//!   one canonical Container/Notice row); the old `Node` and `Specialization`
//!   compatibility aliases are deleted.
//! - `Node() -> PlatformSignature`: the one canonical `Gate/PlatformSignature`
//!   row.
//! - `Verify_Edges(Row_IDs: &[String]) -> Vec<Link<Verifies>>`: one canonical
//!   `Verifies` link from each given descriptor row identity (taken from the
//!   generated `SurfaceDescriptor` projection, never a hand table) to
//!   `Gate/PlatformSignature`.
//! - `Row_Edges(Rows: &[Notice::SurfaceDescriptor]) -> Vec<Link<Verifies>>`:
//!   the same links from already-selected generated Container rows (for example
//!   `By_Family("AirService")` or the update IPC rows).
//!
//! ## Limits
//!
//! - In-memory typed Container/Notice row projection only; verification
//!   behavior stays in `PlatformSignature::Verify::Fn` and descriptor
//!   derivation stays with `DeriveTransport`.

/// Typed row of the platform-signature gate schema.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
	/// Package kinds the gate verifies.
	pub Kinds: Vec<super::Kind::PlatformSignatureKindEnum>,

	/// Verifier owner identity.
	pub Verifier: String,

	/// Whether an unverifiable package is refused.
	pub Fail_Closed: bool,

	/// Detached sidecar suffixes the gate checks.
	pub Sidecars: Vec<String>,
}

crate::Define_Notice_Kind!(
	PlatformSignatureSchema,
	"PlatformSignature",
	Row,
	Columns = ["ID", "Kinds", "Verifier", "Fail_Closed", "Sidecars"]
);

/// The single canonical Container/Notice row of the platform-signature gate
/// schema.
pub type PlatformSignature = Notice::Row<PlatformSignatureSchema>;

/// The one canonical `Gate/PlatformSignature` row.
pub fn Node() -> PlatformSignature {
	PlatformSignature::From_Body(
		"Gate/PlatformSignature".to_string(),
		Row {
			Kinds: vec![
				super::Kind::PlatformSignatureKindEnum::WindowsInstaller,
				super::Kind::PlatformSignatureKindEnum::MacOSDiskImage,
				super::Kind::PlatformSignatureKindEnum::MacOSPackage,
				super::Kind::PlatformSignatureKindEnum::LinuxDeb,
				super::Kind::PlatformSignatureKindEnum::LinuxRpm,
				super::Kind::PlatformSignatureKindEnum::LinuxAppImage,
			],
			Verifier: "Common::Domain::PlatformSignature::Verify::Fn"
				.to_string(),
			Fail_Closed: true,
			Sidecars: vec![String::from(".sig"), String::from(".asc")],
		},
	)
}

/// One canonical `Verifies` link from each descriptor row identity to the gate
/// row.
pub fn Verify_Edges(Row_IDs: &[String]) -> Vec<Notice::Link<Notice::Verifies>> {
	Notice::Link::<Notice::Verifies>::Many(Row_IDs, GATE_ID, LABEL)
}

/// One canonical `Verifies` link from each selected descriptor row to the gate
/// row.
pub fn Row_Edges(
	Rows: &[Notice::SurfaceDescriptor],
) -> Vec<Notice::Link<Notice::Verifies>> {
	let mut Out: Vec<Notice::Link<Notice::Verifies>> =
		Vec::with_capacity(Rows.len());

	for Row in Rows {
		Out.push(Notice::Link::<Notice::Verifies>::New(
			Row.NoticeID.clone(),
			GATE_ID.to_string(),
			LABEL.to_string(),
		));
	}

	Out
}

const GATE_ID: &str = "Gate/PlatformSignature";

const LABEL: &str = "PlatformSignature";

use crate::Notice;
