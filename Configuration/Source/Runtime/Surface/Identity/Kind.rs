//! # Surface::Identity::Kind: the surface id family selected by the id's prefix

/// The surface id family selected by the id's prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IdentityKindEnum {

	/// A `VSCodeAPI/<namespace>/<member>` surface.
	VSCodeAPI,

	/// An `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>` surface.
	ExtHostRPC,

	/// A `MainThreadRPC/<Shape>` or `MainThreadRPC/<Shape>/$<method>` surface.
	MainThreadRPC,

	/// A `Node/<builtin>` surface.
	Node,

	/// A `VSCode/<module-path>/<Symbol>/<member>` surface.
	VSCode,

	/// Any other non-empty surface id without whitespace or control characters.
	Other,
}

/// The stable lowercase label method.
mod As_Str;
