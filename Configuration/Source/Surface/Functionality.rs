//! # Surface::Functionality: projection of SurfaceDescriptor rows into canonical Functionality rows
//!
//! ## Contract
//!
//! - `From_Descriptor` projects one `SurfaceDescriptor =
//!   Container<SurfaceKind>` row to one canonical `Functionality =
//!   Container<FunctionalityKind>` row: family from the closed surface
//!   pattern/kind taxonomy, plane Product (Build for BuildDerivation), owner
//!   from the descriptor owner, primitive from the family default, state from
//!   the Verified Contract Unit implementation/lifecycle state, weight from the
//!   descriptor weight, evidence from the certificate/tests anchors and the
//!   surface link set to the descriptor identity.
//! - `From_Rows` projects a slice of descriptors; `Registry` builds the
//!   canonical `FunctionalityRegistry` view; `Validate` validates the projected
//!   registry.
//! - No hand-maintained functionality table: every row is procedurally derived
//!   from the canonical Surface descriptor owner.
//!
//! ## Limits
//!
//! - Projection only; Surface descriptors are derived by Rest/Maintain,
//!   persistence stays with Store::Derived.

/// Maps one surface descriptor to its closed functionality family.
pub fn Family_Of(
	Row: &SurfaceDescriptor,
) -> crate::Notice::FunctionalityFamily::Enum {
	use crate::{
		Notice::FunctionalityFamily::Enum as Family,
		Surface::Pattern::Enum as Pattern,
	};

	match Row.Body.Pattern {
		Pattern::Command => Family::Command,

		Pattern::ProviderRegistration => Family::Provider,

		Pattern::ObjectHandle => Family::Component,

		Pattern::StateSnapshot => Family::State,

		Pattern::Effect => Family::Effect,

		Pattern::Derivation => Family::Generator,

		Pattern::RequestResponse => Family::Handler,

		Pattern::Callback => Family::Handler,

		Pattern::Notification => Family::Channel,

		Pattern::Event => Family::Channel,

		Pattern::Stream => Family::Channel,

		Pattern::WebviewMessage => Family::Channel,

		Pattern::ExternalProtocol => Family::Transport,

		Pattern::LocalOnly => Family::View,
	}
}

/// Maps one surface descriptor to its owning plane (Build for build
/// derivations, Product otherwise).
pub fn Plane_Of(
	Row: &SurfaceDescriptor,
) -> crate::Notice::FunctionalityPlane::Enum {
	match Row.Body.Kind {
		crate::Surface::Kind::Enum::BuildDerivation => {
			crate::Notice::FunctionalityPlane::Enum::Build
		},

		_ => crate::Notice::FunctionalityPlane::Enum::Product,
	}
}

/// Maps one surface kind to its default functionality family (used when only
/// the kind is known).
pub fn Family_Of_Kind(
	Kind: crate::Surface::Kind::Enum,
) -> crate::Notice::FunctionalityFamily::Enum {
	use crate::Notice::FunctionalityFamily::Enum as Family;

	match Kind {
		crate::Surface::Kind::Enum::ExtensionAPI => Family::Command,

		crate::Surface::Kind::Enum::MainThreadProtocol => Family::Handler,

		crate::Surface::Kind::Enum::HostBoundaryIPC => Family::Transport,

		crate::Surface::Kind::Enum::WorkbenchService => Family::Service,

		crate::Surface::Kind::Enum::Contribution => Family::Command,

		crate::Surface::Kind::Enum::Provider => Family::Provider,

		crate::Surface::Kind::Enum::ObjectHandle => Family::Component,

		crate::Surface::Kind::Enum::State => Family::State,

		crate::Surface::Kind::Enum::Effect => Family::Effect,

		crate::Surface::Kind::Enum::UserInterfaceLocalOnly => Family::View,

		crate::Surface::Kind::Enum::BuildDerivation => Family::Generator,

		crate::Surface::Kind::Enum::ExternalProtocol => Family::Transport,
	}
}

/// Maps one surface descriptor's implementation/lifecycle state to the
/// canonical lifecycle state.
pub fn State_Of(Row: &SurfaceDescriptor) -> crate::Notice::NoticeStatus::Enum {
	match Row.Body.Implementation {
		crate::Surface::State::Implementation::Enum::Missing => {
			crate::Notice::NoticeStatus::Enum::Missing
		},

		crate::Surface::State::Implementation::Enum::Stub => {
			crate::Notice::NoticeStatus::Enum::Stub
		},

		crate::Surface::State::Implementation::Enum::Disabled => {
			crate::Notice::NoticeStatus::Enum::Disabled
		},

		crate::Surface::State::Implementation::Enum::FallbackOnly => {
			crate::Notice::NoticeStatus::Enum::FallbackOnly
		},

		_ => Row.Body.State,
	}
}

/// Owner label of one surface descriptor (`Unassigned` when empty).
pub fn Owner_Of(Row: &SurfaceDescriptor) -> String {
	if Row.Body.Owner.trim().is_empty() {
		String::from("Unassigned")
	} else {
		Row.Body.Owner.clone()
	}
}

/// Projects one surface descriptor row to one canonical functionality row.
pub fn From_Descriptor(
	Row: &SurfaceDescriptor,
) -> crate::Notice::Functionality {
	let Family = Family_Of(Row);

	let Plane = Plane_Of(Row);

	let Owner = Owner_Of(Row);

	let Weight = if Row.Body.Weight == 0 { 1 } else { Row.Body.Weight };

	let Source = if Row.Body.Source.trim().is_empty() {
		format!("SurfaceDescriptor:{}", Row.Body.ID)
	} else {
		Row.Body.Source.clone()
	};

	let Evidence = format!(
		"certificate={};tests={}",
		Row.Body.Certificate, Row.Body.Tests
	);

	let mut Seed = crate::Notice::FunctionalitySeed::New(
		&format!("Surface:{}", Row.Body.ID),
		&format!("{}.{}", Row.Body.Shape, Row.Body.Member),
		Family,
		Plane,
		&Owner,
		&Source,
	)
	.With_State(State_Of(Row))
	.With_Generation(crate::Notice::FunctionalityGeneration::Enum::Derived)
	.With_Weight(Weight)
	.With_Evidence(&Evidence)
	.With_Surface(&Row.Body.ID);

	Seed.Source = Source;

	Seed.Into_Functionality()
}

/// Projects a slice of surface descriptor rows to canonical functionality rows.
pub fn From_Rows(
	Rows: &[SurfaceDescriptor],
) -> Vec<crate::Notice::Functionality> {
	Rows.iter().map(From_Descriptor).collect()
}

/// Builds the canonical functionality registry view from surface descriptor
/// rows.
pub fn Registry(
	Rows: &[SurfaceDescriptor],
) -> crate::Notice::FunctionalityRegistry {
	crate::Notice::FunctionalityRegistry::From_Rows(From_Rows(Rows))
}

/// Validates the projected functionality registry.
pub fn Validate(Rows: &[SurfaceDescriptor]) -> Result<(), String> {
	Registry(Rows).Validate()
}

use crate::Notice::SurfaceDescriptor;
