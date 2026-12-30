//! # Common::Provider::Projection: project the provider family table into SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<SurfaceDescriptor>`: one `Common::Surface::Descriptor::Struct`
//!   row per authored `Provider::Registration::Rows` family, with
//!   `Kind = Provider`, `Pattern = ProviderRegistration`, canonical address
//!   `<SurfaceKind>:ProviderRegistration.<family-slug>`, the provider key kind,
//!   selector policy, owning plane and storage helper metadata. The family slug
//!   equals the matching `Common::ObjectOwnership` family slug.
//! - `Validate() -> Result<(), String>`: validates every projected row through
//!   `Common::Surface::Validate::Rows`.
//!
//! ## Limits
//!
//! - Reads the authored provider helper table only; deriving the provider
//!   families from upstream VS Code facts and deleting the hand-authored table
//!   is tracked on task-50/task-52.
//! - Payload maps stay with the owning Mountain states; `Hosted::Registration::
//!   Broker` is the thin typed adapter over `Hosted::Object::Registry`.

use super::Registration::Rows;

/// Projects every provider family row into one SurfaceDescriptor.
pub fn Fn() -> Vec<SurfaceDescriptor> {
	Rows
		.iter()
		.map(|Row| {
			SurfaceDescriptor {
				ID:crate::Surface::Validate::Key(
					SurfaceKind::Provider,
					"ProviderRegistration",
					Row.Name,
				),

				Kind:SurfaceKind::Provider,

				Pattern:PatternKind::ProviderRegistration,

				Shape:String::from("ProviderRegistration"),

				Member:Row.Name.to_string(),

				TypeSignature:format!(
					"{} -> provider payload (selector={})",
					Row.Key_Kind.As_Str(),
					Row.Selector
				),

				Direction:String::from("Bidirectional"),

				Request:String::from("Register|Replace"),

				Response:String::from("Outcome|Refusal"),

				Event:String::new(),

				Stream:String::new(),

				Handle:if Row.Key_Kind == KeyKind::Handle {
					String::from("Handle")
				} else {
					String::new()
				},

				Key:Row.Key_Kind.As_Str().to_string(),

				Codec:String::from("ProviderRegistrationKeyText"),

				Owner:String::from("Mountain"),

				ReplyPolicy:String::from("None"),

				EffectPolicy:String::from("ProviderRegistration"),

				Guard:String::from("OwnerGate"),

				SessionScope:String::from("Window"),

				Capability:String::from("ProviderRegistration"),

				Tier:String::from("All"),

				Provenance:String::from("Common::Provider::Registration/1"),

				Certificate:String::from("None"),

				Tests:String::from("Common::Provider::Registration::Test"),

				Family:Row.Name.to_string(),

				Source:String::from("Common::Provider::Registration::Rows"),

				State:Lifecycle::Enum::Implemented,

				Implementation:Implementation::Enum::Native,

				Verification:Verification::Enum::Static,

				Weight:1,
			}
		})
		.collect()
}

/// Validates every projected provider descriptor row.
pub fn Validate() -> Result<(), String> {
	crate::Surface::Validate::Rows(&Fn())
}

use super::Registration::Key_Kind as KeyKind;

use crate::Surface::{
	Descriptor::Struct as SurfaceDescriptor,
	Kind::Enum as SurfaceKind,
	Pattern::Enum as PatternKind,
	State::{Implementation, Lifecycle, Verification},
};
