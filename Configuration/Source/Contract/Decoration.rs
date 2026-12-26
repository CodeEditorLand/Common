//! # Decoration: the file-decoration provider contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the
//!   `window.registerFileDecorationProvider` surface:
//!   `RegisterFileDecorationProvider`, `UnregisterFileDecorationProvider` and
//!   `ProvideFileDecoration`.
//! - `MUST` answer `Ok(None)` when no provider decorates the resource
//!   (mechanism: `Result<Option<_>, Common::Enum>`).
//! - `MUST` carry the badge, tooltip, colour and propagation flag in
//!   `DTO::FileDecoration` (mechanism: DTO fields).
//! - Refuses a failed decoration operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not render decorations in the explorer or SCM tree: the workbench
//!   owns rendering.
//! - Does not model `onDidChangeFileDecorations`; that crosses the Sky event
//!   channel.
//! - Does not replace the text-editor decoration range contract in
//!   `IPC::Channel` (`decorations:*`) and `IPC::SkyEvent`
//!   (`DecorationSetRanges`).
//! - Host implementation: Mountain's `Environment/OrphanProvider.rs` stores
//!   registrations in the language-provider registry under the ext-host handle
//!   and delegates `ProvideFileDecoration` to
//!   `LanguageFeature::Registry::Trait`.

/// Data transfer objects for file decorations.
#[path = "Decoration/DTO.rs"]
pub mod DTO;

/// The file-decoration-provider contract for an environment component.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {

	/// Registers a file-decoration provider.
	async fn RegisterFileDecorationProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Removes the file-decoration provider identified by `ProviderHandle`.
	async fn UnregisterFileDecorationProvider(
		&self,

		ProviderHandle:u32,
	) -> Result<(), Common::Enum>;

	/// Returns the decoration for `ResourceURI`, or `None`.
	async fn ProvideFileDecoration(
		&self,

		ResourceURI:Url,
	) -> Result<Option<Value>, Common::Enum>;
}

use async_trait::async_trait;

use serde_json::Value;

use url::Url;

use crate::{Environment, Error::Common};
