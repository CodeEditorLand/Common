//! # SourceControlManagement::DTO::Update: provider properties
//!
//! ## What this is
//!
//! The serializable update for a source control provider's top-level
//! properties: input box value/placeholder, commit template, accept-input
//! command and badge count (provider handle optional).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the source
//!   control provider owns update validation.

use serde::{Deserialize, Serialize};

/// The properties of a provider to update.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The handle of the provider to update. Optional: callers that pass the
	/// handle as a positional argument (SCM.rs effect) may omit this field.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ProviderHandle:Option<u32>,

	/// The new value for the commit message input box.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub InputBoxValue:Option<String>,

	/// The new placeholder text for the commit message input box.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub InputBoxPlaceholder:Option<String>,

	/// The commit template string shown as placeholder when the input is
	/// empty.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CommitTemplate:Option<String>,

	/// The command executed when the user accepts the input (e.g. presses
	/// Enter).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub AcceptInputCommand:Option<serde_json::Value>,

	/// The new count to display as a badge on the source control icon.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Count:Option<u32>,
}
