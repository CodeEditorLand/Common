//! # Common::ObjectOwnership::Row: one per-object ownership family contract row
//!
//! ## Contract
//!
//! - `Row`: the complete static contract for one object family: `Family`,
//!   `Symbol`, `ID_Shape`, `Registration`, `Disposal`, `Owner_Role`,
//!   `Authority`, `Runtime_Registries`, `Dom_Prefix`, `Dom_Attribute` and
//!   `Docs`.
//! - `Runtime_Registry`: one runtime registry that holds the family's objects:
//!   a repository-relative `Path`, a `Symbol` that must appear in that file,
//!   and the `Role` the registry plays (state map, generated catalogue, DOM
//!   mirror or audit probe). The generator and validator refuse a row whose
//!   runtime registry path or symbol is absent.
//! - `Dom_Prefix` is the prefix of the family's DOM handle (`<Dom_Prefix><ID>`)
//!   and `Dom_Attribute` names the attribute or selector convention that
//!   carries it.
//!
//! ## Limits
//!
//! - Static string slices only: the table is compile-time data.

use super::{
	Disposal::ObjectOwnershipDisposalEnum as Disposal,
	Family::ObjectOwnershipFamilyEnumType as Family,
	IDShape::ObjectOwnershipIDShapeEnum as IDShape,
	OwnerRole::ObjectOwnershipOwnerRoleEnum as OwnerRole,
	Registration::ObjectOwnershipRegistrationEnum as Registration,
};

/// One runtime registry that holds a family's objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Runtime_Registry {
	/// Repository-relative forward-slash path of the runtime registry file.
	pub Path: &'static str,

	/// Symbol that must appear in the runtime registry file.
	pub Symbol: &'static str,

	/// Role the runtime registry plays for this family.
	pub Role: &'static str,
}

/// One per-object ownership family contract row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
	/// Owned object family.
	pub Family: Family,

	/// Generated Rust and TypeScript constant name.
	pub Symbol: &'static str,

	/// ID/handle shape of the family.
	pub ID_Shape: IDShape,

	/// How the family accepts a registration.
	pub Registration: Registration,

	/// When the family's objects are disposed.
	pub Disposal: Disposal,

	/// Default owner class of the family.
	pub Owner_Role: OwnerRole,

	/// Human-readable authority that owns the family contract.
	pub Authority: &'static str,

	/// Runtime registries that hold the family's objects.
	pub Runtime_Registries: &'static [Runtime_Registry],

	/// Prefix of the family's DOM handle (`<Dom_Prefix><ID>`).
	pub Dom_Prefix: &'static str,

	/// Attribute or selector convention carrying the DOM handle.
	pub Dom_Attribute: &'static str,

	/// One-line family description.
	pub Docs: &'static str,
}
