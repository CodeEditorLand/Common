//! # Transport::Manifest::Entry::Vocabulary::Plane: the product plane that owns a manifest row

/// The product plane that owns a manifest row: a typed view of
/// `Store::Foundation::Contracts::Vocabulary::Plane`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VocabularyPlane {
	/// The renderer main process
	/// (`Store::Foundation::Contracts::Vocabulary::Plane::Renderer_Main::Const`).
	RendererMain,

	/// The renderer extension host (`Renderer_Ext_Host`).
	RendererExtHost,

	/// The extension host main process (`Ext_Host_Main`).
	ExtHostMain,

	/// The shared process (`Shared_Process`).
	SharedProcess,

	/// The Sky bridge (`Sky_Bridge`).
	SkyBridge,

	/// The Tauri host (`Tauri`).
	Tauri,

	/// An extension contribution (`Contribution`).
	Contribution,

	/// A service declaration (`Service`).
	Service,

	/// A host port (`Host`).
	Host,

	/// A placed artefact (`Artifact`).
	Artifact,

	/// A proxy interface method surface (`Proxy`).
	Proxy,

	/// A route surface (`Route`).
	Route,

	/// A service boundary surface (`Boundary`).
	Boundary,
}

/// The plane's declared spelling, read from
/// `Store::Foundation::Contracts::Vocabulary::Plane`.
mod AsStr;

/// `Display` uses the plane's declared spelling.
mod ImplDisplay;

/// `FromStr` parses the plane's declared spelling.
mod ImplFromStr;

use serde::{Deserialize, Serialize};
