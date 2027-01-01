//! # Template: the Element index card for Common
//!
//! ## Contract
//!
//! - `Emoji: &str`: the emoji the index card leads with.
//! - `Template(Model: &Model) -> impl View + use<'_>`: renders the card as the
//!   emoji followed by a Markdown link whose bold label is `Model.Name` and
//!   whose target is `Model.URL`.
//! - `MUST` export both items under these exact names: `Grammar::Template!`
//!   emits `Common::Emoji` and `Common::Template(Model)` by name (mechanism:
//!   macro expansion).
//! - `MUST` take the name and URL from the model; this file stores neither.
//!
//! ## Limits
//!
//! - Nothing is compiled by Common itself: this file sits outside the crate
//!   root (`Configuration/Source/Library.rs`) and is parsed by Maintain's
//!   `Grammar::Template!` into `Template::Registry`, where
//!   `::TemplateCore::Model::TemplateCoreModelRow` resolves to TemplateCore's
//!   model.
//! - Does not validate `Model.Name` or `Model.URL`: both are passed to
//!   Topcoat's `view!` as the model supplies them.
//! - Does not lay out the index: `TemplateCore::Index` and `Template::Run` in
//!   Maintain/TemplateCore arrange the cards and write `Element/README.md`.
//!
//! External contract: `Grammar::Template!` reads `Emoji` and `Template` by
//! name from this file.
//!
//! Because: each Element owns the shape of its own card while Maintain owns
//! the layout and the write.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "🧑🏻‍🏭";

/// Renders this Element's index card: the emoji followed by a Markdown link
/// whose bold label is `Model.Name` and whose target is `Model.URL`.
pub fn Template(Model: &Model) -> impl View + use<'_> {
	let cx = Cx::new();

	view! {
		(Emoji) " [**" (Model.Name.clone()) "**](" (Model.URL.clone()) ")"
	}
}

use topcoat::{
	context::Cx,
	view::{View, view},
};
use ::TemplateCore::Model::TemplateCoreModelRow as Model;
