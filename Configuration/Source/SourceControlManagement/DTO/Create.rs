//! # SourceControlManagement::DTO::Create: a new provider
//!
//! ## What this is
//!
//! The serializable metadata sent from Cocoon to Mountain when an extension
//! creates a source control provider (`id`, label, root URI and optional
//! caller-supplied handle that Mountain must key its marker maps under).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the SCM provider
//!   owns creation validation.

use serde::{Deserialize, Serialize};
use url::Url;

use crate::Utility::Serialization::URLSerializationHelper;

/// The metadata of a provider being created.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The unique identifier for this source control provider.
	#[serde(rename = "id")]
	pub ID:String,

	/// The human-readable label for this provider (e.g., "Git").
	pub Label:String,

	/// The root URI of the repository this provider is managing.
	#[serde(with = "URLSerializationHelper")]
	pub RootURI:Url,

	/// Caller-supplied provider handle. Cocoon uses a process-local
	/// sequential allocator (`NextProviderHandle()` in `SCMNamespace.ts`)
	/// and includes the same handle on every subsequent
	/// `register_scm_resource_group` / `update_scm_group` /
	/// `unregister_scm_provider` notification. When present, Mountain MUST
	/// key its marker maps under this handle so group-update lookups
	/// resolve - allocating a fresh handle here keys the
	/// `SourceControlManagementProviders` map under a value Cocoon will
	/// never reference, and every later `update_scm_group` warns
	/// "Received group update for unknown provider handle: \<H\>" while the
	/// SCM viewlet stays empty. Optional so callers without an external
	/// handle (none currently) still work via Mountain-side allocation.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Handle:Option<u32>,
}
