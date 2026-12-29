//! # Transport::Manifest::Entry::Compact::Reference: compact borrowed reference structs

/// A compact borrowed reference to the payload shape of a manifest row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {

	/// The shape name.
	pub Name:&'static str,

	/// The owning schema id, or empty when the source carries no schema id.
	pub SchemaID:&'static str,

	/// Which owner the shape comes from.
	pub Source:ShapeSource::Enum,
}

/// A compact borrowed reference to one extension-host RPC proxy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Proxy {

	/// The proxy name.
	pub ID:&'static str,

	/// The shape interface named in the proxy declaration, or empty.
	pub Interface:&'static str,
}

/// A compact borrowed reference to one handler row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handler {

	/// The wire name the handler is registered under.
	pub Wire:&'static str,

	/// The handler module path.
	pub Module:&'static str,

	/// The handler function name.
	pub Function:&'static str,
}

/// A compact borrowed reference to one effect claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectClaim {

	/// The claim domain module name.
	pub Domain:&'static str,

	/// The claimed method or pattern.
	pub Method:&'static str,
}

use super::super::Vocabulary::ShapeSource;
