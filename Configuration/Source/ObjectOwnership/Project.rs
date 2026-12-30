//! # Common::ObjectOwnership::Project: project the ownership family table into SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<SurfaceDescriptor>`: one `Common::Surface::Descriptor::Struct`
//!   row per authored `ObjectOwnership::Table::Rows` family, with
//!   `Kind = ObjectHandle`, `Pattern = ObjectHandle`, canonical address
//!   `<SurfaceKind>:<slug>.<Symbol>`, the family's owner role, disposal/session
//!   scope, authority/provenance and runtime-registry weight. This is the one
//!   projection into the Surface framework; no parallel descriptor table exists.
//! - `Validate() -> Result<(), String>`: validates every projected row through
//!   `Common::Surface::Validate::Rows` (canonical ids, unique addresses,
//!   non-empty owner/family/provenance/source, positive weight, codec policy).
//!
//! ## Limits
//!
//! - Reads the authored family table only; deriving the family rows from
//!   upstream VS Code facts (Rest -> Store::Upstream -> Maintain) and deleting
//!   the hand-authored table is tracked on task-50/task-52.
//! - Runtime payloads and DOM association stay with the owning runtime
//!   registries and `Hosted::Object::Registry`; the descriptor row carries the
//!   contract identity only.

use super::Table::Rows;

/// Projects every ownership family row into one SurfaceDescriptor.
pub fn Fn() -> Vec<SurfaceDescriptor> {
	Rows
		.iter()
		.map(|Row| {
			let Slug = Row.Family.As_Str();

			SurfaceDescriptor {
				ID:crate::Surface::Validate::Key(
					SurfaceKind::ObjectHandle,
					Slug,
					Row.Symbol,
				),

				Kind:SurfaceKind::ObjectHandle,

				Pattern:PatternKind::ObjectHandle,

				Shape:Slug.to_string(),

				Member:Row.Symbol.to_string(),

				TypeSignature:format!(
					"{}<{}>",
					Row.Symbol,
					Row.ID_Shape.As_Str()
				),

				Direction:String::from("Local"),

				Request:String::from("Register|Upsert|Update|Dispose"),

				Response:String::from("Outcome|Rejection"),

				Event:String::new(),

				Stream:String::new(),

				Handle:Row.ID_Shape.As_Str().to_string(),

				Key:String::from("Key"),

				Codec:String::from("None"),

				Owner:Row.Owner_Role.As_Str().to_string(),

				ReplyPolicy:String::from("None"),

				EffectPolicy:String::from("Hosted::Object::Registry"),

				Guard:String::from("OwnerGate"),

				SessionScope:match Row.Disposal {
					Disposal::Enum::Explicit => "Window",

					Disposal::Enum::OwnerScope => "Global",

					Disposal::Enum::SessionScope => "Session",
				}
				.to_string(),

				Capability:String::from("ObjectOwnership"),

				Tier:String::from("All"),

				Provenance:String::from("Common::ObjectOwnership/1"),

				Certificate:String::from("None"),

				Tests:String::from("Common::ObjectOwnership::Test"),

				Family:Slug.to_string(),

				Source:String::from("Common::ObjectOwnership::Table::Rows"),

				State:Lifecycle::Enum::Implemented,

				Implementation:Implementation::Enum::Native,

				Verification:Verification::Enum::Static,

				Weight:1 + Row.Runtime_Registries.len() as u32,
			}
		})
		.collect()
}

/// Validates every projected ownership descriptor row.
pub fn Validate() -> Result<(), String> {
	crate::Surface::Validate::Rows(&Fn())
}

use super::Disposal::Enum as Disposal;

use crate::Surface::{
	Descriptor::Struct as SurfaceDescriptor,
	Kind::Enum as SurfaceKind,
	Pattern::Enum as PatternKind,
	State::{Implementation, Lifecycle, Verification},
};
