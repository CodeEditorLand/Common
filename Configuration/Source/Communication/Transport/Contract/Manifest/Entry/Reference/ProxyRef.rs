//! # Transport::Manifest::Entry::Reference::ProxyRef: a reference to one extension-host RPC proxy

/// A reference to one extension-host RPC proxy (`Store::Contract::Surface::Proxy::Type`
/// key).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceProxyRef {
	/// The proxy name (`createProxyIdentifier('MainThreadX')`).
	pub ID: String,

	/// The shape interface named in the proxy declaration, or empty.
	pub Interface: String,
}

/// A proxy reference with the given id and interface.
mod New;

/// Validate the proxy reference.
mod Validate;

use serde::{Deserialize, Serialize};
