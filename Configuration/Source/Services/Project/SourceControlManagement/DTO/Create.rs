//! # SourceControlManagement::DTO::Create: a new provider
//!
//! ## Contract
//!
//! - `DTOCreate`: the serializable metadata sent when an extension creates a
//!   source control provider: `ID`, `Label`, `RootURI` and optional `Handle`,
//!   `ParentHandle`, `IconPath` and `InputBoxDocumentURI`.
//! - `MUST` serialize `ID` as `id` and `RootURI` as `rootUri` through
//!   `URLSerializationHelper` (mechanism: `#[serde(rename = "id")]` and
//!   `#[serde(rename = "rootUri", alias = "rootURI", with =
//!   "URLSerializationHelper")]`). The alias accepts the `rootURI` spelling
//!   that `rename_all = "camelCase"` derives for the `RootURI` field, which is
//!   what older callers and the compiled DTO emitted before the explicit
//!   rename.
//! - `MUST` carry an optional caller-supplied `Handle`, `ParentHandle`,
//!   `IconPath` and `InputBoxDocumentURI` and omit each when `None` (mechanism:
//!   `#[serde(default, skip_serializing_if = "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not validate the identifier, label, URI or handle: the SCM provider
//!   owns creation validation.

/// The metadata of a provider being created.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOCreate {
	/// The unique identifier for this source control provider.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The human-readable label for this provider (e.g., "Git").
	pub Label: String,

	/// The root URI of the repository this provider is managing.
	#[serde(
		rename = "rootUri",
		alias = "rootURI",
		with = "URLSerializationHelper"
	)]
	pub RootURI: Url,

	/// Caller-supplied provider handle. Cocoon uses a process-local sequential
	/// allocator (`NextProviderHandle()` in `SCMNamespace.ts`) and includes
	/// the same handle on every subsequent provider/group update notification.
	/// When present, the stock renderer keys its provider state under this
	/// handle so group-update lookups resolve; allocating a fresh handle here
	/// would key provider state under a value the ext host never references.
	/// Optional so callers without an external handle still work via
	/// renderer-side allocation.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Handle: Option<u32>,

	/// Caller-supplied parent provider handle for a nested repository (for
	/// example a git submodule). Omitted when the provider has no parent.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ParentHandle: Option<u32>,

	/// The provider icon (`IconPathDto`: a `UriComponents`, a
	/// `{ light, dark }` URI pair or a `ThemeIcon`). Opaque JSON passed
	/// through to the host so replay keeps the registered icon.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub IconPath: Option<Value>,

	/// The URI of the text model backing the provider's input box
	/// (`UriComponents`). Serialized `inputBoxDocumentUri`.
	#[serde(
		rename = "inputBoxDocumentUri",
		alias = "inputBoxDocumentURI",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub InputBoxDocumentURI: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
