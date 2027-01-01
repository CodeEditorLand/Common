//! # UpdateSignature::Graph: the Ed25519 update-signature policy schema and its instances
//!
//! ## Contract
//!
//! - `Row`: typed row of the Ed25519 signature policy schema: algorithm, key
//!   source environment key, encoding and fail-closed rule.
//! - `UpdateSignatureSchema`: the canonical `Common::Notice::Kind` subject
//!   carrying the typed policy row (`Body = Row`), name `UpdateSignature` and
//!   declared columns; the old `Role`/`Policy` marker aliases are deleted.
//! - `UpdateSignature` = `Common::Notice::Row<UpdateSignatureSchema>` (the one
//!   canonical Container/Notice row carrying `Body`, `Status`, `Authority`,
//!   `Rule`, `Origin`, `Measure`, `Context`, `Link`, `Ability`, `View`,
//!   `Store`, `Layout`, `Wire`, `Shape`, `Channel` and `Facets`); the old
//!   `Node` and `Specialization` compatibility aliases are deleted.
//! - `Node() -> UpdateSignature`: the one canonical `Policy/UpdateSignature`
//!   row.
//! - `Verify_Edges(Row_IDs: &[String]) -> Vec<Link<Verifies>>`: one canonical
//!   `Verifies` link from each given descriptor row identity (taken from the
//!   generated `SurfaceDescriptor` projection, never a hand table) to
//!   `Policy/UpdateSignature`.
//! - `Row_Edges(Rows: &[Notice::SurfaceDescriptor]) -> Vec<Link<Verifies>>`:
//!   the same links from already-selected generated Container rows.
//!
//! ## Limits
//!
//! - In-memory typed Container/Notice row projection only; verification
//!   behavior stays in `UpdateSignature::Verify::Fn`.

/// Typed row of the Ed25519 update-signature policy schema.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
	/// Signature algorithm.
	pub Algorithm: String,

	/// Environment key that holds the base64 public key.
	pub Key_Source: String,

	/// Signature text encoding.
	pub Encoding: String,

	/// Whether a missing key or signature is refused.
	pub Fail_Closed: bool,
}

crate::Define_Notice_Kind!(
	UpdateSignatureSchema,
	"UpdateSignature",
	Row,
	Columns = ["ID", "Algorithm", "Key_Source", "Encoding", "Fail_Closed"]
);

/// The single canonical Container/Notice row of the update-signature policy
/// schema.
pub type UpdateSignature = Notice::Row<UpdateSignatureSchema>;

/// The one canonical `Policy/UpdateSignature` row.
pub fn Node() -> UpdateSignature {
	UpdateSignature::From_Body(
		"Policy/UpdateSignature".to_string(),
		Row {
			Algorithm: String::from("Ed25519"),
			Key_Source: String::from("LAND_UPDATE_PUBLIC_KEY"),
			Encoding: String::from("base64"),
			Fail_Closed: true,
		},
	)
}

/// One canonical `Verifies` link from each descriptor row identity to the
/// policy row.
pub fn Verify_Edges(Row_IDs: &[String]) -> Vec<Notice::Link<Notice::Verifies>> {
	Notice::Link::<Notice::Verifies>::Many(Row_IDs, POLICY_ID, LABEL)
}

/// One canonical `Verifies` link from each selected descriptor row to the
/// policy row.
pub fn Row_Edges(
	Rows: &[Notice::SurfaceDescriptor],
) -> Vec<Notice::Link<Notice::Verifies>> {
	let mut Out: Vec<Notice::Link<Notice::Verifies>> =
		Vec::with_capacity(Rows.len());

	for Row in Rows {
		Out.push(Notice::Link::<Notice::Verifies>::New(
			Row.NoticeID.clone(),
			POLICY_ID.to_string(),
			LABEL.to_string(),
		));
	}

	Out
}

const POLICY_ID: &str = "Policy/UpdateSignature";

const LABEL: &str = "UpdateSignature";

use crate::Notice;
