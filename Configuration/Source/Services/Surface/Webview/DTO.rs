//! # Webview::DTO: a webview's content and security settings
//!
//! ## Contract
//!
//! - `WebviewDTORow` holds five options: `EnableCommandURIs`, `EnableScripts`,
//!   `EnableForms`, `PortMapping` and `LocalResourceRoots`.
//! - `MUST` serialize the fields `camelCase`, with `EnableCommandURIs` pinned
//!   to `enableCommandUris` by an explicit `#[serde(rename = ...)]`.
//! - `MUST` always serialize `EnableCommandURIs`, `EnableScripts` and
//!   `EnableForms`, including `null` when `None`; only `PortMapping` and
//!   `LocalResourceRoots` are omitted when `None` (mechanism: the absent
//!   `skip_serializing_if` versus `Option::is_none`).
//!
//! ## Limits
//!
//! - Does not enforce the sandbox: the webview host owns that.
//! - `PortMapping` and `LocalResourceRoots` are opaque `Value`s; this file does
//!   not model their shapes.

/// The content and security options of a Webview.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WebviewDTORow {
	/// Enables the use of `vscode:command:` URIs within the Webview.
	#[serde(rename = "enableCommandUris", alias = "enableCommandURIs")]
	pub EnableCommandURIs: Option<bool>,

	/// Enables the execution of scripts within the Webview.
	pub EnableScripts: Option<bool>,

	/// Enables the use of HTML forms within the Webview.
	pub EnableForms: Option<bool>,

	/// An optional array of port mappings for forwarding traffic from the
	/// Webview to the extension host. Serialized
	/// `Vec<{ webviewPort: number, extensionHostPort: number }>`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub PortMapping: Option<Value>,

	/// An optional array of URIs that define the root paths from which the
	/// Webview is allowed to load local resources. Serialized
	/// `Vec<URIComponents>`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub LocalResourceRoots: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
