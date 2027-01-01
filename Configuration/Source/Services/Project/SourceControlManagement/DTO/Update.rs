//! # SourceControlManagement::DTO::Update: provider properties
//!
//! ## Contract
//!
//! - `DTOUpdateRowType`: the serializable update of a source control provider's
//!   top-level properties: optional `ProviderHandle`, `InputBoxValue`,
//!   `InputBoxPlaceholder`, `CommitTemplate`, `AcceptInputCommand` and `Count`.
//! - `MUST` serialize the fields `camelCase` and omit every field that is
//!   `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not validate the handle, the badge count or the command: the source
//!   control provider owns update validation.
//! - `AcceptInputCommand` is an opaque JSON value; this file does not model the
//!   command shape.

/// The properties of a provider to update.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOUpdateRowType {
	/// The handle of the provider to update. Optional:
	/// `Provider::SourceControlManagementProviderTrait::UpdateSourceControl`
	/// passes the handle as its own argument, so the field may be omitted.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ProviderHandle: Option<u32>,

	/// The new value for the commit message input box.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub InputBoxValue: Option<String>,

	/// The new placeholder text for the commit message input box.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub InputBoxPlaceholder: Option<String>,

	/// The commit template string shown as placeholder when the input is
	/// empty.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CommitTemplate: Option<String>,

	/// The command executed when the user accepts the input (e.g. presses
	/// Enter).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub AcceptInputCommand: Option<serde_json::Value>,

	/// The new count to display as a badge on the source control icon.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Count: Option<u32>,
}

use serde::{Deserialize, Serialize};
